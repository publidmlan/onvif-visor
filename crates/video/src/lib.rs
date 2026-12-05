//! Servidor HTTP local que convierte vídeo en un flujo MJPEG para el WebView.
//!
//! Dos fuentes, en este orden:
//!   1. RTSP (via `ffmpeg`): vídeo real H.264, ~4 fps. Es la fuentenormal en cámaras
//!      cuyo `GetSnapshotUri` no sirve JPEG por HTTP (como la Speed B18T).
//!   2. Snapshot ONVIF (`GetSnapshotUri` + autenticación): respaldo sin dependencias externas.
//!
//! El navegador sólo ve un `<img src=".../mjpeg/{id}">`, sin plugins ni WebRTC.

use std::{
    collections::HashMap,
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    process::Stdio as StdStdio,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use bytes::Bytes;
use futures::stream;
use onvif_viewer_core::model::SnapshotInfo;
use serde::{Deserialize, Serialize};
use tokio::{
    io::{AsyncReadExt, BufReader},
    process::{Child, ChildStdout, Command},
};

#[derive(Clone, Debug)]
pub struct StreamInfo {
    pub rtsp: String,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Debug)]
enum StreamSource {
    Rtsp(StreamInfo),
    Snapshot(SnapshotInfo),
}

/// Calidad de conversión RTSP -> MJPEG. No cambia el perfil ONVIF: cambia el
/// número de fotogramas, la resolución máxima y la compresión JPEG del visor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StreamQuality {
    /// Máxima fluidez y mínimo uso de CPU.
    Fluid,
    /// Equilibrio entre fluidez, detalle y consumo (opción por defecto).
    #[default]
    Balanced,
    /// Más detalle, a costa de menos fotogramas.
    High,
    /// Resolución original del stream, sin reescalado.
    Native,
}

impl StreamQuality {
    pub const ALL: [Self; 4] = [Self::Fluid, Self::Balanced, Self::High, Self::Native];

    pub fn key(self) -> &'static str {
        match self {
            Self::Fluid => "fluid",
            Self::Balanced => "balanced",
            Self::High => "high",
            Self::Native => "native",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|quality| quality.key() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fluid => "Fluido",
            Self::Balanced => "Equilibrado",
            Self::High => "Alta definición",
            Self::Native => "Nativa",
        }
    }

    pub fn detail(self) -> &'static str {
        match self {
            Self::Fluid => "20 fps · hasta 960 px · máxima fluidez",
            Self::Balanced => "15 fps · hasta 1280 px · recomendado",
            Self::High => "10 fps · hasta 1920 px · más detalle",
            Self::Native => "6 fps · resolución original · máxima calidad",
        }
    }

    fn fps(self) -> u32 {
        match self {
            Self::Fluid => 20,
            Self::Balanced => 15,
            Self::High => 10,
            Self::Native => 6,
        }
    }

    fn max_width(self) -> Option<u32> {
        match self {
            Self::Fluid => Some(960),
            Self::Balanced => Some(1280),
            Self::High => Some(1920),
            Self::Native => None,
        }
    }

    fn jpeg_quality(self) -> u8 {
        match self {
            // En ffmpeg, un valor menor = más calidad y más tamaño.
            Self::Fluid => 10,
            Self::Balanced => 8,
            Self::High => 6,
            Self::Native => 5,
        }
    }

    fn video_filter(self, digital_zoom: f32) -> String {
        let zoom = digital_zoom.clamp(1.0, 4.0);
        let mut filter = String::new();
        if zoom > 1.001 {
            // `trunc(.../2)*2` mantiene dimensiones pares: yuvj420p no admite
            // anchos/altos impares y el preset «Nativa» no reescala después.
            filter.push_str(&format!(
                "crop=trunc(iw/{zoom:.2}/2)*2:trunc(ih/{zoom:.2}/2)*2,"
            ));
        }
        filter.push_str(&format!("fps={}", self.fps()));
        if let Some(max_width) = self.max_width() {
            filter.push_str(&format!(",scale='min({max_width},iw)':-2"));
        }
        filter
    }
}

/// Datos reales del flujo MJPEG que se muestran en la interfaz.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StreamStats {
    pub source: String,
    pub quality: String,
    pub fps: f32,
    pub width: u32,
    pub height: u32,
    pub frames: u64,
    pub bytes: u64,
    pub bitrate_kbps: f32,
    pub frame_kb: f32,
    pub digital_zoom: f32,
    pub last_frame_ms: u64,
    pub uptime_secs: u64,
    pub error: Option<String>,
}

struct StatsEntry {
    source: String,
    quality: StreamQuality,
    started: Instant,
    window_started: Instant,
    window_frames: u32,
    window_bytes: u64,
    total_frames: u64,
    total_bytes: u64,
    width: u32,
    height: u32,
    last_frame: Option<Instant>,
    last_fps: f32,
    digital_zoom: f32,
}

impl StatsEntry {
    fn new(source: impl Into<String>, quality: StreamQuality, digital_zoom: f32) -> Self {
        let now = Instant::now();
        Self {
            source: source.into(),
            quality,
            started: now,
            window_started: now,
            window_frames: 0,
            window_bytes: 0,
            total_frames: 0,
            total_bytes: 0,
            width: 0,
            height: 0,
            last_frame: None,
            last_fps: 0.0,
            digital_zoom,
        }
    }

    fn record(&mut self, bytes: usize, dimensions: Option<(u32, u32)>) {
        let now = Instant::now();
        self.window_frames += 1;
        self.window_bytes += bytes as u64;
        self.total_frames += 1;
        self.total_bytes += bytes as u64;
        self.last_frame = Some(now);
        if let Some((width, height)) = dimensions {
            self.width = width;
            self.height = height;
        }
        let elapsed = now.duration_since(self.window_started);
        if elapsed >= Duration::from_secs(2) {
            self.last_fps = self.window_frames as f32 / elapsed.as_secs_f32();
            self.window_frames = 0;
            self.window_bytes = 0;
            self.window_started = now;
        }
    }

    fn snapshot(&self, error: Option<String>) -> StreamStats {
        let now = Instant::now();
        let uptime = now.duration_since(self.started).as_secs_f32().max(0.001);
        let window = now
            .duration_since(self.window_started)
            .as_secs_f32()
            .max(0.001);
        let fps = if self.window_frames > 0 {
            self.window_frames as f32 / window
        } else {
            self.last_fps
        };
        StreamStats {
            source: self.source.clone(),
            quality: self.quality.key().to_string(),
            fps,
            width: self.width,
            height: self.height,
            frames: self.total_frames,
            bytes: self.total_bytes,
            bitrate_kbps: (self.total_bytes as f32 * 8.0) / uptime / 1000.0,
            frame_kb: if self.total_frames > 0 {
                self.total_bytes as f32 / self.total_frames as f32 / 1024.0
            } else {
                0.0
            },
            digital_zoom: self.digital_zoom,
            last_frame_ms: self
                .last_frame
                .map(|at| now.duration_since(at).as_millis() as u64)
                .unwrap_or(0),
            uptime_secs: uptime as u64,
            error,
        }
    }
}

#[derive(Clone, Default)]
pub struct VideoState {
    snapshots: Arc<Mutex<HashMap<String, SnapshotInfo>>>,
    streams: Arc<Mutex<HashMap<String, StreamInfo>>>,
    qualities: Arc<Mutex<HashMap<String, StreamQuality>>>,
    digital_zooms: Arc<Mutex<HashMap<String, f32>>>,
    stats: Arc<Mutex<HashMap<String, StatsEntry>>>,
    last_error: Arc<Mutex<HashMap<String, String>>>,
}

impl VideoState {
    /// Registra (o actualiza) el endpoint de snapshot de una cámara conectada.
    pub fn register(&self, camera_id: impl Into<String>, snapshot: SnapshotInfo) {
        let id = camera_id.into();
        self.snapshots.lock().unwrap().insert(id.clone(), snapshot);
        self.last_error.lock().unwrap().remove(&id);
    }

    /// Registra la URI RTSP con las credenciales para que `ffmpeg` abra el stream.
    pub fn register_rtsp(
        &self,
        camera_id: impl Into<String>,
        rtsp: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) {
        let id = camera_id.into();
        self.streams.lock().unwrap().insert(
            id.clone(),
            StreamInfo {
                rtsp: rtsp.into(),
                username: username.into(),
                password: password.into(),
            },
        );
        let quality = *self
            .qualities
            .lock()
            .unwrap()
            .entry(id.clone())
            .or_insert_with(StreamQuality::default);
        let zoom = *self
            .digital_zooms
            .lock()
            .unwrap()
            .entry(id.clone())
            .or_insert(1.0);
        self.stats
            .lock()
            .unwrap()
            .insert(id.clone(), StatsEntry::new("rtsp", quality, zoom));
        self.last_error.lock().unwrap().remove(&id);
    }

    pub fn unregister(&self, camera_id: &str) {
        self.snapshots.lock().unwrap().remove(camera_id);
        self.streams.lock().unwrap().remove(camera_id);
        self.qualities.lock().unwrap().remove(camera_id);
        self.digital_zooms.lock().unwrap().remove(camera_id);
        self.stats.lock().unwrap().remove(camera_id);
        self.last_error.lock().unwrap().remove(camera_id);
    }

    /// Cambia fps/resolución/compresión del puente MJPEG para una cámara.
    pub fn set_quality(&self, camera_id: &str, quality: StreamQuality) {
        self.qualities
            .lock()
            .unwrap()
            .insert(camera_id.to_string(), quality);
        if let Some(stats) = self.stats.lock().unwrap().get_mut(camera_id) {
            stats.quality = quality;
            stats.source = "rtsp".to_string();
        }
    }

    pub fn quality(&self, camera_id: &str) -> StreamQuality {
        self.qualities
            .lock()
            .unwrap()
            .get(camera_id)
            .copied()
            .unwrap_or_default()
    }

    /// Zoom digital aplicado por ffmpeg al recortar el fotograma.
    pub fn set_digital_zoom(&self, camera_id: &str, zoom: f32) {
        let zoom = zoom.clamp(1.0, 4.0);
        self.digital_zooms
            .lock()
            .unwrap()
            .insert(camera_id.to_string(), zoom);
        if let Some(stats) = self.stats.lock().unwrap().get_mut(camera_id) {
            stats.digital_zoom = zoom;
        }
    }

    pub fn digital_zoom(&self, camera_id: &str) -> f32 {
        self.digital_zooms
            .lock()
            .unwrap()
            .get(camera_id)
            .copied()
            .unwrap_or(1.0)
    }

    fn source(&self, camera_id: &str) -> Option<StreamSource> {
        if let Some(info) = self.streams.lock().unwrap().get(camera_id).cloned() {
            return Some(StreamSource::Rtsp(info));
        }
        self.snapshots
            .lock()
            .unwrap()
            .get(camera_id)
            .cloned()
            .map(StreamSource::Snapshot)
    }

    fn stream_info(&self, camera_id: &str) -> Option<StreamInfo> {
        self.streams.lock().unwrap().get(camera_id).cloned()
    }

    fn record_frame(&self, camera_id: &str, bytes: usize, dimensions: Option<(u32, u32)>) {
        if let Some(stats) = self.stats.lock().unwrap().get_mut(camera_id) {
            stats.record(bytes, dimensions);
        }
    }

    /// Estadísticas del stream para `/stats/{id}`.
    pub fn stream_stats(&self, camera_id: &str) -> StreamStats {
        let error = self.error(camera_id);
        self.stats
            .lock()
            .unwrap()
            .get(camera_id)
            .map(|stats| stats.snapshot(error.clone()))
            .unwrap_or_else(|| StreamStats {
                source: "desconocido".to_string(),
                quality: self.quality(camera_id).key().to_string(),
                digital_zoom: self.digital_zoom(camera_id),
                error,
                ..StreamStats::default()
            })
    }

    fn set_error(&self, camera_id: &str, error: String) {
        self.last_error
            .lock()
            .unwrap()
            .insert(camera_id.to_string(), error);
    }

    fn error(&self, camera_id: &str) -> Option<String> {
        self.last_error.lock().unwrap().get(camera_id).cloned()
    }

    /// Último error de vídeo de una cámara, para mostrarlo en la UI.
    pub fn last_error(&self, camera_id: &str) -> Option<String> {
        self.error(camera_id)
    }

    fn clear_error(&self, camera_id: &str) {
        self.last_error.lock().unwrap().remove(camera_id);
    }
}

fn log_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let base = env::var_os("HOME").map(PathBuf::from);

    base.unwrap_or_else(|| PathBuf::from("."))
        .join("onvif-viewer")
        .join("video.log")
}

fn log_error(camera_id: &str, error: &str) {
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[{camera_id}] {error}");
    }
}

fn describe_error(err: &onvif_viewer_core::CoreError) -> String {
    err.to_string()
}

/// Lee ancho/alto de los marcadores SOF de un JPEG.
fn jpeg_dimensions(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut index = 2;
    while index + 9 < data.len() {
        if data[index] != 0xFF {
            index += 1;
            continue;
        }
        let marker = data[index + 1];
        if marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) {
            index += 2;
            continue;
        }
        let length = u16::from_be_bytes([data[index + 2], data[index + 3]]) as usize;
        if length < 2 {
            break;
        }
        let is_sof = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if is_sof && index + 9 < data.len() {
            let height = u16::from_be_bytes([data[index + 5], data[index + 6]]) as u32;
            let width = u16::from_be_bytes([data[index + 7], data[index + 8]]) as u32;
            return Some((width, height));
        }
        index += 2 + length;
    }
    None
}

pub fn router(state: VideoState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/mjpeg/{id}", get(mjpeg_stream))
        .route("/snapshot/{id}", get(snapshot_once))
        .route("/status/{id}", get(stream_status))
        .route("/stats/{id}", get(stream_stats))
        .route("/audio/{id}", get(audio_stream))
        .with_state(state)
}

enum ActiveSource {
    Snapshot(SnapshotInfo),
    Rtsp(RtspFrames),
}

impl ActiveSource {
    fn new(source: StreamSource, quality: StreamQuality, digital_zoom: f32) -> Self {
        match source {
            StreamSource::Snapshot(info) => Self::Snapshot(info),
            StreamSource::Rtsp(info) => {
                Self::Rtsp(RtspFrames::new(info, quality, digital_zoom))
            }
        }
    }

    async fn next_frame(&mut self) -> Result<Vec<u8>, String> {
        match self {
            Self::Snapshot(info) => onvif_viewer_core::preview::fetch_snapshot(info)
                .await
                .map_err(|err| describe_error(&err)),
            Self::Rtsp(frames) => frames.next_frame().await.map_err(|err| err.to_string()),
        }
    }
}

async fn mjpeg_stream(State(state): State<VideoState>, Path(id): Path<String>) -> Response {
    let Some(source) = state.source(&id) else {
        return (StatusCode::NOT_FOUND, "cámara no conectada").into_response();
    };
    let quality = state.quality(&id);
    let digital_zoom = state.digital_zoom(&id);

    let state_for_stream = state.clone();
    let frames = stream::unfold(
        (ActiveSource::new(source, quality, digital_zoom), id),
        move |(mut source, id)| {
            let state = state_for_stream.clone();
            async move {
                loop {
                    match source.next_frame().await {
                        Ok(jpeg) => {
                            state.clear_error(&id);
                            state.record_frame(&id, jpeg.len(), jpeg_dimensions(&jpeg));
                            let mut chunk = format!(
                                "--frame\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                                jpeg.len()
                            )
                            .into_bytes();
                            chunk.extend_from_slice(&jpeg);
                            chunk.extend_from_slice(b"\r\n");
                            return Some((Ok::<Bytes, std::io::Error>(Bytes::from(chunk)), (source, id)));
                        }
                        Err(message) => {
                            state.set_error(&id, message.clone());
                            log_error(&id, &message);
                            eprintln!("vídeo fallido para {id}: {message}");
                            tokio::time::sleep(Duration::from_millis(250)).await;
                            // No cerramos el stream: reintentamos hasta que vuelva la imagen.
                        }
                    }
                }
            }
        },
    );

    (
        [
            (header::CONTENT_TYPE, "multipart/x-mixed-replace; boundary=frame"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Body::from_stream(frames),
    )
        .into_response()
}

/// Un único JPEG. Útil para diagnosticar sin depender del stream continuo.
async fn snapshot_once(State(state): State<VideoState>, Path(id): Path<String>) -> Response {
    let Some(source) = state.source(&id) else {
        return (StatusCode::NOT_FOUND, "cámara no conectada").into_response();
    };
    let mut source = ActiveSource::new(source, state.quality(&id), state.digital_zoom(&id));
    match tokio::time::timeout(Duration::from_secs(10), source.next_frame()).await {
        Ok(Ok(jpeg)) => (
            [(header::CONTENT_TYPE, "image/jpeg"), (header::CACHE_CONTROL, "no-store")],
            jpeg,
        )
            .into_response(),
        Ok(Err(message)) => {
            state.set_error(&id, message.clone());
            log_error(&id, &message);
            (StatusCode::INTERNAL_SERVER_ERROR, message).into_response()
        }
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "timeout al capturar imagen").into_response(),
    }
}

/// Último error de vídeo de una cámara, o "ok".
async fn stream_status(State(state): State<VideoState>, Path(id): Path<String>) -> Response {
    match state.error(&id) {
        Some(error) => (StatusCode::OK, error).into_response(),
        None => (StatusCode::OK, "ok".to_string()).into_response(),
    }
}

/// Estadísticas JSON del puente de vídeo. Se sirven con CORS para que el
/// WebView pueda consultarlas con `fetch()` desde `document::eval`.
async fn stream_stats(State(state): State<VideoState>, Path(id): Path<String>) -> Response {
    let stats = state.stream_stats(&id);
    (
        [
            (
                header::ACCESS_CONTROL_ALLOW_ORIGIN,
                HeaderValue::from_static("*"),
            ),
            (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
        ],
        axum::Json(stats),
    )
        .into_response()
}

/// Audio RTSP (G.711 en la Speed B18T) en PCM s16le mono a 48 kHz.
///
/// Se entrega PCM sin comprimir a propósito: el WebView lo reproduce con la
/// Web Audio API y un búfer pequeño, sin el retardo de un decodificador MP3 ni
/// el búfer de un elemento `<audio>`. El resultado se acerca al directo.
async fn audio_stream(State(state): State<VideoState>, Path(id): Path<String>) -> Response {
    let Some(info) = state.stream_info(&id) else {
        return (StatusCode::NOT_FOUND, "cámara sin stream RTSP").into_response();
    };
    let rtsp = rtsp_with_credentials(&info);

    let mut command = Command::new(ffmpeg_program());
    command
        .arg("-v")
        .arg("error")
        .arg("-fflags")
        .arg("nobuffer")
        .arg("-flags")
        .arg("low_delay")
        .arg("-avioflags")
        .arg("direct")
        .arg("-probesize")
        .arg("32")
        .arg("-analyzeduration")
        .arg("0")
        .arg("-rtsp_transport")
        .arg("tcp")
        .arg("-i")
        .arg(&rtsp)
        .arg("-vn")
        .arg("-ac")
        .arg("1")
        .arg("-ar")
        .arg("48000")
        .arg("-c:a")
        .arg("pcm_s16le")
        .arg("-f")
        .arg("s16le")
        .arg("pipe:1")
        .stdout(StdStdio::piped())
        .stderr(StdStdio::null())
        .kill_on_drop(true);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("no se pudo iniciar ffmpeg para audio: {err}"),
            )
                .into_response();
        }
    };
    let Some(stdout) = child.stdout.take() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "ffmpeg sin stdout").into_response();
    };

    let audio = stream::unfold((child, stdout), |(child, mut stdout)| async move {
        let mut buffer = [0u8; 8192];
        match stdout.read(&mut buffer).await {
            Ok(0) | Err(_) => None,
            Ok(read) => Some((
                Ok::<Bytes, std::io::Error>(Bytes::copy_from_slice(&buffer[..read])),
                (child, stdout),
            )),
        }
    });

    (
        [
            ("access-control-allow-origin", "*"),
            ("content-type", "audio/L16;rate=48000;channels=1"),
            ("cache-control", "no-store"),
        ],
        Body::from_stream(audio),
    )
        .into_response()
}

pub async fn serve(state: VideoState, addr: &str) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(state)).await
}

// ---------------------------------------------------------------------------
// Puente RTSP -> JPEG con ffmpeg
// ---------------------------------------------------------------------------

/// Codifica usuario/contraseña para insertarlos en la parte userinfo de la URI RTSP.
fn pct_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn rtsp_with_credentials(info: &StreamInfo) -> String {
    let rest = info.rtsp.strip_prefix("rtsp://").unwrap_or(&info.rtsp);
    let authority = rest.split('/').next().unwrap_or(rest);
    if authority.contains('@') {
        return info.rtsp.clone();
    }
    format!(
        "rtsp://{}:{}@{}",
        pct_encode(&info.username),
        pct_encode(&info.password),
        rest
    )
}

fn ffmpeg_program() -> String {
    if let Ok(path) = env::var("ONVIF_FFMPEG") {
        if !path.trim().is_empty() {
            return path;
        }
    }
    // `Command::new("ffmpeg")` ya busca en PATH; con Winget el usuario lo tiene ahí.
    "ffmpeg".to_string()
}

struct RtspFrames {
    rtsp: String,
    video_filter: String,
    jpeg_quality: u8,
    child: Option<Child>,
    stdout: Option<BufReader<ChildStdout>>,
    buffer: Vec<u8>,
}

impl RtspFrames {
    fn new(info: StreamInfo, quality: StreamQuality, digital_zoom: f32) -> Self {
        Self {
            rtsp: rtsp_with_credentials(&info),
            video_filter: quality.video_filter(digital_zoom),
            jpeg_quality: quality.jpeg_quality(),
            child: None,
            stdout: None,
            buffer: Vec::with_capacity(256 * 1024),
        }
    }

    async fn stop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill().await;
        }
        self.child = None;
        self.stdout = None;
        self.buffer.clear();
    }

    async fn ensure_running(&mut self) -> std::io::Result<()> {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(None) => return Ok(()),
                _ => self.stop().await,
            }
        }

        let mut command = Command::new(ffmpeg_program());
        command
            .arg("-v")
            .arg("error")
            .arg("-fflags")
            .arg("nobuffer")
            .arg("-flags")
            .arg("low_delay")
            .arg("-rtsp_transport")
            .arg("tcp")
            .arg("-i")
            .arg(&self.rtsp)
            .arg("-an")
            .arg("-vf")
            .arg(&self.video_filter)
            .arg("-f")
            .arg("mjpeg")
            .arg("-q:v")
            .arg(self.jpeg_quality.to_string())
            .arg("pipe:1")
            .stdout(StdStdio::piped())
            .stderr(StdStdio::null());

        let mut child = command.spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::Other, "ffmpeg sin stdout")
        })?;
        self.child = Some(child);
        self.stdout = Some(BufReader::new(stdout));
        Ok(())
    }

    /// Extrae el primer JPEG completo del buffer (SOI .. EOI).
    fn take_frame(&mut self) -> Option<Vec<u8>> {
        const SOI: &[u8] = &[0xFF, 0xD8, 0xFF];
        const EOI: &[u8] = &[0xFF, 0xD9];

        let start = self.buffer.windows(SOI.len()).position(|w| w == SOI)?;
        if start > 0 {
            self.buffer.drain(..start);
        }
        let end = self.buffer.windows(EOI.len()).position(|w| w == EOI)?;
        let end = end + EOI.len();
        let frame = self.buffer[..end].to_vec();
        self.buffer.drain(..end);
        Some(frame)
    }

    async fn next_frame(&mut self) -> std::io::Result<Vec<u8>> {
        loop {
            if let Err(err) = self.ensure_running().await {
                self.stop().await;
                return Err(err);
            }
            if let Some(frame) = self.take_frame() {
                return Ok(frame);
            }

            let mut chunk = [0u8; 64 * 1024];
            let read = self
                .stdout
                .as_mut()
                .expect("stdout tras ensure_running")
                .read(&mut chunk)
                .await?;
            if read == 0 {
                // La cámara cerró el stream: reiniciamos ffmpeg tras una pausa corta.
                self.stop().await;
                tokio::time::sleep(Duration::from_millis(500)).await;
                continue;
            }
            self.buffer.extend_from_slice(&chunk[..read]);
            if let Some(frame) = self.take_frame() {
                return Ok(frame);
            }
            if self.buffer.len() > 8 * 1024 * 1024 {
                self.buffer.clear();
            }
        }
    }
}

impl Drop for RtspFrames {
    fn drop(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.start_kill();
        }
    }
}

//! Servidor de diagnóstico con la cámara real.
//!   cargo run -p onvif-viewer-video --example probe_http
//!
//! Variables opcionales:
//!   ONVIF_QUALITY  = fluid | balanced | high | native
//!   ONVIF_ZOOM     = 1.0 .. 4.0
//!   ONVIF_RTSP_URL = rtsp://usuario:clave@camara:554/Streaming/Channels/101
//!   ONVIF_USER / ONVIF_PASSWORD (si la URL RTSP no lleva credenciales)
//!
//! Deja el puente en `127.0.0.1:8788` para probar:
//!   /mjpeg/probe, /stats/probe, /audio/probe

use std::env;

use onvif_viewer_video::{StreamQuality, VideoState};

#[tokio::main]
async fn main() {
    let quality = env::var("ONVIF_QUALITY")
        .ok()
        .and_then(|value| StreamQuality::from_key(&value))
        .unwrap_or_default();
    let zoom = env::var("ONVIF_ZOOM")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .map(|value| value.clamp(1.0, 4.0))
        .unwrap_or(1.0);

    let rtsp_url = env::var("ONVIF_RTSP_URL")
        .unwrap_or_else(|_| "rtsp://192.168.1.64:554/Streaming/Channels/101".to_string());
    let user = env::var("ONVIF_USER").unwrap_or_else(|_| "admin".to_string());
    let password = env::var("ONVIF_PASSWORD").unwrap_or_default();

    let state = VideoState::default();
    state.register_rtsp("probe", rtsp_url, user, password);
    state.set_quality("probe", quality);
    state.set_digital_zoom("probe", zoom);

    println!(
        "servidor de diagnóstico en http://127.0.0.1:8788 (calidad {}, zoom {zoom:.2}x)",
        quality.label()
    );
    onvif_viewer_video::serve(state, "127.0.0.1:8788")
        .await
        .expect("servidor");
}

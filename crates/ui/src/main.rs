mod state;

use std::time::Duration;

use dioxus::prelude::*;
use onvif_viewer_core::{Camera, CameraClient, CameraView, ProfileInfo, discovery, store};
use onvif_viewer_video::{StreamQuality, StreamStats};

use state::STATE;

const VIDEO_BASE: &str = "http://127.0.0.1:8787";

const CSS: &str = r#"
    * { box-sizing: border-box; font-family: system-ui, sans-serif; }
    html, body { height: 100%; }
    body { margin: 0; background: #11151c; color: #e6edf3; }
    .app { min-height: 100vh; display: flex; flex-direction: column; }
    .app.fullscreen { height: 100vh; overflow: hidden; }
    header { padding: 12px 20px; background: #182130; border-bottom: 1px solid #2b3a50; }
    header h1 { margin: 0; font-size: 20px; }
    header small { color: #8fa3bd; }
    .layout { flex: 1; display: flex; gap: 16px; padding: 16px; min-height: 0; }
    .layout.fullscreen { padding: 0; gap: 0; height: 100vh; }
    .sidebar { width: 340px; min-width: 280px; background: #182130; padding: 14px; border-radius: 10px; overflow: auto; }
    .viewer { flex: 1; background: #182130; padding: 14px; border-radius: 10px; display: flex; flex-direction: column; gap: 12px; min-width: 0; }
    .viewer.fullscreen { position: relative; height: 100vh; padding: 0; border-radius: 0; background: #000; gap: 0; }
    h2 { margin: 0 0 10px; font-size: 15px; color: #9fb4cf; }
    input, select, button { font-size: 14px; border-radius: 6px; border: 1px solid #34455f; padding: 8px; }
    input, select { width: 100%; background: #0e141d; color: #e6edf3; margin-bottom: 8px; }
    button { background: #2d6cdf; color: white; cursor: pointer; margin-bottom: 8px; }
    button:hover { background: #397ceb; }
    button:disabled { opacity: .45; cursor: default; }
    .secondary { background: #27364c; }
    .secondary:hover { background: #344961; }
    .camera-list { list-style: none; margin: 12px 0 0; padding: 0; }
    .camera-row { display: flex; gap: 6px; align-items: center; margin-bottom: 4px; padding: 2px; border: 2px solid transparent; border-radius: 9px; }
    .camera-row.live { border-color: #2ecc71; box-shadow: 0 0 10px rgba(46, 204, 113, .45); }
    .camera-row .connect { flex: 1; text-align: left; background: #223046; margin: 0; overflow: hidden; text-overflow: ellipsis; }
    .camera-row .icon { width: 38px; margin: 0; text-align: center; background: #27364c; }
    .camera-row .danger { background: #7a2f3a; }
    .camera-row .danger:hover { background: #983b49; }
    .editor { margin-top: 14px; padding-top: 12px; border-top: 1px solid #34455f; }
    .check { display: flex; align-items: center; gap: 8px; font-size: 12px; color: #9fb4cf; margin-bottom: 8px; }
    .check input { width: auto; margin: 0; }
    .hint { font-size: 11px; color: #7d90aa; margin: 0 0 10px; line-height: 1.4; }
    .placeholder { flex: 1; display: grid; place-items: center; color: #7d90aa; }
    .video-shell { position: relative; display: flex; align-items: center; justify-content: center; background: #05080d; border-radius: 8px; overflow: hidden; min-height: 160px; }
    .video { width: 100%; max-height: 62vh; object-fit: contain; display: block; }
    .viewer.fullscreen .video-shell { flex: 1; height: 100vh; border-radius: 0; }
    .viewer.fullscreen .video { height: 100vh; max-height: 100vh; }
    .video-hud { position: absolute; top: 10px; left: 10px; display: flex; gap: 6px; flex-wrap: wrap; pointer-events: none; }
    .chip { background: rgba(8, 12, 18, .78); border: 1px solid rgba(122, 151, 188, .35); border-radius: 999px; padding: 4px 9px; font-size: 11px; color: #d8e6f5; white-space: nowrap; }
    .chip.error { color: #ffb3b3; border-color: #7a2f3a; }
    .fs-toggle { position: absolute; top: 10px; right: 10px; margin: 0; padding: 6px 11px; background: rgba(14, 20, 29, .86); border-color: #49617f; }
    .viewer-controls { display: flex; gap: 16px; flex-wrap: wrap; align-items: flex-start; }
    .viewer.fullscreen .viewer-controls { position: absolute; left: 50%; bottom: 18px; transform: translateX(-50%); z-index: 5; background: rgba(10, 15, 22, .88); padding: 10px; border: 1px solid #34455f; border-radius: 14px; backdrop-filter: blur(8px); max-width: calc(100vw - 24px); box-shadow: 0 10px 30px rgba(0,0,0,.45); }
    .ptz-block { display: flex; flex-direction: column; gap: 8px; }
    .ptz-pad { display: grid; grid-template-columns: repeat(3, 50px); grid-template-rows: repeat(3, 42px); gap: 6px; }
    .ptz-pad button { margin: 0; width: 100%; height: 100%; padding: 0; background: #27364c; font-size: 20px; line-height: 1; }
    .ptz-pad button:hover { background: #37506d; }
    .ptz-pad .up { grid-column: 2; grid-row: 1; }
    .ptz-pad .left { grid-column: 1; grid-row: 2; }
    .ptz-pad .home { grid-column: 2; grid-row: 2; background: #245c3b; font-size: 12px; }
    .ptz-pad .home:hover { background: #2f7a4e; }
    .ptz-pad .right { grid-column: 3; grid-row: 2; }
    .ptz-pad .down { grid-column: 2; grid-row: 3; }
    .ptz-options { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; font-size: 11px; color: #8fa3bd; }
    .ptz-options select { width: auto; min-width: 92px; margin: 0; padding: 5px; font-size: 12px; }
    .ptz-options button { margin: 0; padding: 5px 8px; font-size: 11px; background: #27364c; }
    .ptz-options button:hover { background: #37506d; }
    .side-controls { flex: 1; min-width: 250px; display: flex; flex-direction: column; gap: 8px; }
    .settings { display: flex; gap: 8px; flex-wrap: wrap; align-items: center; }
    .settings label { font-size: 11px; color: #8fa3bd; }
    .settings select { width: auto; min-width: 155px; max-width: 100%; margin: 0; padding: 6px; font-size: 12px; }
    .zoom-row { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
    .zoom-row button { margin: 0; min-width: 42px; background: #27364c; }
    .zoom-label { font-size: 12px; color: #c6d6e8; min-width: 118px; text-align: center; }
    .audio-toggle { margin: 0; background: #27364c; }
    .audio-toggle.active { background: #245c3b; }
    .audio-toggle.active:hover { background: #2f7a4e; }
    .meta { font-size: 12px; color: #8fa3bd; word-break: break-all; margin: 0; }
    .error { color: #ff8b8b; }
    footer { padding: 10px 20px; color: #8fa3bd; font-size: 13px; border-top: 1px solid #2b3a50; }
    @media (max-width: 760px) {
        .layout { flex-direction: column; }
        .sidebar { width: 100%; }
        .viewer-controls { gap: 10px; }
        .side-controls { min-width: 0; }
    }
"#;

const WINDOW_TITLE: &str = "Onvif Visor por dmlan";

/// Reproduce el PCM del endpoint `/audio/{id}` con la Web Audio API.
///
/// No se usa un elemento `<audio>`: el sonido se programa directamente en el
/// reloj de audio del WebView. Así no aparece ningún reproductor y se evita el
/// búfer del decodificador MP3. Si la red acumula más de ~350 ms, se salta al
/// directo para mantener la conversación en tiempo real.
const AUDIO_JS: &str = include_str!("audio.js");

fn main() {
    state::init();

    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, WindowBuilder};
        let mut config = Config::new()
            .with_window(WindowBuilder::new().with_title(WINDOW_TITLE))
            // Sin barra de menú nativa (File/Edit/Window...).
            .with_menu(None);
        // Icono de cámara de seguridad: RGBA en bruto generado por
        // `scripts/generate-icon.py`. Se usa `from_rgba` para no enlazar el
        // decodificador de imágenes (ahorra ~1 MB en el ejecutable).
        if let Ok(icon) = dioxus::desktop::tao::window::Icon::from_rgba(
            include_bytes!("../../../assets/icon-128.rgba").to_vec(),
            128,
            128,
        ) {
            config = config.with_icon(icon);
        }
        dioxus::LaunchBuilder::desktop()
            .with_cfg(config)
            .launch(app);
    }

    #[cfg(all(not(feature = "desktop"), feature = "mobile"))]
    dioxus::launch(app);
}

fn app() -> Element {
    let cameras = use_signal(|| STATE.cameras.lock().unwrap().clone());
    let active = use_signal(|| None::<Camera>);
    let profiles = use_signal(Vec::<ProfileInfo>::new);
    let token = use_signal(|| None::<String>);
    let stream_url = use_signal(String::new);
    let snapshot_url = use_signal(String::new);
    let mut stream_error = use_signal(String::new);
    let status = use_signal(|| "Listo.".to_string());
    let busy = use_signal(|| false);

    let mut url = use_signal(String::new);
    let mut username = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut remember = use_signal(|| false);

    let mut editing = use_signal(|| None::<Camera>);
    let mut auth_required = use_signal(|| false);
    let mut edit_name = use_signal(String::new);
    let mut edit_url = use_signal(String::new);
    let mut edit_user = use_signal(String::new);
    let mut edit_pass = use_signal(String::new);
    let mut edit_remember = use_signal(|| false);

    let video_revision = use_signal(|| 0u64);
    let quality = use_signal(StreamQuality::default);
    let digital_zoom = use_signal(|| 1.0f32);
    let mut audio_enabled = use_signal(|| false);
    let mut fullscreen = use_signal(|| false);
    let mut ptz_step = use_signal(|| 0.04f32);
    let mut stats = use_signal(|| None::<StreamStats>);

    // Define el reproductor Web Audio y desbloquea el AudioContext con el primer gesto.
    use_hook(|| {
        spawn(async move {
            let _ = dioxus::document::eval(AUDIO_JS).await;
        });
    });

    // Arranca o detiene el audio PCM según el botón y la cámara activa.
    use_effect(move || {
        let enabled = audio_enabled();
        let id = active().map(|camera| camera.id).unwrap_or_default();
        let script = if enabled && !id.is_empty() {
            let id = serde_json::to_string(&id).unwrap_or_else(|_| "\"\"".to_string());
            let base = serde_json::to_string(VIDEO_BASE).unwrap_or_else(|_| "\"\"".to_string());
            format!(
                "{AUDIO_JS}\nwindow.__onvifAudio && window.__onvifAudio.start({id}, {base});"
            )
        } else {
            format!("{AUDIO_JS}\nwindow.__onvifAudio && window.__onvifAudio.stop();")
        };
        spawn(async move {
            let _ = dioxus::document::eval(&script).await;
        });
    });

    // Refresca cada segundo el último error del puente MJPEG para hacerlo visible en la UI.
    use_future(move || {
        async move {
            loop {
                let error = active()
                    .and_then(|camera| STATE.video.last_error(&camera.id))
                    .unwrap_or_default();
                stream_error.set(error);
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    });

    // Consulta las estadísticas reales del puente (fps, tamaño, bitrate) con JS.
    use_future(move || {
        async move {
            loop {
                let Some(id) = active().map(|camera| camera.id) else {
                    stats.set(None);
                    tokio::time::sleep(Duration::from_secs(1)).await;
                    continue;
                };
                let script = format!(
                    r#"
                    try {{
                        const response = await fetch("{VIDEO_BASE}/stats/{id}", {{ cache: "no-store" }});
                        if (!response.ok) return null;
                        return await response.json();
                    }} catch (_error) {{
                        return null;
                    }}
                    "#
                );
                if let Ok(value) = dioxus::document::eval(&script).await {
                    if value.is_null() {
                        stats.set(None);
                    } else {
                        stats.set(serde_json::from_value(value).ok());
                    }
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    });

    let current_profile = profiles()
        .into_iter()
        .find(|profile| token().as_deref() == Some(profile.token.as_str()));
    let ptz_available = token().is_some()
        && current_profile
            .as_ref()
            .map(|profile| profile.has_ptz)
            .unwrap_or(false);

    let live_stats = stats();
    let has_live = live_stats
        .as_ref()
        .map(|value| value.frames > 0)
        .unwrap_or(false);
    let fps_text = if has_live {
        format!("{:.1} fps", live_stats.as_ref().unwrap().fps)
    } else {
        "fps: midiendo…".to_string()
    };
    let resolution_text = if has_live {
        let value = live_stats.as_ref().unwrap();
        format!("{}×{}", value.width, value.height)
    } else {
        current_profile
            .as_ref()
            .map(ProfileInfo::resolution_label)
            .unwrap_or_else(|| "resolución —".to_string())
    };
    let bitrate_text = live_stats
        .as_ref()
        .filter(|value| value.bitrate_kbps > 0.0)
        .map(|value| format!("{:.0} kbps", value.bitrate_kbps))
        .unwrap_or_else(|| "bitrate —".to_string());
    let zoom_text = format!("{:.2}×", digital_zoom());
    let profile_detail = current_profile
        .as_ref()
        .map(|profile| {
            format!(
                "{} · {} · {} · {} fps máx · {} kbps · audio {}",
                profile.name,
                profile.encoding,
                profile.resolution_label(),
                profile.fps,
                profile.bitrate_kbps,
                profile.audio.as_deref().unwrap_or("no anunciado")
            )
        })
        .unwrap_or_else(|| "Selecciona un perfil para ver sus datos.".to_string());
    let is_fullscreen = fullscreen();

    rsx! {
        style { {CSS} }
        div { class: if is_fullscreen { "app fullscreen" } else { "app" },
            if !is_fullscreen {
                header {
                    h1 { "{WINDOW_TITLE}" }
                    small { "Descubrimiento ONVIF · vídeo RTSP · PTZ determinista · audio" }
                }
            }
            main { class: if is_fullscreen { "layout fullscreen" } else { "layout" },
                if !is_fullscreen {
                    aside { class: "sidebar",
                        h2 { "Cámaras" }
                        button {
                            disabled: busy(),
                            onclick: move |_| {
                                spawn(discover_cameras(cameras, status, busy));
                            },
                            "Buscar en la red"
                        }
                        h2 { "Añadir manualmente" }
                        input { placeholder: "http://192.168.1.64/onvif/device_service", value: url(), oninput: move |e| url.set(e.value()) }
                        input { placeholder: "Usuario", value: username(), oninput: move |e| username.set(e.value()) }
                        input { placeholder: "Contraseña", r#type: "password", value: password(), oninput: move |e| password.set(e.value()) }
                        label { class: "check",
                            input { r#type: "checkbox", checked: remember(), onchange: move |e| remember.set(e.checked()) }
                            " Guardar credenciales en este dispositivo"
                        }
                        button {
                            onclick: move |_| {
                                spawn(add_camera(url(), username(), password(), remember(), cameras, status, url, username, password, remember));
                            },
                            "Añadir cámara"
                        }
                        ul { class: "camera-list",
                            {cameras().into_iter().map(|camera| {
                                // Verde solo si es la cámara activa y su stream está entregando fotogramas.
                                let is_live = active().as_ref().is_some_and(|current| current.id == camera.id)
                                    && stats().as_ref().is_some_and(|value| value.fps > 0.0 && value.error.is_none())
                                    && stream_error().is_empty();
                                let cam_connect = camera.clone();
                                let cam_edit = camera.clone();
                                let cam_delete_id = camera.id.clone();
                                rsx! {
                                    li { class: if is_live { "camera-row live" } else { "camera-row" },
                                        button {
                                            class: "connect",
                                            onclick: move |_| {
                                                spawn(connect_camera(
                                                    cam_connect.clone(), None, status, busy, profiles, token, stream_url, snapshot_url, active,
                                                    editing, auth_required, edit_name, edit_url, edit_user, edit_pass, edit_remember,
                                                    video_revision, quality, digital_zoom, audio_enabled,
                                                ));
                                            },
                                            "{camera.name} — {camera.device_url}"
                                        }
                                        button {
                                            class: "icon", title: "Editar",
                                            onclick: move |_| {
                                                open_editor(cam_edit.clone(), false, editing, edit_name, edit_url, edit_user, edit_pass, edit_remember, auth_required, status);
                                            },
                                            "✎"
                                        }
                                        button {
                                            class: "icon danger", title: "Eliminar",
                                            onclick: move |_| {
                                                spawn(delete_camera(cam_delete_id.clone(), cameras, editing, active, status, token, profiles, stream_url));
                                            },
                                            "✕"
                                        }
                                    }
                                }
                            })}
                        }
                        {
                            match editing() {
                                Some(camera) => rsx! {
                                    div { class: "editor",
                                        h2 { if auth_required() { "Credenciales requeridas" } else { "Editar cámara" } }
                                        input { placeholder: "Nombre", value: edit_name(), oninput: move |e| edit_name.set(e.value()) }
                                        input { placeholder: "URL del dispositivo", value: edit_url(), oninput: move |e| edit_url.set(e.value()) }
                                        input { placeholder: "Usuario", value: edit_user(), oninput: move |e| edit_user.set(e.value()) }
                                        input { placeholder: "Contraseña", r#type: "password", value: edit_pass(), oninput: move |e| edit_pass.set(e.value()) }
                                        label { class: "check",
                                            input { r#type: "checkbox", checked: edit_remember(), onchange: move |e| edit_remember.set(e.checked()) }
                                            " Recordar usuario y contraseña en este dispositivo"
                                        }
                                        p { class: "hint", "Sin la casilla marcada, la contraseña solo se conserva mientras la app esté abierta." }
                                        button {
                                            onclick: move |_| {
                                                spawn(save_camera(
                                                    camera.id.clone(), edit_name(), edit_url(), edit_user(), edit_pass(), edit_remember(),
                                                    auth_required(), cameras, editing, auth_required, status, busy, profiles, token,
                                                    stream_url, snapshot_url, active, edit_name, edit_url, edit_user, edit_pass, edit_remember,
                                                    video_revision, quality, digital_zoom, audio_enabled,
                                                ));
                                            },
                                            if auth_required() { "Guardar y conectar" } else { "Guardar" }
                                        }
                                        button {
                                            class: "secondary",
                                            onclick: move |_| { editing.set(None); auth_required.set(false); },
                                            "Cancelar"
                                        }
                                    }
                                },
                                None => rsx! {},
                            }
                        }
                    }
                }
                section { class: if is_fullscreen { "viewer fullscreen" } else { "viewer" },
                    {
                        match active() {
                            Some(camera) => rsx! {
                                if !is_fullscreen {
                                    h2 { "{camera.name}" }
                                }
                                div { class: "video-shell",
                                    img {
                                        key: "{video_revision()}",
                                        class: "video",
                                        src: format!("{VIDEO_BASE}/mjpeg/{}?v={}", camera.id, video_revision()),
                                        alt: "Vista de la cámara",
                                        ondoubleclick: move |_| {
                                            // Doble clic sobre la imagen: entrar o salir de pantalla completa.
                                            let next = !fullscreen();
                                            fullscreen.set(next);
                                            set_desktop_fullscreen(next);
                                        },
                                    }
                                    div { class: "video-hud",
                                        span { class: "chip", "{fps_text}" }
                                        span { class: "chip", "{resolution_text}" }
                                        span { class: "chip", "{bitrate_text}" }
                                        span { class: "chip", "{quality().label()}" }
                                        if digital_zoom() > 1.001 {
                                            span { class: "chip", "Zoom {zoom_text}" }
                                        }
                                        if !stream_error().is_empty() {
                                            span { class: "chip error", "Error de imagen" }
                                        }
                                    }
                                    button {
                                        class: "fs-toggle",
                                        title: if is_fullscreen { "Volver a la ventana normal" } else { "Pantalla completa" },
                                        onclick: move |_| {
                                            let next = !fullscreen();
                                            fullscreen.set(next);
                                            set_desktop_fullscreen(next);
                                        },
                                        if is_fullscreen { "⤡ Salir" } else { "⛶ Pantalla completa" }
                                    }
                                }
                                div { class: "viewer-controls",
                                    div { class: "ptz-block",
                                        div { class: "ptz-pad",
                                            button {
                                                class: "up", title: "Arriba", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_relative(token(), 0.0, ptz_step(), 0.0, status)); },
                                                "↑"
                                            }
                                            button {
                                                class: "left", title: "Izquierda", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_relative(token(), -ptz_step(), 0.0, 0.0, status)); },
                                                "←"
                                            }
                                            button {
                                                class: "home", title: "Volver a la posición home", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_home(token(), status)); },
                                                "HOME"
                                            }
                                            button {
                                                class: "right", title: "Derecha", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_relative(token(), ptz_step(), 0.0, 0.0, status)); },
                                                "→"
                                            }
                                            button {
                                                class: "down", title: "Abajo", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_relative(token(), 0.0, -ptz_step(), 0.0, status)); },
                                                "↓"
                                            }
                                        }
                                        div { class: "ptz-options",
                                            label { "Paso" }
                                            select {
                                                onchange: move |event| {
                                                    if let Ok(value) = event.value().parse::<f32>() {
                                                        ptz_step.set(value);
                                                    }
                                                },
                                                option { value: "0.02", selected: (ptz_step() - 0.02).abs() < 0.001, "Fino" }
                                                option { value: "0.04", selected: (ptz_step() - 0.04).abs() < 0.001, "Normal" }
                                                option { value: "0.08", selected: (ptz_step() - 0.08).abs() < 0.001, "Amplio" }
                                            }
                                            button {
                                                title: "Guardar la posición actual como HOME", disabled: !ptz_available,
                                                onclick: move |_| { spawn(ptz_save_home(token(), status)); },
                                                "Guardar HOME"
                                            }
                                        }
                                    }
                                    div { class: "side-controls",
                                        div { class: "zoom-row",
                                            button {
                                                class: "secondary", title: "Alejar el zoom digital",
                                                onclick: move |_| {
                                                    change_zoom(-0.25, active, digital_zoom, video_revision, status);
                                                },
                                                "−"
                                            }
                                            span { class: "zoom-label", "Zoom visor {zoom_text}" }
                                            button {
                                                class: "secondary", title: "Acercar el zoom digital",
                                                onclick: move |_| {
                                                    change_zoom(0.25, active, digital_zoom, video_revision, status);
                                                },
                                                "+"
                                            }
                                            button {
                                                class: if audio_enabled() { "audio-toggle active" } else { "audio-toggle" },
                                                onclick: move |_| { audio_enabled.set(!audio_enabled()); },
                                                if audio_enabled() { "🔊 Silenciar" } else { "🔈 Escuchar" }
                                            }
                                        }
                                        div { class: "settings",
                                            label { "Perfil" }
                                            select {
                                                onchange: move |event| {
                                                    if let Some(cam) = active() {
                                                        spawn(connect_camera(
                                                            cam, Some(event.value()), status, busy, profiles, token, stream_url, snapshot_url, active,
                                                            editing, auth_required, edit_name, edit_url, edit_user, edit_pass, edit_remember,
                                                            video_revision, quality, digital_zoom, audio_enabled,
                                                        ));
                                                    }
                                                },
                                                for profile in profiles() {
                                                    option {
                                                        value: profile.token.clone(),
                                                        selected: token().as_deref() == Some(profile.token.as_str()),
                                                        "{profile.name} — {profile.resolution_label()} · {profile.fps} fps"
                                                    }
                                                }
                                            }
                                            label { "Calidad" }
                                            select {
                                                onchange: move |event| {
                                                    if let Some(next) = StreamQuality::from_key(&event.value()) {
                                                        apply_quality(next, active, quality, video_revision, status);
                                                    }
                                                },
                                                for option in StreamQuality::ALL {
                                                    option {
                                                        value: option.key(),
                                                        selected: quality() == option,
                                                        "{option.label()} — {option.detail()}"
                                                    }
                                                }
                                            }
                                        }
                                        p { class: "hint", "PTZ por pasos fijos (RelativeMove). Mueve la cámara y pulsa «Guardar HOME» para guardar esa posición como preset HOME; el botón HOME vuelve a ella. El zoom del visor es digital; el zoom ONVIF de esta cámara no modifica la imagen." }
                                    }
                                }
                                if !is_fullscreen {
                                    p { class: "meta", "{profile_detail}" }
                                    p { class: "hint", "PROFILE_000 es el stream principal (máxima resolución); PROFILE_001 es el substream (menor resolución y bitrate, más fluido)." }
                                    p { class: "meta", "RTSP: {stream_url()}" }
                                    p { class: "meta", "Snapshot: {snapshot_url()}" }
                                    if !stream_error().is_empty() {
                                        p { class: "meta error", "Error de imagen: {stream_error()}" }
                                    }
                                }
                            },
                            None => rsx! {
                                div { class: "placeholder", "Descubre una cámara o añádela manualmente para empezar." }
                            },
                        }
                    }
                }
            }
            if !is_fullscreen {
                footer { p { class: if status().starts_with("Error") { "error" } else { "" }, "{status()}" } }
            }
        }
    }
}

fn set_desktop_fullscreen(enabled: bool) {
    #[cfg(feature = "desktop")]
    {
        dioxus::desktop::window().set_fullscreen(enabled);
    }
    #[cfg(not(feature = "desktop"))]
    {
        let _ = enabled;
    }
}

fn apply_quality(
    next: StreamQuality,
    active: Signal<Option<Camera>>,
    mut quality: Signal<StreamQuality>,
    mut video_revision: Signal<u64>,
    mut status: Signal<String>,
) {
    quality.set(next);
    if let Some(camera) = active() {
        STATE.video.set_quality(&camera.id, next);
        video_revision.set(video_revision() + 1);
        status.set(format!(
            "Calidad «{}» aplicada: {}.",
            next.label(),
            next.detail()
        ));
    } else {
        status.set(format!("Calidad «{}» preparada.", next.label()));
    }
}

fn change_zoom(
    delta: f32,
    active: Signal<Option<Camera>>,
    mut digital_zoom: Signal<f32>,
    mut video_revision: Signal<u64>,
    mut status: Signal<String>,
) {
    let Some(camera) = active() else {
        return;
    };
    let next = (digital_zoom() + delta).clamp(1.0, 4.0);
    if (next - digital_zoom()).abs() < 0.001 {
        return;
    }
    digital_zoom.set(next);
    STATE.video.set_digital_zoom(&camera.id, next);
    video_revision.set(video_revision() + 1);
    status.set(format!("Zoom digital del visor: {next:.2}×"));
}

fn is_auth_error(err: &str) -> bool {
    let e = err.to_ascii_lowercase();
    e.contains("not authorized")
        || e.contains("unauthorized")
        || e.contains("sender not authorized")
        || e.contains("authentication")
        || e.contains("401")
}

fn open_editor(
    camera: Camera,
    auth: bool,
    mut editing: Signal<Option<Camera>>,
    mut edit_name: Signal<String>,
    mut edit_url: Signal<String>,
    mut edit_user: Signal<String>,
    mut edit_pass: Signal<String>,
    mut edit_remember: Signal<bool>,
    mut auth_required: Signal<bool>,
    mut status: Signal<String>,
) {
    edit_name.set(camera.name.clone());
    edit_url.set(camera.device_url.clone());
    edit_user.set(camera.username.clone());
    edit_pass.set(camera.password.clone());
    edit_remember.set(camera.remember);
    editing.set(Some(camera));
    auth_required.set(auth);
    if auth {
        status.set("La cámara requiere usuario y contraseña. Introdúcelos y pulsa «Guardar y conectar».".to_string());
    }
}

async fn discover_cameras(mut cameras: Signal<Vec<Camera>>, mut status: Signal<String>, mut busy: Signal<bool>) {
    busy.set(true);
    status.set("Buscando cámaras en la red…".to_string());

    let result = STATE
        .call(async move {
            discovery::discover(Duration::from_secs(4))
                .await
                .map_err(|err| err.to_string())
        })
        .await;

    busy.set(false);
    match result {
        Ok(Ok(found)) => {
            let mut stored = STATE.cameras.lock().unwrap();
            let mut added = 0;
            for camera in &found {
                if !stored.iter().any(|c| c.device_url == camera.device_url) {
                    stored.push(camera.clone());
                    added += 1;
                }
            }
            if let Err(err) = store::save(&stored) {
                status.set(format!("Error al guardar: {err}"));
            } else {
                cameras.set(stored.clone());
                status.set(format!("{} cámara(s) encontradas, {} nuevas", found.len(), added));
            }
        }
        Ok(Err(err)) => status.set(format!("Error: {err}")),
        Err(_) => status.set("Error: tarea de descubrimiento cancelada".to_string()),
    }
}

async fn add_camera(
    url: String,
    username: String,
    password: String,
    remember: bool,
    mut cameras: Signal<Vec<Camera>>,
    mut status: Signal<String>,
    mut url_signal: Signal<String>,
    mut username_signal: Signal<String>,
    mut password_signal: Signal<String>,
    mut remember_signal: Signal<bool>,
) {
    if url.trim().is_empty() {
        status.set("Error: introduce la URL del dispositivo".to_string());
        return;
    }
    let mut camera = Camera::new(Camera::name_from_url(&url), url, username, password);
    camera.remember = remember;
    let mut stored = STATE.cameras.lock().unwrap();
    stored.push(camera);
    if let Err(err) = store::save(&stored) {
        status.set(format!("Error al guardar: {err}"));
    } else {
        cameras.set(stored.clone());
        url_signal.set(String::new());
        username_signal.set(String::new());
        password_signal.set(String::new());
        remember_signal.set(false);
        status.set(if remember {
            "Cámara añadida con credenciales guardadas. Pulsa sobre ella para conectar.".to_string()
        } else {
            "Cámara añadida. La contraseña no se guardará en disco.".to_string()
        });
    }
}

#[allow(clippy::too_many_arguments)]
async fn save_camera(
    id: String,
    name: String,
    device_url: String,
    username: String,
    password: String,
    remember: bool,
    reconnect: bool,
    mut cameras: Signal<Vec<Camera>>,
    mut editing: Signal<Option<Camera>>,
    mut auth_required: Signal<bool>,
    mut status: Signal<String>,
    busy: Signal<bool>,
    profiles: Signal<Vec<ProfileInfo>>,
    token: Signal<Option<String>>,
    stream_url: Signal<String>,
    snapshot_url: Signal<String>,
    active: Signal<Option<Camera>>,
    edit_name: Signal<String>,
    edit_url: Signal<String>,
    edit_user: Signal<String>,
    edit_pass: Signal<String>,
    edit_remember: Signal<bool>,
    video_revision: Signal<u64>,
    quality: Signal<StreamQuality>,
    digital_zoom: Signal<f32>,
    audio_enabled: Signal<bool>,
) {
    if device_url.trim().is_empty() {
        status.set("Error: la URL del dispositivo no puede estar vacía".to_string());
        return;
    }

    let updated = Camera {
        id,
        name: if name.trim().is_empty() {
            Camera::name_from_url(&device_url)
        } else {
            name
        },
        device_url: device_url.trim().to_string(),
        username,
        password,
        remember,
    };

    {
        let mut stored = STATE.cameras.lock().unwrap();
        if let Some(existing) = stored.iter_mut().find(|c| c.id == updated.id) {
            *existing = updated.clone();
        } else {
            stored.push(updated.clone());
        }
        if let Err(err) = store::save(&stored) {
            status.set(format!("Error al guardar: {err}"));
            return;
        }
        cameras.set(stored.clone());
    }

    editing.set(None);
    auth_required.set(false);
    status.set(if remember {
        "Cámara guardada con credenciales (texto plano en cameras.json).".to_string()
    } else {
        "Cámara guardada. La contraseña solo se conserva en memoria.".to_string()
    });

    if reconnect {
        connect_camera(
            updated, None, status, busy, profiles, token, stream_url, snapshot_url, active,
            editing, auth_required, edit_name, edit_url, edit_user, edit_pass, edit_remember,
            video_revision, quality, digital_zoom, audio_enabled,
        )
        .await;
    }
}

async fn delete_camera(
    id: String,
    mut cameras: Signal<Vec<Camera>>,
    mut editing: Signal<Option<Camera>>,
    mut active: Signal<Option<Camera>>,
    mut status: Signal<String>,
    mut token: Signal<Option<String>>,
    mut profiles: Signal<Vec<ProfileInfo>>,
    mut stream_url: Signal<String>,
) {
    {
        let mut stored = STATE.cameras.lock().unwrap();
        stored.retain(|c| c.id != id);
        if let Err(err) = store::save(&stored) {
            status.set(format!("Error al guardar: {err}"));
            return;
        }
        cameras.set(stored.clone());
    }
    editing.set(None);

    if active().as_ref().map(|c| c.id.as_str()) == Some(id.as_str()) {
        STATE.video.unregister(&id);
        *STATE.session.lock().await = None;
        active.set(None);
        profiles.set(Vec::new());
        token.set(None);
        stream_url.set(String::new());
        status.set("Cámara eliminada y desconectada.".to_string());
    } else {
        status.set("Cámara eliminada.".to_string());
    }
}

#[allow(clippy::too_many_arguments)]
async fn connect_camera(
    camera: Camera,
    profile: Option<String>,
    mut status: Signal<String>,
    mut busy: Signal<bool>,
    mut profiles: Signal<Vec<ProfileInfo>>,
    mut token: Signal<Option<String>>,
    mut stream_url: Signal<String>,
    mut snapshot_url: Signal<String>,
    mut active: Signal<Option<Camera>>,
    editing: Signal<Option<Camera>>,
    auth_required: Signal<bool>,
    edit_name: Signal<String>,
    edit_url: Signal<String>,
    edit_user: Signal<String>,
    edit_pass: Signal<String>,
    edit_remember: Signal<bool>,
    mut video_revision: Signal<u64>,
    quality: Signal<StreamQuality>,
    mut digital_zoom: Signal<f32>,
    mut audio_enabled: Signal<bool>,
) {
    status.set(format!("Conectando con {}…", camera.name));
    busy.set(true);

    let previous = active();
    let cam = camera.clone();
    let requested_profile = profile.clone();
    let result = STATE
        .call(async move {
            let client = CameraClient::connect(&cam)
                .await
                .map_err(|err| err.to_string())?;
            let view = client
                .view(&cam, requested_profile.as_deref())
                .await
                .map_err(|err| err.to_string())?;
            Ok::<(CameraClient, CameraView, Option<String>), String>((client, view, requested_profile))
        })
        .await;

    busy.set(false);
    match result {
        Ok(Ok((client, view, requested))) => {
            let selected = requested
                .filter(|p| view.profiles.iter().any(|info| &info.token == p))
                .or_else(|| view.profiles.first().map(|p| p.token.clone()));
            *STATE.session.lock().await = Some(client);
            if let Some(old) = previous {
                if old.id != camera.id {
                    STATE.video.unregister(&old.id);
                }
            }
            snapshot_url.set(view.snapshot.uri.clone());
            STATE.video.register_rtsp(
                camera.id.clone(),
                view.stream_url.clone(),
                view.snapshot.username.clone(),
                view.snapshot.password.clone(),
            );
            STATE.video.set_quality(&camera.id, quality());
            STATE.video.set_digital_zoom(&camera.id, 1.0);
            STATE.video.register(camera.id.clone(), view.snapshot);
            profiles.set(view.profiles.clone());
            token.set(selected);
            stream_url.set(view.stream_url);
            active.set(Some(camera.clone()));
            digital_zoom.set(1.0);
            audio_enabled.set(false);
            video_revision.set(video_revision() + 1);
            status.set(format!("Conectado: {}", camera.name));
        }
        Ok(Err(err)) => {
            if is_auth_error(&err) {
                open_editor(
                    camera, true, editing, edit_name, edit_url, edit_user, edit_pass, edit_remember,
                    auth_required, status,
                );
            } else {
                status.set(format!("Error: {err}"));
            }
        }
        Err(_) => status.set("Error: tarea de conexión cancelada".to_string()),
    }
}

async fn ptz_relative(
    token: Option<String>,
    pan: f32,
    tilt: f32,
    zoom: f32,
    mut status: Signal<String>,
) {
    let Some(token) = token else {
        status.set("Error: no hay perfil PTZ seleccionado".to_string());
        return;
    };

    let session = STATE.session.clone();
    let result = STATE
        .call(async move {
            let guard = session.lock().await;
            let client = guard.as_ref().ok_or_else(|| "sin cámara conectada".to_string())?;
            client
                .ptz_relative(&token, pan, tilt, zoom)
                .await
                .map_err(|err| err.to_string())
        })
        .await;

    match result {
        Ok(Ok(())) => status.set("PTZ: paso relativo enviado".to_string()),
        Ok(Err(err)) => status.set(format!("Error PTZ: {err}")),
        Err(_) => status.set("Error: tarea PTZ cancelada".to_string()),
    }
}

async fn ptz_home(token: Option<String>, mut status: Signal<String>) {
    let Some(token) = token else {
        status.set("Error: no hay perfil PTZ seleccionado".to_string());
        return;
    };

    let session = STATE.session.clone();
    let result = STATE
        .call(async move {
            let guard = session.lock().await;
            let client = guard.as_ref().ok_or_else(|| "sin cámara conectada".to_string())?;
            client
                .ptz_home(&token)
                .await
                .map_err(|err| err.to_string())
        })
        .await;

    match result {
        Ok(Ok(())) => status.set(
            "PTZ: volviendo a HOME (preset guardado o home de fábrica)".to_string(),
        ),
        Ok(Err(err)) => status.set(format!("Error PTZ home: {err}")),
        Err(_) => status.set("Error: tarea PTZ cancelada".to_string()),
    }
}

async fn ptz_save_home(token: Option<String>, mut status: Signal<String>) {
    let Some(token) = token else {
        status.set("Error: no hay perfil PTZ seleccionado".to_string());
        return;
    };

    let session = STATE.session.clone();
    let result = STATE
        .call(async move {
            let guard = session.lock().await;
            let client = guard.as_ref().ok_or_else(|| "sin cámara conectada".to_string())?;
            client
                .ptz_set_home(&token)
                .await
                .map_err(|err| err.to_string())
        })
        .await;

    match result {
        Ok(Ok(())) => status.set(
            "PTZ: posición guardada como HOME (preset HOME de la cámara). El botón HOME volverá aquí."
                .to_string(),
        ),
        Ok(Err(err)) => status.set(format!("Error al guardar HOME: {err}")),
        Err(_) => status.set("Error: tarea PTZ cancelada".to_string()),
    }
}

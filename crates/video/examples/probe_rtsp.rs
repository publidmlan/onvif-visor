//! Prueba manual del puente RTSP -> MJPEG con la cámara real.
//!   cargo run -p onvif-viewer-video --example probe_rtsp
//!
//! Variables: ONVIF_RTSP_URL, ONVIF_USER, ONVIF_PASSWORD.
//!   curl.exe http://127.0.0.1:8788/health
//!   curl.exe -o snapshot.jpg http://127.0.0.1:8788/snapshot/probe
//!   curl.exe --max-time 6 -o stream.mjpg http://127.0.0.1:8788/mjpeg/probe

use onvif_viewer_video::{serve, VideoState};

#[tokio::main]
async fn main() {
    let rtsp_url = std::env::var("ONVIF_RTSP_URL")
        .unwrap_or_else(|_| "rtsp://192.168.1.64:554/Streaming/Channels/101".to_string());
    let user = std::env::var("ONVIF_USER").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("ONVIF_PASSWORD").unwrap_or_default();

    let state = VideoState::default();
    state.register_rtsp("probe", rtsp_url, user, password);
    println!("servidor de prueba en http://127.0.0.1:8788");
    serve(state, "127.0.0.1:8788").await.unwrap();
}

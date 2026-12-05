//! Aplica un paso de zoom relativo y sale.
//!   cargo run -p onvif-viewer-core --example probe_zoom_step -- +0.5
//!
//! Variables: ONVIF_DEVICE_URL, ONVIF_USER, ONVIF_PASSWORD.

use oxvif::OnvifSession;
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() {
    let delta: f32 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0.0".to_string())
        .parse()
        .expect("delta numérico");

    let device_url = std::env::var("ONVIF_DEVICE_URL")
        .unwrap_or_else(|_| "http://192.168.1.64/onvif/device_service".to_string());
    let user = std::env::var("ONVIF_USER").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("ONVIF_PASSWORD").unwrap_or_default();

    let session = OnvifSession::builder(device_url)
        .with_credentials(user, password)
        .with_auto_clock_sync()
        .build()
        .await
        .expect("session");

    println!(
        "relative zoom {delta}: {:?}",
        session.ptz_relative_move("PROFILE_000", 0.0, 0.0, delta).await
    );
    sleep(Duration::from_millis(1500)).await;
}

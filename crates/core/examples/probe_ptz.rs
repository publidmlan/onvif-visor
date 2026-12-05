//! Prueba de movimientos PTZ reales y deterministas.
//!   cargo run -p onvif-viewer-core --example probe_ptz
//!
//! Variables: ONVIF_DEVICE_URL, ONVIF_USER, ONVIF_PASSWORD.

use oxvif::OnvifSession;
use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() {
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

    let profile = "PROFILE_000";

    println!("Estado inicial:");
    println!("{:?}", session.ptz_get_status(profile).await);

    println!("\nRelativeMove pan +0.05:");
    println!("{:?}", session.ptz_relative_move(profile, 0.05, 0.0, 0.0).await);
    sleep(Duration::from_millis(700)).await;

    println!("\nRelativeMove pan -0.05 (volver):");
    println!("{:?}", session.ptz_relative_move(profile, -0.05, 0.0, 0.0).await);
    sleep(Duration::from_millis(700)).await;

    println!("\nAbsoluteMove zoom 0.5:");
    println!("{:?}", session.ptz_absolute_move(profile, 0.0, 0.0, 0.5).await);
    sleep(Duration::from_millis(1000)).await;

    println!("\nRelativeMove zoom +0.1:");
    println!("{:?}", session.ptz_relative_move(profile, 0.0, 0.0, 0.1).await);
    sleep(Duration::from_millis(1000)).await;

    println!("\nContinuousMove zoom +0.5 durante 1 s:");
    println!("{:?}", session.ptz_continuous_move(profile, 0.0, 0.0, 0.5).await);
    sleep(Duration::from_millis(1000)).await;
    println!("Stop: {:?}", session.ptz_stop(profile).await);
    sleep(Duration::from_millis(500)).await;

    println!("\nVolver a zoom 0:");
    println!("{:?}", session.ptz_absolute_move(profile, 0.0, 0.0, 0.0).await);
    sleep(Duration::from_millis(1000)).await;

    println!("\nEstado final:");
    println!("{:?}", session.ptz_get_status(profile).await);
}

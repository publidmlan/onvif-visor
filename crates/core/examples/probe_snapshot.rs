//! Prueba manual con una cámara real:
//!   cargo run -p onvif-viewer-core --example probe_snapshot
//!
//! Variables: ONVIF_DEVICE_URL, ONVIF_USER, ONVIF_PASSWORD.
//! Imprime la URI exacta de GetSnapshotUri y el error completo de oxvif.

use oxvif::health::snapshot::{SnapshotOptions, fetch};
use onvif_viewer_core::{Camera, CameraClient};

#[tokio::main]
async fn main() {
    let camera = Camera::new(
        "Speed B18T",
        std::env::var("ONVIF_DEVICE_URL")
            .unwrap_or_else(|_| "http://192.168.1.64/onvif/device_service".to_string()),
        std::env::var("ONVIF_USER").unwrap_or_else(|_| "admin".to_string()),
        std::env::var("ONVIF_PASSWORD").unwrap_or_default(),
    );

    let client = CameraClient::connect(&camera)
        .await
        .expect("no se pudo conectar por ONVIF");
    let view = client.view(&camera, None).await.expect("view falló");

    println!("PERFILES:");
    for profile in &view.profiles {
        println!("  {} ptz={}", profile.token, profile.has_ptz);
    }
    println!("RTSP: {}", view.stream_url);
    println!("SNAPSHOT_URI: {}", view.snapshot.uri);
    println!("DEVICE_URL: {}", view.snapshot.device_url);

    let credentials = Some((
        view.snapshot.username.as_str(),
        view.snapshot.password.as_str(),
    ));
    match fetch(
        &view.snapshot.uri,
        &view.snapshot.device_url,
        credentials,
        &SnapshotOptions::default(),
    )
    .await
    {
        Ok((jpeg, kind)) => println!("OK: {} bytes, kind={kind}", jpeg.len()),
        Err(err) => {
            eprintln!("DEBUG_ERROR: {err:?}");
            eprintln!("DISPLAY_ERROR: {err}");
        }
    }

    match onvif_viewer_core::preview::fetch_snapshot(&view.snapshot).await {
        Ok(jpeg) => println!("PREVIEW OK: {} bytes", jpeg.len()),
        Err(err) => eprintln!("PREVIEW ERROR: {err:?}"),
    }
}

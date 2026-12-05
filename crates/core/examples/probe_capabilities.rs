//! Inventario completo de la cámara real (SOAP ONVIF).
//!   cargo run -p onvif-viewer-core --example probe_capabilities
//!
//! Variables: ONVIF_DEVICE_URL, ONVIF_USER, ONVIF_PASSWORD.

use oxvif::OnvifSession;

macro_rules! show {
    ($label:expr, $future:expr) => {
        match $future.await {
            Ok(value) => println!("{}: {:#?}", $label, value),
            Err(err) => println!("{}: ERROR {}", $label, err),
        }
    };
}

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

    println!("===== DEVICE INFO =====");
    show!("DeviceInfo", session.get_device_info());

    println!("===== CAPABILITIES =====");
    println!("{:#?}", session.capabilities());
    show!("Services", session.get_services());
    show!("Hostname", session.get_hostname());
    show!("Scopes", session.get_scopes());
    show!("Users", session.get_users());
    show!("NetworkInterfaces", session.get_network_interfaces());
    show!("SystemUris", session.get_system_uris());

    println!("===== MEDIA PROFILES =====");
    let profiles = match session.get_profiles().await {
        Ok(profiles) => profiles,
        Err(err) => {
            println!("GetProfiles ERROR: {err}");
            return;
        }
    };
    for profile in &profiles {
        println!("---------------------------------------------");
        println!(
            "PROFILE token={} name={:?} fixed={} ptz_config={:?}",
            profile.token, profile.name, profile.fixed, profile.ptz_config_token
        );
        if let Some(token) = &profile.video_encoder_token {
            show!("  VideoEncoderConfiguration", session.get_video_encoder_configuration(token));
            show!("  VideoEncoderOptions", session.get_video_encoder_configuration_options(token));
        }
        if let Some(token) = &profile.video_source_config_token {
            show!("  VideoSourceConfiguration", session.get_video_source_configuration(token));
        }
        if let Some(token) = &profile.audio_encoder_token {
            show!("  AudioEncoderConfiguration", session.get_audio_encoder_configuration(token));
        }
        show!("  StreamUri", session.get_stream_uri(&profile.token));
        show!("  SnapshotUri", session.get_snapshot_uri(&profile.token));
        if let Some(token) = &profile.ptz_config_token {
            show!("  PtzConfiguration", session.ptz_get_configuration(token));
            show!("  PtzConfigurationOptions", session.ptz_get_configuration_options(token));
        }
        show!("  PtzStatus", session.ptz_get_status(&profile.token));
        show!("  PtzPresets", session.ptz_get_presets(&profile.token));
    }

    println!("===== PTZ NODES / SERVICE =====");
    show!("PtzServiceCapabilities", session.ptz_get_service_capabilities());
    show!("PtzNodes", session.ptz_get_nodes());

    println!("===== VIDEO SOURCES / IMAGING =====");
    show!("VideoSources", session.get_video_sources());
    show!("VideoSourceConfigurations", session.get_video_source_configurations());
    let configurations = session.get_video_source_configurations().await.unwrap_or_default();
    for config in configurations {
        show!(
            "ImagingSettings",
            session.get_imaging_settings(&config.source_token)
        );
        show!(
            "ImagingOptions",
            session.get_imaging_options(&config.source_token)
        );
    }

    println!("===== AUDIO / OSD / EVENTS =====");
    show!("AudioSources", session.get_audio_sources());
    show!("AudioSourceConfigurations", session.get_audio_source_configurations());
    show!("AudioEncoderConfigurations", session.get_audio_encoder_configurations());
    show!("OsdConfigurations", session.get_osds(None));
    show!("EventProperties", session.get_event_properties());
}

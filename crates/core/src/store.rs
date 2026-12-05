use std::{env, fs, path::PathBuf};

use crate::{error::Result, model::Camera};

/// `%APPDATA%/onvif-viewer` en Windows y `$HOME/.onvif-viewer` en Linux/Android.
fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = env::var_os("APPDATA").map(PathBuf::from);

    #[cfg(not(target_os = "windows"))]
    let base = env::var_os("HOME").map(PathBuf::from);

    base.unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
        .join("onvif-viewer")
}

fn config_file() -> PathBuf {
    config_dir().join("cameras.json")
}

pub fn load() -> Result<Vec<Camera>> {
    let path = config_file();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let mut cameras: Vec<Camera> = serde_json::from_str(&fs::read_to_string(path)?)?;

    // Migración: versiones anteriores guardaban el nombre tal cual lo anuncia
    // WS-Discovery, con escapes como `%20`. Se normaliza una sola vez.
    let mut changed = false;
    for camera in &mut cameras {
        let decoded = crate::model::percent_decode(&camera.name);
        if decoded != camera.name {
            camera.name = decoded;
            changed = true;
        }
    }
    if changed {
        let _ = save(&cameras);
    }

    Ok(cameras)
}

pub fn save(cameras: &[Camera]) -> Result<()> {
    let path = config_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_string_pretty(cameras)?)?;
    Ok(())
}

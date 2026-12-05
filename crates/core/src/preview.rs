use oxvif::health::snapshot::{SnapshotOptions, fetch};

use crate::{error::{CoreError, Result}, model::SnapshotInfo};

/// Descarga un JPEG del endpoint `GetSnapshotUri` con Digest/Basic según ofrezca el dispositivo.
///
/// `oxvif` valida que el host del snapshot coincida con el del dispositivo y limita el tamaño
/// y el tiempo de descarga, lo que evita sorpresas con URLs manipuladas.
pub async fn fetch_snapshot(info: &SnapshotInfo) -> Result<Vec<u8>> {
    let credentials = (!info.username.is_empty()).then(|| (info.username.as_str(), info.password.as_str()));
    let (bytes, _kind) = fetch(
        &info.uri,
        &info.device_url,
        credentials,
        &SnapshotOptions::default(),
    )
    .await
    .map_err(|err| CoreError::Snapshot(err.to_string()))?;
    Ok(bytes)
}

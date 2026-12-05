use std::time::Duration;

use crate::{error::Result, model::Camera};

/// WS-Discovery sobre el multicast `239.255.255.250:3702`.
///
/// Devuelve sólo dispositivos que anuncian al menos una URL de servicio.
pub async fn discover(timeout: Duration) -> Result<Vec<Camera>> {
    let devices = oxvif::discovery::probe_result(timeout).await?;

    let cameras = devices
        .into_iter()
        .filter_map(|device| {
            let device_url = device.xaddrs.first()?.clone();
            let scope_name = device.scopes.iter().find_map(|scope| {
                scope
                    .strip_prefix("onvif://www.onvif.org/name/")
                    .filter(|name| !name.is_empty())
            });
            let name = scope_name
                .map(crate::model::percent_decode)
                .unwrap_or_else(|| Camera::name_from_url(&device_url));
            Some(Camera::new(name, device_url, String::new(), String::new()))
        })
        .collect();

    Ok(cameras)
}

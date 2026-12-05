use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("error de entrada/salida: {0}")]
    Io(#[from] std::io::Error),
    #[error("error de dispositivo ONVIF: {0}")]
    Onvif(#[from] oxvif::OnvifError),
    #[error("el dispositivo no anunció una URL de servicio válida")]
    NoDeviceUrl,
    #[error("el dispositivo no expone perfiles de medios")]
    NoProfiles,
    #[error("configuración: {0}")]
    Config(#[from] serde_json::Error),
    #[error("no se pudo descargar la imagen: {0}")]
    Snapshot(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

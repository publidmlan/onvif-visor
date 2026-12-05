use serde::{Deserialize, Serialize, Serializer, ser::SerializeStruct};

/// Cámara conocida por la aplicación.
///
/// Por defecto la contraseña NO se escribe en disco: se guarda como cadena vacía.
/// Si el usuario marca `remember`, se incluye en el JSON (texto plano).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Camera {
    pub id: String,
    pub name: String,
    /// URL del servicio de dispositivo, p. ej. `http://192.168.1.64/onvif/device_service`.
    pub device_url: String,
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub remember: bool,
}

impl Serialize for Camera {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let password: &str = if self.remember { self.password.as_str() } else { "" };
        let mut state = serializer.serialize_struct("Camera", 6)?;
        state.serialize_field("id", &self.id)?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("device_url", &self.device_url)?;
        state.serialize_field("username", &self.username)?;
        state.serialize_field("password", password)?;
        state.serialize_field("remember", &self.remember)?;
        state.end()
    }
}

impl Camera {
    pub fn new(
        name: impl Into<String>,
        device_url: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            device_url: device_url.into(),
            username: username.into(),
            password: password.into(),
            remember: false,
        }
    }

    /// Nombre legible derivado de la URL cuando el dispositivo no da más pistas.
    pub fn name_from_url(device_url: &str) -> String {
        let without_scheme = device_url.split("://").nth(1).unwrap_or(device_url);
        let host = without_scheme.split('/').next().unwrap_or(without_scheme);
        let host = host.split('@').last().unwrap_or(host);
        if host.is_empty() {
            "Cámara ONVIF".to_string()
        } else {
            host.to_string()
        }
    }
}

/// Decodifica los escapes `%XX` de un valor de scope ONVIF.
///
/// Los dispositivos anuncian el nombre en los scopes como URI percent-encoded:
/// `onvif://www.onvif.org/name/Speed%20B18T`. Sin decodificarlo, la lista de
/// cámaras mostraría literalmente `Speed%20B18T`.
///
/// Los `%` que no formen un escape válido se dejan tal cual. El resultado se
/// interpreta como UTF-8 (con reemplazo de secuencias inválidas).
pub fn percent_decode(input: &str) -> String {
    fn hex(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            b'A'..=b'F' => Some(byte - b'A' + 10),
            _ => None,
        }
    }

    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                out.push(high * 16 + low);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::percent_decode;

    #[test]
    fn decodes_spaces_and_unicode() {
        assert_eq!(percent_decode("Speed%20B18T"), "Speed B18T");
        assert_eq!(percent_decode("C%C3%A1mara%20Portal"), "Cámara Portal");
    }

    #[test]
    fn leaves_invalid_escapes_untouched() {
        assert_eq!(percent_decode("100% real"), "100% real");
        assert_eq!(percent_decode("abc%2"), "abc%2");
        assert_eq!(percent_decode("abc%ZZ"), "abc%ZZ");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileInfo {
    pub token: String,
    pub name: String,
    pub has_ptz: bool,
    /// Códec de vídeo, p. ej. `H264`.
    pub encoding: String,
    pub width: u32,
    pub height: u32,
    /// Fotogramas por segundo máximos configurados en el encoder.
    pub fps: u32,
    /// Bitrate máximo configurado en el encoder, en kbps.
    pub bitrate_kbps: u32,
    /// Resumen legible del audio asociado al perfil, si lo hay.
    pub audio: Option<String>,
}

impl ProfileInfo {
    /// `true` si el perfil parece ser el stream principal (mayor resolución).
    pub fn is_main_stream(&self) -> bool {
        self.width >= 1280 || self.height >= 720
    }

    pub fn resolution_label(&self) -> String {
        if self.width == 0 || self.height == 0 {
            "resolución desconocida".to_string()
        } else {
            format!("{}×{}", self.width, self.height)
        }
    }
}

/// Datos necesarios para descargar un snapshot con autenticación Digest.
#[derive(Debug, Clone)]
pub struct SnapshotInfo {
    pub uri: String,
    pub device_url: String,
    pub username: String,
    pub password: String,
}

/// Todo lo que la UI necesita para mostrar una cámara recién conectada.
#[derive(Debug, Clone)]
pub struct CameraView {
    pub profiles: Vec<ProfileInfo>,
    pub stream_url: String,
    pub snapshot: SnapshotInfo,
}

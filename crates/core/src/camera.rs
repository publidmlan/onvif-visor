use oxvif::OnvifSession;

use crate::{
    error::{CoreError, Result},
    model::{Camera, CameraView, ProfileInfo, SnapshotInfo},
};

/// Nombre del preset que la app usa como HOME guardado en la cámara.
const HOME_PRESET_NAME: &str = "HOME";

/// Sesión ONVIF de una cámara. `Send + Sync`: se puede mover al hilo del runtime.
pub struct CameraClient {
    session: OnvifSession,
}

impl CameraClient {
    pub async fn connect(camera: &Camera) -> Result<Self> {
        let mut builder = OnvifSession::builder(camera.device_url.clone());
        // No enviamos UsernameToken vacío: algunos dispositivos rechazan el SOAP fault
        // "Sender not Authorized" cuando se les envía un usuario en blanco.
        if !camera.username.is_empty() {
            builder = builder.with_credentials(camera.username.clone(), camera.password.clone());
        }
        let session = builder.with_auto_clock_sync().build().await?;
        Ok(Self { session })
    }

    pub async fn profiles(&self) -> Result<Vec<ProfileInfo>> {
        let profiles = self.session.get_profiles().await?;
        let mut result = Vec::with_capacity(profiles.len());
        for profile in profiles {
            let video = match profile.video_encoder_token.as_deref() {
                Some(token) => self
                    .session
                    .get_video_encoder_configuration(token)
                    .await
                    .ok(),
                None => None,
            };
            let audio = match profile.audio_encoder_token.as_deref() {
                Some(token) => self
                    .session
                    .get_audio_encoder_configuration(token)
                    .await
                    .ok(),
                None => None,
            };
            result.push(ProfileInfo {
                token: profile.token,
                name: profile.name,
                has_ptz: profile.ptz_config_token.is_some(),
                encoding: video
                    .as_ref()
                    .map(|config| format!("{:?}", config.encoding))
                    .unwrap_or_else(|| "desconocido".to_string()),
                width: video.as_ref().map(|config| config.resolution.width).unwrap_or(0),
                height: video
                    .as_ref()
                    .map(|config| config.resolution.height)
                    .unwrap_or(0),
                fps: video
                    .as_ref()
                    .and_then(|config| config.rate_control.as_ref())
                    .map(|rate| rate.frame_rate_limit)
                    .unwrap_or(0),
                bitrate_kbps: video
                    .as_ref()
                    .and_then(|config| config.rate_control.as_ref())
                    .map(|rate| rate.bitrate_limit)
                    .unwrap_or(0),
                audio: audio.map(|config| {
                    format!(
                        "{:?} · {} kbps · {} kHz",
                        config.encoding, config.bitrate, config.sample_rate
                    )
                }),
            });
        }
        Ok(result)
    }

    pub async fn stream_uri(&self, profile_token: &str) -> Result<String> {
        Ok(self.session.get_stream_uri(profile_token).await?.uri)
    }

    pub async fn snapshot_info(&self, camera: &Camera, profile_token: &str) -> Result<SnapshotInfo> {
        let uri = self.session.get_snapshot_uri(profile_token).await?.uri;
        Ok(SnapshotInfo {
            uri,
            device_url: camera.device_url.clone(),
            username: camera.username.clone(),
            password: camera.password.clone(),
        })
    }

    /// Perfiles + URL RTSP + URL de snapshot en una sola llamada.
    pub async fn view(&self, camera: &Camera, profile_token: Option<&str>) -> Result<CameraView> {
        let profiles = self.profiles().await?;
        let token = profile_token
            .map(str::to_string)
            .or_else(|| profiles.first().map(|p| p.token.clone()))
            .ok_or(CoreError::NoProfiles)?;

        Ok(CameraView {
            stream_url: self.stream_uri(&token).await?,
            snapshot: self.snapshot_info(camera, &token).await?,
            profiles,
        })
    }

    /// Movimiento continuo. La UI debe llamar a `ptz_stop` después.
    pub async fn ptz_move(&self, profile_token: &str, pan: f32, tilt: f32, zoom: f32) -> Result<()> {
        self.session
            .ptz_continuous_move(profile_token, pan, tilt, zoom)
            .await?;
        Ok(())
    }

    /// Movimiento relativo con un desplazamiento fijo.
    ///
    /// Es determinista: no depende de cuánto tarde la red en enviar el `Stop`,
    /// que es lo que provocaba que un clic moviera mucho y otro nada.
    pub async fn ptz_relative(
        &self,
        profile_token: &str,
        pan: f32,
        tilt: f32,
        zoom: f32,
    ) -> Result<()> {
        self.session
            .ptz_relative_move(profile_token, pan, tilt, zoom)
            .await?;
        Ok(())
    }

    pub async fn ptz_stop(&self, profile_token: &str) -> Result<()> {
        self.session.ptz_stop(profile_token).await?;
        Ok(())
    }

    /// Vuelve a la posición home guardada.
    ///
    /// Esta cámara acepta `SetHomePosition` pero no lo aplica (responde `Ok` y
    /// `GotoHomePosition` sigue yendo al home de fábrica). Por eso el home del
    /// visor se guarda como un preset de la propia cámara, que sí persiste y
    /// devuelve a la posición exacta. Si no hay preset, se usa el home ONVIF.
    pub async fn ptz_home(&self, profile_token: &str) -> Result<()> {
        match self.home_preset_token(profile_token).await {
            Ok(Some(preset)) => self.session.ptz_goto_preset(profile_token, &preset).await?,
            _ => self.session.ptz_goto_home_position(profile_token, None).await?,
        }
        Ok(())
    }

    /// Guarda la posición actual como nuevo home del perfil.
    pub async fn ptz_set_home(&self, profile_token: &str) -> Result<()> {
        let preset = self.home_preset_token(profile_token).await.unwrap_or(None);
        self.session
            .ptz_set_preset(profile_token, Some(HOME_PRESET_NAME), preset.as_deref())
            .await?;
        Ok(())
    }

    /// Token del preset que representa el HOME del visor, si ya existe.
    async fn home_preset_token(&self, profile_token: &str) -> Result<Option<String>> {
        let presets = self.session.ptz_get_presets(profile_token).await?;
        Ok(presets
            .into_iter()
            .find(|preset| preset.name.eq_ignore_ascii_case(HOME_PRESET_NAME))
            .map(|preset| preset.token))
    }
}

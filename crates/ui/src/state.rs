use std::{future::Future, sync::{Arc, Mutex}, sync::LazyLock};

use futures::channel::oneshot;
use onvif_viewer_core::{Camera, CameraClient, store};
use onvif_viewer_video::VideoState;
use tokio::sync::Mutex as AsyncMutex;

/// Estado compartido por la UI, el runtime de tokio y el servidor de vídeo local.
pub struct AppState {
    pub runtime: Arc<tokio::runtime::Runtime>,
    pub cameras: Arc<Mutex<Vec<Camera>>>,
    pub session: Arc<AsyncMutex<Option<CameraClient>>>,
    pub video: VideoState,
}

impl AppState {
    /// Ejecuta trabajo ONVIF en el runtime de tokio y espera el resultado desde el executor de Dioxus.
    pub fn call<F, T>(&self, future: F) -> oneshot::Receiver<Result<T, String>>
    where
        F: Future<Output = Result<T, String>> + Send + 'static,
        T: Send + 'static,
    {
        let (tx, rx) = oneshot::channel();
        self.runtime.spawn(async move {
            let _ = tx.send(future.await);
        });
        rx
    }
}

pub static STATE: LazyLock<AppState> = LazyLock::new(|| {
    let runtime = Arc::new(
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .enable_all()
            .build()
            .expect("no se pudo crear el runtime de tokio"),
    );

    let servers_video = VideoState::default();
    runtime.spawn({
        let video = servers_video.clone();
        async move {
            if let Err(err) = onvif_viewer_video::serve(video, "127.0.0.1:8787").await {
                eprintln!("servidor de vídeo local: {err}");
            }
        }
    });

    AppState {
        runtime,
        cameras: Arc::new(Mutex::new(store::load().unwrap_or_default())),
        session: Arc::new(AsyncMutex::new(None)),
        video: servers_video,
    }
});

pub fn init() {
    let _ = &*STATE;
}

use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State, ipc::Channel};
use tokio::sync::mpsc;
use weedout_setup::{Asset, SegmenterId, Status};

pub struct Models {
    pub matte: PathBuf,
    pub lite: PathBuf,
    pub general: PathBuf,
    pub portrait: PathBuf,
    external: bool,
    cancel: Mutex<Option<mpsc::Sender<()>>>,
}

impl Models {
    fn path(&self, model: Asset) -> &std::path::Path {
        match model {
            Asset::Matte => &self.matte,
            Asset::Segmenter(SegmenterId::Lite) => &self.lite,
            Asset::Segmenter(SegmenterId::General) => &self.general,
            Asset::Segmenter(SegmenterId::Portrait) => &self.portrait,
        }
    }

    fn external(&self, model: Asset) -> bool {
        self.external && matches!(model, Asset::Segmenter(SegmenterId::Lite))
    }

    pub fn new(app: &tauri::App) -> tauri::Result<Self> {
        let selected = std::env::var_os("WEEDOUT_WEIGHTS").filter(|p| !p.is_empty());
        let dir = match std::env::var_os("WEEDOUT_MODEL_DIR").filter(|p| !p.is_empty()) {
            Some(dir) => PathBuf::from(dir),
            None => app.path().app_local_data_dir()?.join("models"),
        };
        Ok(Self {
            matte: dir.join("vitmatte.onnx"),
            external: selected.is_some(),
            portrait: dir.join(SegmenterId::Portrait.filename()),
            general: dir.join(SegmenterId::General.filename()),
            lite: selected
                .map(PathBuf::from)
                .unwrap_or_else(|| dir.join(SegmenterId::Lite.filename())),
            cancel: Mutex::default(),
        })
    }
}

#[tauri::command]
pub async fn model_status(
    model: Asset,
    models: State<'_, Models>,
) -> Result<(&'static str, u64, &'static str, bool, &'static str), &'static str> {
    let external = models.external(model);
    let path = models.path(model).to_owned();
    let (model, source) = model.release();
    let size = model.size;
    let digest = model.sha256;
    let status = tauri::async_runtime::spawn_blocking(move || model.status(&path))
        .await
        .map_err(|_| "Could not check the model.")?;
    let label = match status {
        Status::Missing => "Not installed",
        Status::Invalid => "Invalid size or SHA-256",
        Status::Verified => "Verified · SHA-256",
        Status::Unreadable => "Cannot read model. Check permissions.",
    };
    Ok((source, size, label, external, digest))
}

#[tauri::command]
pub async fn download_model(
    model: Asset,
    models: State<'_, Models>,
    progress: Channel<u64>,
) -> Result<(), &'static str> {
    if models.external(model) {
        return Err("Clear WEEDOUT_WEIGHTS and restart before downloading.");
    }
    let (sender, receiver) = mpsc::channel(1);
    {
        let mut cancel = models.cancel.lock().unwrap();
        if cancel.is_some() {
            return Err("Download already running.");
        }
        *cancel = Some(sender);
    }
    let result = weedout_setup::download(model, models.path(model), receiver, |bytes| {
        let _ = progress.send(bytes);
    })
    .await;
    models.cancel.lock().unwrap().take();
    result
}

#[tauri::command]
pub fn cancel_model(models: State<'_, Models>) {
    if let Some(cancel) = models.cancel.lock().unwrap().as_ref() {
        let _ = cancel.try_send(());
    }
}

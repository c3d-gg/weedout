use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State, ipc::Channel};
use tokio::sync::mpsc;
use weedout_setup::{LITE, MATTE, MATTE_SOURCE, SOURCE, Status};

pub struct Models {
    pub matte: PathBuf,
    pub path: PathBuf,
    external: bool,
    cancel: Mutex<Option<mpsc::Sender<()>>>,
}

impl Models {
    pub fn new(app: &tauri::App) -> tauri::Result<Self> {
        let selected = std::env::var_os("WEEDOUT_WEIGHTS").filter(|p| !p.is_empty());
        let dir = match std::env::var_os("WEEDOUT_MODEL_DIR").filter(|p| !p.is_empty()) {
            Some(dir) => PathBuf::from(dir),
            None => app.path().app_local_data_dir()?.join("models"),
        };
        Ok(Self {
            matte: dir.join("vitmatte.onnx"),
            external: selected.is_some(),
            path: selected
                .map(PathBuf::from)
                .unwrap_or_else(|| dir.join("birefnet-general-lite.onnx")),
            cancel: Mutex::default(),
        })
    }
}

#[tauri::command]
pub async fn model_status(
    matte: bool,
    models: State<'_, Models>,
) -> Result<(&'static str, u64, &'static str, bool), &'static str> {
    let (path, model, source) = if matte {
        (models.matte.clone(), MATTE, MATTE_SOURCE)
    } else {
        (models.path.clone(), LITE, SOURCE)
    };
    let size = model.size;
    let status = tauri::async_runtime::spawn_blocking(move || model.status(&path))
        .await
        .map_err(|_| "Could not check the model.")?;
    let label = match status {
        Status::Missing => "Not installed",
        Status::Invalid => "Invalid size or SHA-256",
        Status::Verified => "Verified · SHA-256",
        Status::Unreadable => "Cannot read model. Check permissions.",
    };
    Ok((source, size, label, !matte && models.external))
}

#[tauri::command]
pub async fn download_model(
    matte: bool,
    models: State<'_, Models>,
    progress: Channel<u64>,
) -> Result<(), &'static str> {
    if !matte && models.external {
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
    let result = weedout_setup::download(
        matte,
        if matte { &models.matte } else { &models.path },
        receiver,
        |bytes| {
            let _ = progress.send(bytes);
        },
    )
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

use super::acceleration::Setup;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State, ipc::Channel};
use tokio::sync::mpsc;
use weedout::{Component, Storage};
use weedout_setup::{Asset, SegmenterId, Status};

pub struct Models {
    pub paths: weedout_setup::ModelPaths,
    external: bool,
    cancel: Mutex<Option<mpsc::Sender<()>>>,
}

impl Models {
    fn storage<'a>(&'a self, setup: &'a Setup) -> Storage<'a> {
        Storage::new(
            self.paths.matte.parent().unwrap(),
            &setup.0,
            self.external
                .then_some(self.paths.segmenters.lite.as_path()),
        )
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
            external: selected.is_some(),
            paths: weedout_setup::ModelPaths::new(&dir, selected.map(PathBuf::from)),
            cancel: Mutex::default(),
        })
    }
}

#[tauri::command]
pub async fn component_storage(app: tauri::AppHandle) -> Result<Vec<(Component, Option<u64>)>, ()> {
    tauri::async_runtime::spawn_blocking(move || {
        let models = app.state::<Models>();
        let setup = app.state::<Setup>();
        let storage = models.storage(&setup);
        weedout_setup::catalog()
            .into_iter()
            .map(|entry| Component::Model(entry.id))
            .chain([Component::Nvidia])
            .map(|id| (id, storage.bytes(id).ok()))
            .collect()
    })
    .await
    .map_err(|_| ())
}

#[tauri::command]
pub async fn remove_component<R: tauri::Runtime>(
    component: Component,
    expected: u64,
    app: tauri::AppHandle<R>,
) -> Result<(), &'static str> {
    tauri::async_runtime::spawn_blocking(move || remove_files(&app, component, expected))
        .await
        .map_err(|_| "Could not complete removal. Verify the installation.")?
}

fn remove_files<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    component: Component,
    expected: u64,
) -> Result<(), &'static str> {
    let models = app.state::<Models>();
    let setup = app.state::<Setup>();
    let worker = app.state::<super::Worker>();
    let matting = app.state::<std::sync::Arc<Mutex<weedout_application::Matting>>>();
    const BUSY: &str = "Files in use. Wait for processing and setup to finish, then retry.";
    let _transfer = super::acceleration::reserve_transfer().map_err(|_| BUSY)?;
    let mut processor = worker.try_lock().map_err(|_| BUSY)?;
    let mut matte = matting.try_lock().map_err(|_| BUSY)?;
    models.storage(&setup).remove(component, expected)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::InvalidInput => "Files changed. Check the new size before confirming removal again.",
            std::io::ErrorKind::InvalidData => "Some files may have been removed. Verify and repair the installation before using it.",
            _ => "Could not remove files. Check permissions, close other windows and restart Weedout before retrying.",
        })?;
    // Drop cached weights without replacing the workspace, undo stack or saved cutout.
    if !matches!(component, Component::Model(Asset::Matte)) {
        *processor =
            super::Processor::from_paths(models.paths.segmenters.clone(), Some(setup.0.clone()));
    }
    if !matches!(component, Component::Model(Asset::Segmenter(_))) {
        *matte = weedout_application::Matting::new(models.paths.matte.clone(), setup.0.clone());
    }
    Ok(())
}

#[tauri::command]
pub async fn model_status(
    model: Asset,
    models: State<'_, Models>,
) -> Result<(&'static str, u64, &'static str, bool, &'static str), &'static str> {
    let external = models.external(model);
    let path = models.paths.path(model).to_owned();
    let (model, source) = model.release();
    let size = model.size;
    let digest = model.sha256;
    let status = tauri::async_runtime::spawn_blocking(move || model.status(&path))
        .await
        .map_err(|_| "Could not check the model.")?;
    let code = match status {
        Status::Missing => "missing",
        Status::Invalid => "invalid",
        Status::Verified => "verified",
        Status::Unreadable => "unreadable",
    };
    Ok((source, size, code, external, digest))
}

fn begin_download(
    models: &Models,
) -> Result<(tokio::sync::MutexGuard<'static, ()>, mpsc::Receiver<()>), &'static str> {
    let transfer = super::acceleration::reserve_transfer()?;
    let (sender, receiver) = mpsc::channel(1);
    {
        let mut cancel = models.cancel.lock().unwrap();
        if cancel.is_some() {
            return Err("Download already running.");
        }
        *cancel = Some(sender);
    }
    Ok((transfer, receiver))
}

#[test]
fn component_removal_and_model_download_exclude_each_other() {
    use std::sync::Arc;
    use tauri::async_runtime::block_on;

    let root = tempfile::tempdir().unwrap();
    let app = tauri::test::mock_app();
    let dir = root.path().join("models");
    // Block network access even if cancellation regresses.
    std::fs::write(&dir, b"occupied").unwrap();
    let paths = weedout_setup::ModelPaths::new(&dir, None);
    let cuda = root.path().join("cuda");
    std::fs::create_dir(&cuda).unwrap();
    let file = cuda.join("nvrtc64_120_0.dll");
    std::fs::write(&file, b"old").unwrap();
    app.manage(Arc::new(Mutex::new(super::Processor::from_paths(
        paths.segmenters.clone(),
        Some(cuda.clone()),
    ))));
    app.manage(Arc::new(Mutex::new(weedout_application::Matting::new(
        paths.matte.clone(),
        cuda.clone(),
    ))));
    app.manage(Setup(cuda));
    app.manage(Models {
        paths,
        external: false,
        cancel: Mutex::default(),
    });

    let handle = app.handle().clone();
    let progress = Channel::new(move |_| {
        // Run the competing command outside the download's async runtime context.
        let other = handle.clone();
        let removal =
            std::thread::spawn(move || block_on(remove_component(Component::Nvidia, 3, other)));
        assert_eq!(
            removal.join().unwrap(),
            Err("Files in use. Wait for processing and setup to finish, then retry.")
        );
        cancel_model(handle.state());
        Ok(())
    });
    assert_eq!(
        block_on(download_model(
            Asset::Segmenter(SegmenterId::Lite),
            app.state(),
            progress
        )),
        Err("Download cancelled.")
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"old");
    block_on(remove_component(Component::Nvidia, 3, app.handle().clone())).unwrap();
    assert!(!file.exists());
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
    // Keep the slot through verification and cancellation teardown.
    let (_transfer, receiver) = begin_download(&models)?;
    let _ = progress.send(0);
    let result = weedout_setup::download(model, models.paths.path(model), receiver, |bytes| {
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

#[tauri::command]
pub fn model_catalog() -> Vec<weedout_setup::CatalogEntry> {
    weedout_setup::catalog()
}

fn memory_gib() -> Option<u64> {
    #[cfg(windows)]
    let bytes = {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX::default();
        status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: status is writable and its size field matches this platform.
        if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
            return None;
        }
        status.ullTotalPhys
    };
    #[cfg(target_os = "linux")]
    let bytes = std::fs::read_to_string("/proc/meminfo")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse::<u64>()
        .ok()?
        .checked_mul(1024)?;
    #[cfg(not(any(windows, target_os = "linux")))]
    let bytes = None::<u64>?;
    Some((bytes + (1 << 29)) >> 30)
}

#[tauri::command]
pub async fn model_recommendation(
    cpu: bool,
) -> Result<(SegmenterId, usize, Option<u64>, bool), ()> {
    tauri::async_runtime::spawn_blocking(move || {
        let threads = std::thread::available_parallelism().map_or(0, usize::from);
        let memory = memory_gib();
        let eligible = !cpu && super::acceleration::supported();
        (
            weedout_setup::recommend(cpu, eligible, threads, memory),
            threads,
            memory,
            eligible,
        )
    })
    .await
    .map_err(|_| ())
}

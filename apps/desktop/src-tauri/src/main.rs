#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
#[cfg(target_os = "linux")]
mod input_linux;
mod library;
use tauri::ipc::{Channel, InvokeBody, Request, Response};
mod edges;
mod models;
use weedout::{Workspace, label};
mod acceleration;
use weedout_application::{Mode, ProcessingError, Processor, SegmenterId, Stage};

mod export_command;
#[cfg(windows)]
mod placement;
mod updates;

const INVALID_NAME: &str = "Choose a valid filename.";
type State = Arc<Mutex<Workspace>>;
type Worker = Arc<Mutex<Processor>>;

#[tauri::command]
async fn open_photo(
    window: tauri::Window,
    library: tauri::State<'_, weedout_application::Library>,
    request: Request<'_>,
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("Choose an image file.");
    };
    let photo_id = request
        .headers()
        .get("x-photo-id")
        .and_then(|id| id.to_str().ok()?.parse().ok())
        .ok_or("Reopen the photo.")?;
    let library = library.inner().clone();
    let name = request
        .headers()
        .get("x-library-name")
        .map(|name| {
            serde_json::from_str::<String>(name.to_str().map_err(|_| INVALID_NAME)?)
                .map_err(|_| INVALID_NAME)
        })
        .transpose()?;
    let discard = request.headers().contains_key("x-discard");
    #[cfg(target_os = "linux")]
    let native = request
        .headers()
        .get("x-native-input")
        .map(|id| {
            id.to_str()
                .ok()
                .and_then(|s| s.parse().ok())
                .ok_or(INVALID_NAME)
        })
        .transpose()?;
    let bytes = bytes.clone();
    let workspace = Arc::clone(workspace.inner());
    const FAILED: &str = "Couldn’t open this photo. Try again.";
    let pending = workspace
        .lock()
        .map_err(|_| FAILED)?
        .begin_replace(discard)?;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(target_os = "linux")]
        let bytes = match native {
            Some(token) => input_linux::read(&window, token)?,
            None => bytes,
        };
        let selected = name
            .as_ref()
            .map(|_| library.selected())
            .transpose()
            .map_err(|_| "Check Library settings or open privately.")?;
        let prepared = pending.import(photo_id, &bytes, selected.as_ref().zip(name.as_deref()))?;
        let preview = workspace.lock().map_err(|_| FAILED)?.install(prepared)?;
        library::schedule(workspace, window);
        Ok(Response::new(preview))
    })
    .await
    .map_err(|_| FAILED)?
}

#[derive(serde::Serialize)]
struct ProcessFailure {
    message: &'static str,
    recovery: weedout_setup::Asset,
}

#[tauri::command]
async fn process_photo(
    request: u32,
    confirmed: bool,
    edge: String,
    matting: tauri::State<'_, Arc<Mutex<weedout_application::Matting>>>,
    photo_id: u32,
    cpu: bool,
    model: SegmenterId,
    progress: Channel<(String, bool)>,
    workspace: tauri::State<'_, State>,
    worker: tauri::State<'_, Worker>,
) -> Result<bool, ProcessFailure> {
    let failure = move |message| ProcessFailure {
        message,
        recovery: weedout_setup::Asset::Segmenter(model),
    };
    let workspace = Arc::clone(workspace.inner());
    let worker = Arc::clone(worker.inner());
    let edge = edges::parse_edge(&edge).map_err(failure)?;
    let matting = Arc::clone(matting.inner());
    const FAILED: &str = "Processing failed. Retry the cutout.";
    let mode = if cpu { Mode::Cpu } else { Mode::Auto };
    let Ok(job) = workspace
        .lock()
        .map_err(|_| failure(FAILED))?
        .switch(photo_id, request, mode, confirmed)
    else {
        return Ok(false);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut processor = worker.lock().map_err(|_| failure(FAILED))?;
        if !workspace.lock().map_err(|_| failure(FAILED))?.pending(photo_id, request) {
            return Ok(false);
        }
        let mut matte = matting.lock().map_err(|_| failure(FAILED))?;
        let done = job.with_model(model).run_with_edge(&mut processor, edge, &mut matte, |event| {
            if !workspace
                .lock()
                .is_ok_and(|w| w.active().is_some_and(|s| s.accepts(&event)))
            {
                return;
            }
            let stage = match event.stage {
                Stage::PreparingModel => "Preparing model",
                Stage::Segmenting => "Removing background",
                Stage::Refining(name) => {
                    let device = weedout::stage_device(name, event.device);
                    let _ = progress.send((format!("{name} · {device}"), event.device == weedout_application::Device::TryingCuda));
                    return;
                }
                Stage::Cleanup => {
                    let _ = progress.send(("Cleanup · CPU".into(), false));
                    return;
                }
            };
            let device = label(event.device);
            let pending = event.device == weedout_application::Device::TryingCuda;
            let _ = progress.send((format!("{stage} · {} · {device}", model.label()),pending));
        });
        drop(matte);
        drop(processor);
        match workspace.lock().map_err(|_| failure(FAILED))?.stage(request, done) {
            Ok(()) => Ok(true),
            Err(ProcessingError::Obsolete) => Ok(false),
            Err(ProcessingError::ModelUnavailable) if model == SegmenterId::Portrait => Err(failure(
                "Open Models to install or repair BiRefNet Portrait. Check ONNX Runtime 1.26 or set ORT_DYLIB_PATH, then restart."
            )),
            Err(ProcessingError::ModelUnavailable) if model == SegmenterId::General => Err(failure(
                "Open Models to install BiRefNet General. Check ONNX Runtime 1.26 or set ORT_DYLIB_PATH, then restart."
            )),
            Err(ProcessingError::ModelUnavailable) => Err(failure(concat!(
                "Open Models to install BiRefNet General Lite or set WEEDOUT_WEIGHTS. ",
                "Extract the full package or set ORT_DYLIB_PATH to ONNX Runtime 1.26, then restart. ",
                "Retry if you replaced a missing or damaged file."
            ))),
            Err(ProcessingError::Refinement(message)) if matches!(edge, weedout_application::Edge::Matte) => Err(ProcessFailure {
                message,
                recovery: weedout_setup::Asset::Matte,
            }),
            Err(ProcessingError::Refinement(message)) => Err(failure(message)),
            Err(ProcessingError::Inference) => Err(failure(FAILED)),
        }
    })
    .await
    .map_err(|_| failure(FAILED))?
}

#[tauri::command]
async fn processing_preview(
    photo_id: u32,
    request: u32,
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    const FAILED: &str = "Couldn’t display the preview. Try again.";
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let preview = workspace
            .lock()
            .map_err(|_| FAILED)?
            .processing_preview(photo_id, request);
        match preview {
            Ok(preview) => preview.encode().map(Response::new),
            Err(ProcessingError::Obsolete) => Ok(Response::new(Vec::<u8>::new())),
            Err(_) => Err(FAILED),
        }
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
async fn accept_processing(
    window: tauri::Window,
    photo_id: u32,
    request: u32,
    commit: bool,
    workspace: tauri::State<'_, State>,
) -> Result<bool, &'static str> {
    const FAILED: &str = "Processing failed. Retry the cutout.";
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut state = workspace.lock().map_err(|_| FAILED)?;
        if !commit {
            return Ok(state.resolve_switch(photo_id, request));
        }
        match state.accept_switch(photo_id, request) {
            Ok(_) => {
                drop(state);
                library::schedule(workspace, window);
                Ok(true)
            }
            Err(ProcessingError::Obsolete) => Ok(false),
            Err(_) => Err(FAILED),
        }
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
async fn brush_patch(
    photo_id: u32,
    rect: [u32; 4],
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        workspace
            .lock()
            .map_err(|_| "Editor unavailable.")?
            .brush_patch(photo_id, rect)
            .map(Response::new)
    })
    .await
    .map_err(|_| "Editor unavailable.")?
}

#[tauri::command]
async fn foreground_preview(
    photo_id: u32,
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let preview = workspace
            .lock()
            .map_err(|_| "Editor unavailable.")?
            .result_preview(photo_id)?;
        preview.foreground().map(Response::new)
    })
    .await
    .map_err(|_| "Editor unavailable.")?
}

#[tauri::command]
async fn edit_state(
    photo_id: u32,
    workspace: tauri::State<'_, State>,
) -> Result<weedout::EditState, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let w = workspace.lock().map_err(|_| "Editor unavailable.")?;
        w.edit_state(photo_id)
    })
    .await
    .map_err(|_| "Editor unavailable.")?
}

#[tauri::command]
async fn edit_photo(
    window: tauri::Window,
    photo_id: u32,
    action: String,
    brush: [u16; 2],
    points: Vec<[f32; 2]>,
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    const FAILED: &str = "Couldn’t apply this edit. Try again.";
    tauri::async_runtime::spawn_blocking(move || {
        let result = workspace
            .lock()
            .map_err(|_| FAILED)?
            .edit(photo_id, &action, brush, &points)?;
        library::schedule(workspace, window);
        result.encode().map(Response::new)
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
async fn preload_model(
    model: SegmenterId,
    cpu: bool,
    worker: tauri::State<'_, Worker>,
) -> Result<String, ()> {
    let worker = Arc::clone(worker.inner());
    tauri::async_runtime::spawn_blocking(move || {
        worker
            .lock()
            .map_err(|_| ())?
            .preload_model(model, if cpu { Mode::Cpu } else { Mode::Auto })
            .map(|device| match device {
                weedout_application::Device::Cuda => format!(
                    "{} · CUDA session loaded, inference unverified",
                    model.label()
                ),
                _ => format!("{} · {}", model.label(), label(device)),
            })
            .map_err(|_| ())
    })
    .await
    .map_err(|_| ())?
}

#[tauri::command]
fn open_reference(url: String) -> Result<(), ()> {
    let links: std::collections::HashMap<String, String> =
        serde_json::from_str(include_str!("../../src/references.json")).map_err(|_| ())?;
    if !links.values().any(|link| link == &url) {
        return Err(());
    }
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot").ok_or(())?;
        std::process::Command::new(std::path::PathBuf::from(root).join("explorer.exe"))
            .arg(url)
            .spawn()
            .map_err(|_| ())?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map_err(|_| ())?;
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    Err(())
}

fn main() {
    // Set WebView2's initial surface before the controller can paint white.
    // SAFETY: Windows only, before Tauri starts any worker threads.
    #[cfg(windows)]
    unsafe {
        std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "FF121717");
    }
    tauri::Builder::default()
        .manage(State::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let workspace = window.state::<State>();
                if workspace
                    .try_lock()
                    .map_or(true, |mut w| !w.close_if_empty())
                {
                    api.prevent_close();
                    let _ = window.emit("request-close", ());
                } else {
                    #[cfg(windows)]
                    placement::save(window);
                }
            }
        })
        .setup(|app| {
            #[cfg(target_os = "linux")]
            input_linux::install(
                app.get_webview_window("main")
                    .expect("configured main window"),
            )?;
            let models = models::Models::new(app)?;
            // Includes the first launch after an update. Never run housekeeping
            // against custom storage or fall through to a real profile in tests.
            if [
                "WEEDOUT_MODEL_DIR",
                "WEEDOUT_CUDA_DIR",
                "WEEDOUT_WEIGHTS",
                "WEEDOUT_LIBRARY_DIR",
            ]
            .iter()
            .all(|key| std::env::var_os(key).is_none())
                && let Ok(data) = app.path().app_local_data_dir()
            {
                tauri::async_runtime::spawn_blocking(move || {
                    weedout::Storage::cleanup_abandoned(&data)
                });
            }
            let root = std::env::var_os("WEEDOUT_LIBRARY_DIR")
                .filter(|p| !p.is_empty())
                .map(std::path::PathBuf::from)
                .unwrap_or(app.path().app_local_data_dir()?.join("library-v1"));
            // Keep private editing available even if storage is unavailable.
            let _ = std::fs::create_dir_all(&root);
            app.manage(weedout_application::Library::new(root));
            let dir = std::env::var_os("WEEDOUT_CUDA_DIR")
                .map(std::path::PathBuf::from)
                .unwrap_or(app.path().app_local_data_dir()?.join("cuda12-v1"));
            app.manage(Arc::new(Mutex::new(Processor::from_paths(
                models.paths.segmenters.clone(),
                Some(dir.clone()),
            ))));
            app.manage(Arc::new(Mutex::new(weedout_application::Matting::new(
                models.paths.matte.clone(),
                dir.clone(),
            ))));
            app.manage(acceleration::Setup(dir));
            app.manage(models);
            #[cfg(windows)]
            placement::show(
                app.get_webview_window("main")
                    .expect("configured main window"),
            )?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            updates::check_update,
            updates::download_update,
            open_photo,
            #[cfg(target_os = "linux")]
            input_linux::input_enabled,
            #[cfg(target_os = "linux")]
            input_linux::release_input,
            open_reference,
            library::document_status,
            library::save_to_library,
            library::retry_save,
            library::save_status,
            library::close_document,
            library::library_entries,
            library::library_thumbnail,
            library::remove_project,
            library::organize_project,
            library::library_location,
            library::pick_library_folder,
            library::choose_library,
            library::reopen_project,
            library::result_preview,
            process_photo,
            processing_preview,
            accept_processing,
            brush_patch,
            foreground_preview,
            edit_state,
            edit_photo,
            edges::adjust_photo,
            edges::refine_photo,
            export_command::export_photo,
            models::model_catalog,
            models::model_recommendation,
            models::model_status,
            models::component_storage,
            models::remove_component,
            models::download_model,
            models::cancel_model,
            preload_model,
            acceleration::nvidia_status,
            acceleration::cancel_nvidia,
            acceleration::install_nvidia
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Weedout");
}

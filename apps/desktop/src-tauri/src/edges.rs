use super::{Arc, Channel, Mode, Mutex, Response, State};
use weedout_application::{Edge, Matting};

const FAILED: &str = "Could not adjust edges. Retry the edit.";

#[tauri::command]
pub async fn adjust_photo(
    window: tauri::Window,
    photo_id: u32,
    values: [i32; 3],
    commit: bool,
    cancel: bool,
    workspace: tauri::State<'_, State>,
) -> Result<Response, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let preview = {
            let mut state = workspace.lock().map_err(|_| FAILED)?;
            if cancel {
                state.cancel_adjustment(photo_id)?
            } else if commit {
                state.adjust(photo_id, values, true)?
            } else {
                state.slider_preview(photo_id, values)?
            }
        };
        if commit && !cancel {
            super::library::schedule(workspace, window);
        }
        preview.encode().map(Response::new)
    })
    .await
    .map_err(|_| FAILED)?
}

pub fn parse_edge(edge: &str) -> Result<Edge, &'static str> {
    match edge {
        "standard" => Ok(Edge::Standard),
        "clean" => Ok(Edge::Clean),
        "alpha" => Ok(Edge::AlphaMatting),
        "matte" => Ok(Edge::Matte),
        _ => Err(FAILED),
    }
}

#[tauri::command]
pub async fn refine_photo(
    window: tauri::Window,
    photo_id: u32,
    edge: String,
    cpu: bool,
    progress: Channel<(String, bool)>,
    workspace: tauri::State<'_, State>,
    matting: tauri::State<'_, Arc<Mutex<Matting>>>,
) -> Result<Response, &'static str> {
    let workspace = Arc::clone(workspace.inner());
    let matting = Arc::clone(matting.inner());
    let edge = parse_edge(&edge)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut worker = matting.lock().map_err(|_| FAILED)?;
        let job = workspace
            .lock()
            .map_err(|_| FAILED)?
            .refine(photo_id, edge)?;
        let accepts = job.progress_filter();
        let done = job.run(
            &mut worker,
            if cpu { Mode::Cpu } else { Mode::Auto },
            |(stage, device)| {
                if !workspace
                    .lock()
                    .is_ok_and(|w| w.active().is_some_and(&accepts))
                {
                    return;
                }
                let pending = device == weedout_application::Device::TryingCuda;
                let label = weedout::stage_device(stage, device);
                let _ = progress.send((format!("{stage} · {label}"), pending));
            },
        );

        let result = workspace
            .lock()
            .map_err(|_| FAILED)?
            .finish_refinement(done)?;
        drop(worker);
        super::library::schedule(workspace, window);
        result.encode().map(Response::new)
    })
    .await
    .map_err(|_| FAILED)?
}

use super::State;
use std::sync::Arc;

#[tauri::command]
pub async fn export_photo(
    window: tauri::Window,
    workspace: tauri::State<'_, State>,
    photo_id: u32,
    copy: bool,
    background: Option<[u8; 3]>,
) -> Result<&'static str, &'static str> {
    #[cfg(not(any(windows, target_os = "linux")))]
    return Err("Native export is currently available on Windows and Linux.");

    #[cfg(any(windows, target_os = "linux"))]
    {
        const FAILED: &str = "Export failed. Try again.";
        let workspace = Arc::clone(workspace.inner());
        tauri::async_runtime::spawn_blocking(move || {
            let mut job = workspace
                .lock()
                .map_err(|_| FAILED)?
                .start_export(photo_id)?;
            if let Some(color) = background {
                job = job.on_background(color);
            }
            if copy {
                #[cfg(windows)]
                weedout::copy_image(job)?;
                #[cfg(target_os = "linux")]
                weedout::copy_image(job, &window)?;
                return Ok("Copied image.");
            }
            let Some(done) = weedout::save_png(job, Some(&window))? else {
                return Ok("Save cancelled.");
            };
            workspace.lock().map_err(|_| FAILED)?.finish_export(done)?;
            Ok("PNG saved.")
        })
        .await
        .map_err(|_| FAILED)?
    }
}

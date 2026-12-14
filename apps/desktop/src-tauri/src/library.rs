use super::State;
use tauri::ipc::Response;
use weedout_application::{Entry, Library};

const FAILED: &str = "Couldn’t access the document. Try again.";

#[tauri::command]
pub async fn document_status(
    workspace: tauri::State<'_, State>,
) -> Result<(&'static str, &'static str), &'static str> {
    Ok(workspace.lock().map_err(|_| FAILED)?.status())
}

#[tauri::command]
pub async fn save_status(
    workspace: tauri::State<'_, State>,
) -> Result<(&'static str, &'static str), &'static str> {
    let workspace = workspace.lock().map_err(|_| FAILED)?;
    let session = workspace.active().ok_or(FAILED)?;
    Ok(if let Some(reason) = session.save_error() {
        ("failed", reason)
    } else if session.needs_save() {
        ("saving", "Saving to Library…")
    } else {
        ("safe", "Saved to Library")
    })
}

#[tauri::command]
pub async fn save_to_library(
    workspace: tauri::State<'_, State>,
    library: tauri::State<'_, Library>,
    window: tauri::Window,
    photo_id: u32,
    name: String,
) -> Result<(), &'static str> {
    let library = library.inner().clone();
    let state = workspace.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let selected = library
            .selected()
            .map_err(|_| "Check Library settings and try saving again.")?;
        state
            .lock()
            .map_err(|_| FAILED)?
            .save_to_library(photo_id, &selected, &name)?;
        schedule(state, window);
        Ok(())
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn retry_save(
    workspace: tauri::State<'_, State>,
    window: tauri::Window,
) -> Result<(), &'static str> {
    workspace.lock().map_err(|_| FAILED)?.retry();
    schedule(workspace.inner().clone(), window);
    Ok(())
}

// Always read the next committed revision under the lock, then release it for disk I/O.
pub fn schedule(state: State, window: tauri::Window) {
    use tauri::Emitter;
    tauri::async_runtime::spawn_blocking(move || {
        loop {
            let Some(next) = state.lock().ok().and_then(|mut w| w.next_save()) else {
                break;
            };
            let _ = window.emit("save-changed", ());
            let done = next.write();
            let Ok(mut workspace) = state.lock() else {
                break;
            };
            workspace.saved(done);
            drop(workspace);
            let _ = window.emit("save-changed", ());
        }
    });
}

#[tauri::command]
pub async fn close_document(
    window: tauri::Window,
    workspace: tauri::State<'_, State>,
    discard: bool,
) -> Result<(), &'static str> {
    let mut workspace = workspace.lock().map_err(|_| FAILED)?;
    workspace.can_leave(discard)?;
    // Prevent a processing completion from committing between approval and teardown.
    #[cfg(windows)]
    super::placement::save(&window);
    window.destroy().map_err(|_| FAILED)?;
    workspace.mark_closed();
    Ok(())
}

#[tauri::command]
pub async fn library_entries(
    library: tauri::State<'_, Library>,
) -> Result<Vec<Entry>, &'static str> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        library
            .selected()
            .and_then(|lib| lib.entries())
            .map_err(|_| "Can’t read Library. Check storage and permissions.")
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn remove_project(
    workspace: tauri::State<'_, State>,
    library: tauri::State<'_, Library>,
    id: String,
) -> Result<bool, &'static str> {
    let library = library.inner().clone();
    let state = workspace.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let selected = library.selected().map_err(|_| FAILED)?;
        state
            .lock()
            .map_err(|_| FAILED)?
            .remove_project(&selected, &id)
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn library_thumbnail(
    library: tauri::State<'_, Library>,
    id: String,
) -> Result<Response, &'static str> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        library
            .selected()
            .and_then(|lib| lib.thumbnail(&id))
            .map(Response::new)
            .map_err(|_| "Preview unavailable.")
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn organize_project(
    library: tauri::State<'_, Library>,
    id: String,
    favorite: bool,
    tags: Vec<String>,
) -> Result<(), &'static str> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        library
            .selected()
            .and_then(|lib| lib.organize(&id, favorite, tags))
            .map_err(|_| "Couldn’t save these changes. Check Library storage and try again.")
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn reopen_project(
    workspace: tauri::State<'_, State>,
    library: tauri::State<'_, Library>,
    photo_id: u32,
    id: String,
    discard: bool,
) -> Result<Response, &'static str> {
    let library = library.inner().clone();
    let state = workspace.inner().clone();
    let pending = state.lock().map_err(|_| FAILED)?.begin_replace(discard)?;
    tauri::async_runtime::spawn_blocking(move || {
        let prepared = pending.reopen(photo_id, &library.selected().map_err(|_| FAILED)?, &id)?;
        state
            .lock()
            .map_err(|_| FAILED)?
            .install(prepared)
            .map(Response::new)
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn result_preview(
    workspace: tauri::State<'_, State>,
    photo_id: u32,
) -> Result<Response, &'static str> {
    let state = workspace.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let preview = state.lock().map_err(|_| FAILED)?.result_preview(photo_id)?;
        preview.encode().map(Response::new)
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn library_location(library: tauri::State<'_, Library>) -> Result<String, &'static str> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        library
            .selected()
            .map(|lib| lib.directory().display().to_string())
            .map_err(|_| "Couldn’t read the Library location. Check access to Weedout settings.")
    })
    .await
    .map_err(|_| FAILED)?
}

#[tauri::command]
pub async fn pick_library_folder(window: tauri::Window) -> Result<Option<String>, &'static str> {
    #[cfg(not(windows))]
    {
        let _ = window;
        return Err("Type the full path to the parent folder.");
    }

    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{
            COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize,
        };

        const ERROR: &str = "Couldn’t open the folder picker.";
        tauri::async_runtime::spawn_blocking(move || {
            let owner = window.hwnd().map_err(|_| ERROR)?;
            // Create and release all shell objects on this worker before leaving its apartment.
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
                .ok()
                .map_err(|_| ERROR)?;
            let result = pick_folder(owner);
            unsafe { CoUninitialize() };
            result.map_err(|_| ERROR)
        })
        .await
        .map_err(|_| ERROR)?
    }
}

#[cfg(windows)]
fn pick_folder(owner: windows::Win32::Foundation::HWND) -> windows::core::Result<Option<String>> {
    use windows::Win32::{
        Foundation::ERROR_CANCELLED,
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree},
        UI::Shell::{
            FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PICKFOLDERS,
            FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
        },
    };
    // The dialog borrows the owner for Show. GetDisplayName allocates a separate COM string.
    unsafe {
        let dialog: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(
            dialog.GetOptions()?
                | FOS_PICKFOLDERS
                | FOS_FORCEFILESYSTEM
                | FOS_NOCHANGEDIR
                | FOS_DONTADDTORECENT,
        )?;
        dialog.SetTitle(windows::core::w!("Choose Library parent folder"))?;
        if let Err(error) = dialog.Show(Some(owner)) {
            if error.code() == ERROR_CANCELLED.to_hresult() {
                return Ok(None);
            }
            return Err(error);
        }
        let path = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let selected = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(Some(selected?))
    }
}

#[tauri::command]
pub async fn choose_library(
    library: tauri::State<'_, Library>,
    parent: Option<std::path::PathBuf>,
) -> Result<(), &'static str> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        library.choose(parent.as_deref())
            .map_err(|_| "Library unchanged. Choose an existing writable folder. Weedout won’t reuse an unrecognized subfolder.")
    })
    .await
    .map_err(|_| FAILED)?
}

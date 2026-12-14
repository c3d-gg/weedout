use std::path::PathBuf;
use weedout_acceleration as cuda;

pub struct Setup(pub PathBuf);
static DOWNLOAD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub(super) fn reserve_transfer() -> Result<tokio::sync::MutexGuard<'static, ()>, &'static str> {
    DOWNLOAD
        .try_lock()
        .map_err(|_| "Setup or removal is already running.")
}

pub(super) fn supported() -> bool {
    #[cfg(all(windows, target_arch = "x86_64"))]
    if let Some(root) = std::env::var_os("SystemRoot") {
        use std::os::windows::process::CommandExt;
        return std::process::Command::new(PathBuf::from(root).join("System32/nvidia-smi.exe"))
            .args([
                "--query-gpu=compute_cap,driver_version",
                "--format=csv,noheader",
            ])
            .creation_flags(0x08000000)
            .output()
            .is_ok_and(|out| {
                out.status.success() && cuda::supported(&String::from_utf8_lossy(&out.stdout))
            });
    }
    false
}

#[tauri::command]
pub async fn nvidia_status(setup: tauri::State<'_, Setup>) -> Result<cuda::NvidiaStatus, ()> {
    let dir = setup.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if !dir.is_absolute() || !supported() {
            return cuda::NvidiaStatus::Unavailable;
        }
        cuda::inspect(&dir).status()
    })
    .await
    .map_err(|_| ())
}

use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::ipc::Channel;
use weedout_acceleration as cuda;

pub struct Setup(pub PathBuf);
static DOWNLOAD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub(super) fn reserve_transfer() -> Result<tokio::sync::MutexGuard<'static, ()>, &'static str> {
    DOWNLOAD
        .try_lock()
        .map_err(|_| "Setup or removal is already running.")
}
static CANCELLED: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn cancel_nvidia() {
    CANCELLED.store(true, Ordering::Relaxed);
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
pub async fn nvidia_status(setup: tauri::State<'_, Setup>) -> Result<(&'static str, u64), ()> {
    let dir = setup.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if !dir.is_absolute() || !supported() {
            return ("Unavailable", 0);
        }
        (cuda::inspect(&dir).action(), cuda::size())
    })
    .await
    .map_err(|_| ())
}

#[tauri::command]
pub async fn install_nvidia(
    accepted_terms: bool,
    setup: tauri::State<'_, Setup>,
    progress: Channel<u64>,
) -> Result<(), &'static str> {
    if !accepted_terms {
        return Err("Review and accept the CUDA and cuDNN agreements before setup.");
    }
    let guard = reserve_transfer()?;
    CANCELLED.store(false, Ordering::Relaxed);
    let dir = setup.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        if !dir.is_absolute() || !supported() {
            return Err("Check your NVIDIA driver and restart Weedout.");
        }
        let mut last = 0;
        let total = cuda::size();
        let client = reqwest::blocking::Client::builder()
            .https_only(true)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(1800))
            .build()
            .map_err(|_| "Cannot start HTTPS. Check your network settings and retry.")?;
        let open = |url: &str| {
            client
                .get(url)
                .send()
                .and_then(reqwest::blocking::Response::error_for_status)
                .map_err(std::io::Error::other)
        };
        cuda::install(&dir, accepted_terms, open, |bytes| {
            if bytes >= last + 1_000_000 || (bytes == total && last != total) {
                let _ = progress.send(bytes);
                last = bytes;
            }
            !CANCELLED.load(Ordering::Relaxed)
        })
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::Interrupted => "NVIDIA setup cancelled.",
            std::io::ErrorKind::InvalidData => "NVIDIA verification failed. Retry the download.",
            std::io::ErrorKind::PermissionDenied => {
                "Close other Weedout windows and check folder permissions before retrying."
            }
            _ => "NVIDIA setup failed. Check your connection and disk space, then retry.",
        })
    })
    .await
    .map_err(|_| "NVIDIA setup stopped. Retry setup.")?
}

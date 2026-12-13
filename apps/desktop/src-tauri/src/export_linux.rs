use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
use weedout_application::{Export, ExportCompletion};

pub fn copy_image(_: Export) -> Result<(), &'static str> {
    Err("Clipboard export is unavailable on Linux. Choose Save PNG.")
}

pub fn save_png(
    job: Export,
    _: Option<&tauri::Window>,
) -> Result<Option<ExportCompletion>, &'static str> {
    let output = std::process::Command::new("/usr/bin/zenity")
        .args([
            "--file-selection",
            "--save",
            "--title=Save Weedout PNG",
            "--filename=cutout.png",
            "--file-filter=PNG | *.png",
        ])
        .output()
        .map_err(|_| "Install Zenity to choose a PNG destination.")?;
    if output.status.code() == Some(1) && output.stdout.is_empty() {
        return Ok(None);
    }
    if !output.status.success() {
        return Err("Couldn’t open Save. Check Zenity and your desktop session.");
    }
    let mut bytes = output.stdout;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    let path = PathBuf::from(OsString::from_vec(bytes));
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        return Err("Choose a filename ending in .png.");
    }
    if path.try_exists().map_err(|_| "Choose another location.")? {
        return Err("File already exists. Choose a new PNG filename.");
    }
    Ok(Some(job.write(&path)))
}

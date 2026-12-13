use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};
use weedout_application::{Export, ExportCompletion};
use windows_sys::{
    Win32::UI::{Controls::Dialogs::*, WindowsAndMessaging::*},
    core::w,
};

pub fn copy_image(job: Export) -> Result<(), &'static str> {
    let pixels = job.pixels();
    arboard::Clipboard::new()
        .and_then(|mut clipboard| {
            clipboard.set_image(arboard::ImageData {
                width: pixels.width() as usize,
                height: pixels.height() as usize,
                bytes: pixels.as_raw().as_slice().into(),
            })
        })
        .map_err(|_| "Couldn’t copy. Retry when the clipboard is available or save a PNG.")
}

pub fn save_png(
    job: Export,
    window: Option<&tauri::Window>,
) -> Result<Option<ExportCompletion>, &'static str> {
    const FAILED: &str = "Couldn’t open Save. Try again.";
    let owner = match window {
        Some(window) => window.hwnd().map_err(|_| FAILED)?.0,
        None => std::ptr::null_mut(),
    };
    let mut name = vec![0u16; 32768];
    for (slot, unit) in name.iter_mut().zip("cutout.png".encode_utf16()) {
        *slot = unit;
    }
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFile: name.as_mut_ptr(),
        nMaxFile: name.len() as u32,
        lpstrTitle: w!("Save Weedout PNG"),
        lpstrFilter: w!("PNG image\0*.png\0"),
        lpstrDefExt: w!("png"),
        Flags: OFN_EXPLORER
            | OFN_DONTADDTORECENT
            | OFN_NOCHANGEDIR
            | OFN_NOTESTFILECREATE
            | OFN_PATHMUSTEXIST
            | OFN_HIDEREADONLY
            | OFN_NODEREFERENCELINKS,
        ..Default::default()
    };
    // The native dialog borrows the buffer and window only for this synchronous call.
    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        return if unsafe { CommDlgExtendedError() } == 0 {
            Ok(None)
        } else {
            Err(FAILED)
        };
    }
    let end = name.iter().position(|&v| v == 0).ok_or(FAILED)?;
    let path = PathBuf::from(OsString::from_wide(&name[..end]));
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
    {
        return Err("Choose a filename ending in .png.");
    }
    if !path
        .try_exists()
        .map_err(|_| "Can’t check this file. Choose another location.")?
    {
        return Ok(Some(job.write(&path)));
    }
    let message: Vec<_> = format!("Replace the existing file?\n{}\0", path.display())
        .encode_utf16()
        .collect();
    // Consent applies only to this selection. Default to No.
    let answer = unsafe {
        MessageBoxW(
            owner,
            message.as_ptr(),
            w!("Replace PNG?"),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        )
    };
    Ok((answer == IDYES).then(|| job.replace(&path)))
}

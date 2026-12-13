#![cfg(windows)]

use image::{GrayImage, Luma, RgbImage};
use std::{
    path::Path,
    thread,
    time::{Duration, Instant},
};
use weedout_application::{CloseDecision, Session};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

fn dialog(title: &str) -> HWND {
    let title: Vec<_> = title.encode_utf16().chain([0]).collect();
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
        unsafe {
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == std::process::id() && IsWindowVisible(hwnd) != 0 {
                return hwnd;
            }
        }
    }
    panic!("Native export dialog did not open");
}

unsafe extern "system" fn filename(child: HWND, output: isize) -> i32 {
    let mut text = [0u16; 64];
    unsafe {
        let len = GetWindowTextW(child, text.as_mut_ptr(), 64);
        let mut class = [0u16; 64];
        let n = GetClassNameW(child, class.as_mut_ptr(), 64);
        if String::from_utf16_lossy(&class[..n as usize]) == "Edit"
            && String::from_utf16_lossy(&text[..len as usize]) == "cutout.png"
        {
            *(output as *mut HWND) = child;
            return 0;
        }
    }
    1
}

fn choose(path: Option<&Path>, consent: Option<i32>) {
    let hwnd = dialog("Save Weedout PNG");
    unsafe {
        if let Some(path) = path {
            let text: Vec<_> = path.to_str().unwrap().encode_utf16().chain([0]).collect();
            let mut edit: HWND = std::ptr::null_mut();
            EnumChildWindows(hwnd, Some(filename), &mut edit as *mut HWND as isize);
            assert!(!edit.is_null());
            SetWindowTextW(edit, text.as_ptr());
            let mut actual = [0u16; 1024];
            GetWindowTextW(edit, actual.as_mut_ptr(), actual.len() as i32);
            assert_eq!(&actual[..text.len()], text.as_slice());
            PostMessageW(hwnd, WM_COMMAND, IDOK as usize, 0);
        } else {
            PostMessageW(hwnd, WM_COMMAND, IDCANCEL as usize, 0);
        }
        if let Some(answer) = consent {
            PostMessageW(dialog("Replace PNG?"), WM_COMMAND, answer as usize, 0);
        }
    }
}

#[test]
#[ignore = "opens native Save dialogs on an interactive Windows desktop"]
fn native_save_cancel_decline_and_replace() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing.png");
    std::fs::write(&path, b"original").unwrap();
    let mut s = Session::open(RgbImage::new(2048, 1)).unwrap();
    s.apply_mask(GrayImage::from_pixel(2048, 1, Luma([128])));
    for (target, answer) in [
        (None, None),
        (Some(path.as_path()), Some(IDNO)),
        (Some(path.as_path()), Some(IDYES)),
    ] {
        let job = s.start_export().unwrap();
        let worker = thread::spawn(move || weedout::save_png(job, None));
        dialog("Save Weedout PNG");
        assert_eq!(s.close_decision(), CloseDecision::WaitForExport);
        choose(target, answer);
        let result = worker.join().unwrap().unwrap();
        if answer == Some(IDYES) {
            s.complete_export(result.unwrap()).unwrap();
            let png = image::open(&path).unwrap().into_rgba8();
            assert_eq!(png.dimensions(), (2048, 1));
            assert_eq!(png[(2047, 0)][3], 128);
        } else {
            assert!(result.is_none());
            assert_eq!(std::fs::read(&path).unwrap(), b"original");
            assert_eq!(s.close_decision(), CloseDecision::ConfirmDiscard);
        }
    }
}

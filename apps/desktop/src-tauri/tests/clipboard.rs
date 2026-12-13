#![cfg(windows)]

use image::{GrayImage, Luma, Rgb, RgbImage};
use std::ptr::null;
use weedout_application::{CloseDecision, Session};
use windows_sys::{Win32::System::StationsAndDesktops::*, core::w};

#[test]
#[ignore = "requires permission to create a private Windows window station"]
fn copy_round_trips_rgba_on_a_private_window_station() {
    // This integration test has its own process. Never open the interactive clipboard.
    let name: Vec<_> = format!("WeedoutTest{}\0", std::process::id())
        .encode_utf16()
        .collect();
    unsafe {
        let interactive = GetProcessWindowStation();
        let station = CreateWindowStationW(name.as_ptr(), 1, 0x000f037f, null());
        assert!(
            !station.is_null() && station != interactive,
            "{}",
            std::io::Error::last_os_error()
        );
        assert_ne!(SetProcessWindowStation(station), 0);
        assert_eq!(GetProcessWindowStation(), station);
        let desktop = CreateDesktopW(w!("Test"), null(), null(), 0, 0x000f01ff, null());
        assert!(!desktop.is_null());
        assert_ne!(SetThreadDesktop(desktop), 0);
    }
    let mut s = Session::open(RgbImage::from_pixel(3072, 2, Rgb([20, 40, 60]))).unwrap();
    assert!(s.apply_mask(GrayImage::from_pixel(3072, 2, Luma([128]))));
    weedout::copy_image(s.start_export().unwrap()).unwrap();
    let mut clipboard = arboard::Clipboard::new().unwrap();
    let image = clipboard.get_image().unwrap();
    assert_eq!((image.width, image.height), (3072, 2));
    assert_eq!(&image.bytes[image.bytes.len() - 4..], &[20, 40, 60, 128]);
    weedout::copy_image(s.start_export().unwrap().on_background([0, 0, 0])).unwrap();
    assert_eq!(
        &clipboard.get_image().unwrap().bytes[..4],
        &[10, 20, 30, 255]
    );
    assert_eq!(s.close_decision(), CloseDecision::ConfirmDiscard);
}

use serde::{Deserialize, Serialize};
use std::{env, fs, path::PathBuf};
use tauri::{Manager, PhysicalPosition, Window};
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowPlacement, GetWindowRect, SW_HIDE, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SWP_NOACTIVATE,
    SWP_NOZORDER, SetWindowPlacement, SetWindowPos, WINDOWPLACEMENT, WPF_RESTORETOMAXIMIZED,
};

// Workspace coordinates rebased to the monitor origin and stored in logical pixels.
#[derive(Serialize, Deserialize)]
struct Placement {
    monitor: Option<String>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    maximized: bool,
}

impl Placement {
    fn normal_rect(
        &self,
        origin: PhysicalPosition<i32>,
        scale: f64,
        width: i32,
        height: i32,
    ) -> RECT {
        let left = origin.x.saturating_add((self.x * scale).round() as i32);
        let top = origin.y.saturating_add((self.y * scale).round() as i32);
        RECT {
            left,
            top,
            right: left.saturating_add(width),
            bottom: top.saturating_add(height),
        }
    }
}

fn path(window: &impl Manager<tauri::Wry>) -> Option<PathBuf> {
    let dir = match env::var_os("WEEDOUT_WINDOW_DIR").filter(|s| !s.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        // Isolated Library runs must never read or write the user's window settings.
        None if env::var_os("WEEDOUT_LIBRARY_DIR").is_some() => return None,
        None => window.path().app_local_data_dir().ok()?,
    };
    Some(dir.join("window-v1.json"))
}

pub fn save(window: &Window) -> Option<()> {
    let path = path(window)?;
    let monitor = window.current_monitor().ok()??;
    let hwnd = window.hwnd().ok()?;
    let mut state = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // SAFETY: the close request still owns a live HWND and the output has the required size.
    if unsafe { GetWindowPlacement(hwnd.0, &mut state) } == 0 {
        return None;
    }
    // rcNormalPosition is in workspace coordinates even when minimized or maximized.
    let rect = state.rcNormalPosition;
    let origin = monitor.position();
    let scale = monitor.scale_factor();
    let placement = Placement {
        monitor: monitor.name().cloned(),
        x: f64::from(rect.left - origin.x) / scale,
        y: f64::from(rect.top - origin.y) / scale,
        width: f64::from(rect.right - rect.left) / scale,
        height: f64::from(rect.bottom - rect.top) / scale,
        maximized: state.showCmd == SW_SHOWMAXIMIZED as u32
            || (state.showCmd == SW_SHOWMINIMIZED as u32
                && state.flags & WPF_RESTORETOMAXIMIZED != 0),
    };
    fs::create_dir_all(path.parent()?).ok()?;
    fs::write(path, serde_json::to_vec(&placement).ok()?).ok()
}

pub fn show(window: tauri::WebviewWindow) -> tauri::Result<()> {
    let saved = path(&window)
        .and_then(|path| fs::read(path).ok())
        .and_then(|data| serde_json::from_slice::<Placement>(&data).ok())
        .filter(|p| p.width > 0.0 && p.height > 0.0);
    let target = saved.as_ref().and_then(|p| {
        window
            .available_monitors()
            .ok()?
            .into_iter()
            .find(|m| m.name() == p.monitor.as_ref())
    });
    if let Some(monitor) = target.or_else(|| window.primary_monitor().ok().flatten()) {
        let area = monitor.work_area();
        let scale = monitor.scale_factor();
        let size = |value: f64, min: f64, space: u32| {
            ((value.max(min) * scale).round() as u32).min(space) as i32
        };
        let width = size(
            saved.as_ref().map_or(1280.0, |p| p.width),
            480.0,
            area.size.width,
        );
        let height = size(
            saved.as_ref().map_or(840.0, |p| p.height),
            360.0,
            area.size.height,
        );
        let free_x = area.size.width as i32 - width;
        let free_y = area.size.height as i32 - height;
        let left = area.position.x;
        let top = area.position.y;
        let mut x = left + free_x / 2;
        let mut y = top + free_y / 2;
        // Move the hidden window onto the target DPI before setting the outer frame.
        let _ = window.set_position(PhysicalPosition::new(x, y));
        if let Ok(hwnd) = window.hwnd() {
            // SAFETY: setup owns a live, hidden HWND and both structures are sized for Win32.
            unsafe {
                if let Some(p) = &saved {
                    // Only Windows translates workspace coordinates to screen coordinates.
                    // A taskbar on another display need not have the same inset.
                    let state = WINDOWPLACEMENT {
                        length: size_of::<WINDOWPLACEMENT>() as u32,
                        showCmd: SW_HIDE as u32,
                        rcNormalPosition: p.normal_rect(*monitor.position(), scale, width, height),
                        ..Default::default()
                    };
                    let mut screen = RECT::default();
                    if SetWindowPlacement(hwnd.0, &state) != 0
                        && GetWindowRect(hwnd.0, &mut screen) != 0
                    {
                        x = screen.left.clamp(left, left + free_x);
                        y = screen.top.clamp(top, top + free_y);
                    }
                }
                SetWindowPos(
                    hwnd.0,
                    std::ptr::null_mut(),
                    x,
                    y,
                    width,
                    height,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
        }
    }
    if saved.is_some_and(|p| p.maximized) {
        let _ = window.maximize();
    }
    window.show()
}

#[test]
fn secondary_workspace_preserves_signed_offsets_before_windows_applies_taskbar_insets() {
    // A left/top inset can put workspace coordinates before the monitor origin.
    // Preserve them even when restoring on a display now scaled to 150%.
    let saved: Placement = serde_json::from_str(
        r#"{"monitor":"secondary","x":-16,"y":-8,"width":650,"height":401,"maximized":true}"#,
    )
    .unwrap();
    let rect = saved.normal_rect(PhysicalPosition::new(-1920, -1080), 1.5, 975, 602);
    assert_eq!(
        (rect.left, rect.top, rect.right, rect.bottom),
        (-1944, -1092, -969, -490)
    );
}

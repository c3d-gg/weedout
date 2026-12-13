use gtk::{gdk, glib, prelude::*};
use std::{
    io::Read,
    os::unix::fs::OpenOptionsExt,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};

const LIMIT: usize = 64 * 1024 * 1024;
const LARGE: &str = "Choose a photo up to 64 MiB.";
const DROP: &str = "Drop a JPEG, PNG or WebP file.";
const PASTE: &str = "No photo found. Copy an image, then press Ctrl+V.";
const RETRY: &str = "Try dropping or pasting the photo again.";

const EXPIRED: &str = "Paste expired. Press Ctrl+V again.";

enum Source {
    Drop(PathBuf),
    Paste,
}

#[derive(Default)]
struct Input {
    drop_enabled: bool,
    paste_enabled: bool,
    hovering: bool,
    expired_paste: bool,
    token: u32,
    pending: Option<(Source, Instant)>,
}

impl Input {
    fn can_drop(&self) -> bool {
        self.drop_enabled && self.pending.is_none()
    }

    fn can_paste(&self) -> bool {
        self.paste_enabled && self.pending.is_none()
    }

    fn take(&mut self, token: u32) -> Result<Source, &'static str> {
        if self.token != token {
            return Err(RETRY);
        }
        if self.expired_paste {
            return Err(EXPIRED);
        }
        let (source, deadline) = self.pending.take().ok_or(RETRY)?;
        if Instant::now() >= deadline {
            return Err(match source {
                Source::Paste => EXPIRED,
                Source::Drop(_) => RETRY,
            });
        }
        Ok(source)
    }
}

// Keep the path or paste permission native until Home confirms replacement.
fn offer(window: &tauri::WebviewWindow, source: Result<Source, &'static str>) -> bool {
    let state = window.state::<Mutex<Input>>();
    let Ok(mut input) = state.lock() else {
        return false;
    };
    let paste = matches!(source, Ok(Source::Paste));
    let allowed = if paste {
        input.can_paste()
    } else {
        input.can_drop()
    };
    if !allowed {
        return false;
    }
    input.token = input.token.wrapping_add(1).max(1);
    input.expired_paste = false;
    let token = input.token;
    let (name, error) = match &source {
        Ok(Source::Drop(path)) => (
            path.file_name().and_then(|n| n.to_str()).unwrap_or("Photo"),
            None,
        ),
        Ok(Source::Paste) => ("Pasted photo", None),
        Err(message) => ("Photo", Some(*message)),
    };
    let payload =
        serde_json::json!({ "token": token, "name": name, "error": error, "paste": paste });
    if let Ok(source) = source {
        let lifetime = Duration::from_secs(if paste { 10 } else { 60 });
        input.pending = Some((source, Instant::now() + lifetime));
        let window = window.clone();
        glib::timeout_add_local_once(lifetime, move || {
            if let Ok(mut input) = window.state::<Mutex<Input>>().lock()
                && input.token == token
            {
                input.expired_paste = matches!(input.pending.take(), Some((Source::Paste, _)));
            }
        });
    }
    if window.emit("native-input", payload).is_err() {
        input.pending = None;
        return false;
    }
    true
}

#[tauri::command]
pub fn release_input(window: tauri::Window, token: u32) {
    if let Ok(mut input) = window.state::<Mutex<Input>>().lock() {
        let _ = input.take(token);
    }
}

fn dropped(data: &gtk::SelectionData) -> Result<PathBuf, &'static str> {
    let uris = data.uris();
    let [uri] = uris.as_slice() else {
        return Err(if uris.is_empty() {
            DROP
        } else {
            "Choose one photo at a time."
        });
    };
    let (path, host) = glib::filename_from_uri(uri).map_err(|_| DROP)?;
    if !path.is_absolute() || host.is_some_and(|h| !h.eq_ignore_ascii_case("localhost")) {
        return Err(DROP);
    }
    Ok(path)
}

#[tauri::command]
pub fn input_enabled(window: tauri::Window, drop_enabled: bool, paste_enabled: bool) {
    if let Ok(mut input) = window.state::<Mutex<Input>>().lock() {
        input.drop_enabled = drop_enabled;
        input.paste_enabled = paste_enabled;
        if !drop_enabled {
            input.hovering = false;
        }
    }
}

fn hover(window: &tauri::WebviewWindow, supported: bool) -> bool {
    let state = window.state::<Mutex<Input>>();
    let Ok(mut input) = state.lock() else {
        return false;
    };
    let active = supported && input.can_drop();
    if input.hovering != active {
        input.hovering = active;
        let _ = window.emit("native-hover", active);
    }
    active
}

pub fn install(window: tauri::WebviewWindow) -> tauri::Result<()> {
    window.manage(Mutex::new(Input::default()));
    window.clone().with_webview(move |webview| {
        let view = webview.inner();
        view.drag_dest_set(
            gtk::DestDefaults::empty(),
            &[gtk::TargetEntry::new(
                "text/uri-list",
                gtk::TargetFlags::empty(),
                0,
            )],
            gdk::DragAction::COPY,
        );
        let target = window.clone();
        view.connect_drag_data_received(move |view, context, _, _, data, _, time| {
            view.stop_signal_emission_by_name("drag-data-received");
            let accepted = offer(&target, dropped(data).map(Source::Drop));
            context.drag_finish(accepted, false, time);
        });
        let target = window.clone();
        view.connect_drag_motion(move |view, context, _, _, time| {
            let copy = gdk::DragAction::COPY;
            let supported = context.actions().contains(copy)
                && view.drag_dest_find_target(context, None).is_some();
            let action = if hover(&target, supported) {
                copy
            } else {
                gdk::DragAction::empty()
            };
            context.drag_status(action, time);
            true
        });
        let target = window.clone();
        view.connect_drag_leave(move |view, _, _| {
            view.stop_signal_emission_by_name("drag-leave");
            hover(&target, false);
        });
        let target = window.clone();
        view.connect_drag_drop(move |view, context, _, _, time| {
            hover(&target, false);
            if let Some(atom) = view.drag_dest_find_target(context, None)
                && context.actions().contains(gdk::DragAction::COPY)
                && target
                    .state::<Mutex<Input>>()
                    .lock()
                    .is_ok_and(|i| i.can_drop())
            {
                view.drag_get_data(context, &atom, time);
            } else {
                context.drag_finish(false, false, time);
            }
            true
        });
        view.connect_key_press_event(move |view, key| {
            let mods = key.state() & gtk::accelerator_get_default_mod_mask();
            if !key.is_send_event()
                && mods == gdk::ModifierType::CONTROL_MASK
                && paste_key(&view.display(), key)
                && offer(&window, Ok(Source::Paste))
            {
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    })
}

fn paste_key(display: &gdk::Display, key: &gdk::EventKey) -> bool {
    let value = key.keyval().to_lower();
    if value == gdk::keys::constants::v {
        return true;
    }
    // A non-Latin group can share a physical key with an unshifted Latin V.
    value
        .to_unicode()
        .is_some_and(|c| c.is_alphabetic() && !c.is_ascii())
        && gdk::Keymap::for_display(display).is_some_and(|map| {
            map.entries_for_keyval(*gdk::keys::constants::v)
                .iter()
                .any(|entry| {
                    entry.level() == 0 && entry.keycode() == u32::from(key.hardware_keycode())
                })
        })
}

pub fn read(window: &tauri::Window, token: u32) -> Result<Vec<u8>, &'static str> {
    let state = window.state::<Mutex<Input>>();
    let source = state.lock().map_err(|_| RETRY)?.take(token)?;
    let Source::Drop(path) = source else {
        return clipboard(window);
    };
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
        .map_err(|_| DROP)?;
    let meta = file.metadata().map_err(|_| DROP)?;
    if !meta.is_file() {
        return Err(DROP);
    }
    if meta.len() > LIMIT as u64 {
        return Err(LARGE);
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| DROP)?;
    if bytes.len() > LIMIT {
        return Err(LARGE);
    }
    Ok(bytes)
}

fn clipboard_bytes(
    length: i32,
    copy: impl FnOnce() -> Vec<u8>,
) -> Result<Option<Vec<u8>>, &'static str> {
    match length {
        ..=0 => Ok(None),
        n if n as usize > LIMIT => Err(LARGE),
        _ => Ok(Some(copy())),
    }
}

fn clipboard(window: &tauri::Window) -> Result<Vec<u8>, &'static str> {
    // Request encoded bytes, never a pixbuf decoded ahead of the size checks.
    for mime in ["image/png", "image/jpeg", "image/webp"] {
        let (tx, rx) = std::sync::mpsc::channel();
        window
            .run_on_main_thread(move || {
                let clipboard = gtk::Clipboard::get(&gdk::SELECTION_CLIPBOARD);
                clipboard.request_contents(&gdk::Atom::intern(mime), move |_, data| {
                    let _ = tx.send(clipboard_bytes(data.length(), || data.data()));
                });
            })
            .map_err(|_| PASTE)?;
        if let Some(bytes) = rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| PASTE)??
        {
            return Ok(bytes);
        }
    }
    Err(PASTE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_clipboard_is_rejected_before_copy() {
        assert_eq!(
            clipboard_bytes(67_108_865, || panic!("copied oversized data")),
            Err(LARGE)
        );
        assert_eq!(
            clipboard_bytes(-1, || panic!("copied missing data")),
            Ok(None)
        );
    }

    #[test]
    fn authorizations_are_single_use_and_scoped_to_the_gesture() {
        let mut input = Input {
            drop_enabled: true,
            token: 2,
            ..Input::default()
        };
        assert!(input.can_drop() && !input.can_paste());
        input.paste_enabled = true;
        input.pending = Some((Source::Paste, Instant::now() + Duration::from_secs(10)));
        assert!(!input.can_drop());
        assert!(!input.can_paste());
        assert!(matches!(input.take(1), Err(RETRY)));
        assert!(matches!(input.take(2), Ok(Source::Paste)));
        assert!(matches!(input.take(2), Err(RETRY)));
        assert!(input.can_drop() && input.can_paste());
        input.pending = Some((Source::Drop("old.png".into()), Instant::now()));
        assert!(matches!(input.take(2), Err(RETRY)));
        assert!(input.can_drop() && input.can_paste());
        input.pending = Some((Source::Paste, Instant::now()));
        assert!(matches!(input.take(2), Err(EXPIRED)));
        assert!(input.can_drop() && input.can_paste());
    }
}

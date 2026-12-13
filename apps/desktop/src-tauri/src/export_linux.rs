use crate::{PngDestination, choose_png};
use weedout_application::{Export, ExportCompletion};

pub fn copy_image(job: Export, window: &tauri::Window) -> Result<(), &'static str> {
    crate::copy_png(job.pixels(), |png| {
        let (tx, rx) = std::sync::mpsc::channel();
        // GTK owns the encoded bytes until another selection replaces ours.
        // Keep the export ticket on the worker until ownership is confirmed.
        window
            .run_on_main_thread(move || {
                let clipboard = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
                let target = gtk::TargetEntry::new("image/png", gtk::TargetFlags::empty(), 0);
                let accepted = clipboard.set_with_data(&[target], move |_, selection, _| {
                    selection.set(&gtk::gdk::Atom::intern("image/png"), 8, &png);
                });
                let _ = tx.send(accepted);
            })
            .is_ok()
            && rx.recv() == Ok(true)
    })
}

pub fn save_png(
    job: Export,
    _: Option<&tauri::Window>,
) -> Result<Option<ExportCompletion>, &'static str> {
    Ok(
        choose_png(std::process::Command::output)?.map(|destination| match destination {
            PngDestination::New(path) => job.write(&path),
            PngDestination::Replace(path) => job.replace(&path),
        }),
    )
}

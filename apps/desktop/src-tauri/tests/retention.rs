use image::{ImageFormat, RgbImage};
use std::io::Cursor;
use weedout::Workspace;
use weedout_application::{CpuModel, Library, Mode, ProcessingError, Processor};

fn photo() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::new(4, 3)
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

struct Synthetic(u8);
impl CpuModel for Synthetic {
    fn segment(&mut self, photo: &RgbImage) -> Result<image::GrayImage, ProcessingError> {
        Ok(image::GrayImage::from_pixel(
            photo.width(),
            photo.height(),
            image::Luma([self.0]),
        ))
    }
}

#[test]
fn private_work_never_enters_library_and_discard_cannot_interrupt_export() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut w = Workspace::default();
    w.open(1, &photo()).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Synthetic(0)));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    assert!(w.next_save().is_none());
    assert_eq!(w.status().0, "private");
    assert!(w.open(2, &photo()).unwrap_err().contains("private"));
    let job = w.start_export(1).unwrap();
    assert!(w.can_leave(true).unwrap_err().contains("export"));
    assert!(w.import(2, &photo(), None, true).is_err());
    // A clipboard consumer reads the pixels but returns no PNG completion.
    assert_eq!(job.pixels().dimensions(), (4, 3));
    drop(job);
    assert_eq!(w.status().0, "private");
    assert!(w.can_leave(false).unwrap_err().contains("Save PNG"));
    assert!(
        !w.import(2, b"private/path.jpg", None, true)
            .unwrap_err()
            .contains("path")
    );
    assert!(w.active().unwrap().mask().is_some());
    w.import(2, &photo(), None, true).unwrap();
    assert!(lib.entries().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn explicitly_saved_private_cutout_reopens_and_exports_offline() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut bytes = Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(4, 3, image::Rgba([255, 0, 0, 128]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    let mut w = Workspace::default();
    w.open(1, bytes.get_ref()).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Synthetic(255)));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    drop(worker);
    assert!(w.save_to_library(2, &lib, "wrong.png").is_err());
    assert!(w.next_save().is_none());
    w.save_to_library(1, &lib, "red.png").unwrap();
    assert!(w.save_to_library(1, &lib, "duplicate.png").is_err());
    let save = w.next_save().unwrap();
    assert_eq!(w.status().0, "saving");
    assert!(lib.entries().unwrap().is_empty());
    w.saved(save.write());
    assert_eq!(w.status().0, "safe");
    drop(w);

    let entries = lib.entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "red.png");
    let mut offline = Workspace::default();
    offline.reopen(3, &lib, &entries[0].id, false).unwrap();
    for (name, background, pixel) in [
        ("alpha.png", None, [255, 0, 0, 128]),
        ("solid.png", Some([0, 0, 255]), [128, 0, 127, 255]),
    ] {
        let path = dir.path().join(name);
        let mut job = offline.start_export(3).unwrap();
        if let Some(rgb) = background {
            job = job.on_background(rgb);
        }
        offline.finish_export(job.write(&path)).unwrap();
        assert_eq!(image::open(path).unwrap().into_rgba8()[(0, 0)].0, pixel);
    }
    offline.adjust(3, [10, 0, 0], true).unwrap();
    assert!(offline.next_save().is_some());
}

#[test]
fn failed_save_blocks_replacement_until_retry_or_explicit_discard() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("storage");
    let lib = Library::new(&path);
    let mut w = Workspace::default();
    w.import(1, &photo(), Some((&lib, "sample.png")), false)
        .unwrap();
    let job = w.next_save().unwrap();
    assert!(w.can_leave(true).is_err());
    w.saved(job.write());
    assert_eq!(w.status().0, "failed");
    assert!(w.can_leave(false).unwrap_err().contains("Reconnect"));
    assert!(w.can_leave(true).is_ok());
    std::fs::create_dir(path).unwrap();
    w.retry();
    let done = w.next_save().unwrap().write();
    w.saved(done);
    let mut worker = Processor::with_loader(|| Ok(Synthetic(0)));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    let done = w.next_save().unwrap().write();
    w.saved(done);
    w.can_leave(false).unwrap();
    let id = &lib.entries().unwrap()[0].id;
    let mut fresh = Workspace::default();
    let original = fresh.reopen(2, &lib, id, false).unwrap();
    assert_eq!(image::load_from_memory(&original).unwrap().width(), 4);
    assert_eq!(
        image::load_from_memory(&fresh.result_preview(2).unwrap().encode().unwrap())
            .unwrap()
            .into_rgba8()[(0, 0)][3],
        0
    );
    assert_eq!(fresh.status().0, "safe");
}

#[test]
fn transparent_source_reopens_with_its_own_alpha_before_processing() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let source = image::RgbaImage::from_pixel(3, 2, image::Rgba([36, 92, 201, 82]));
    let mut bytes = Cursor::new(Vec::new());
    source.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let mut w = Workspace::default();
    w.import(1, bytes.get_ref(), Some((&lib, "alpha.png")), false)
        .unwrap();
    let done = w.next_save().unwrap().write();
    w.saved(done);
    let preview = w
        .reopen(2, &lib, &lib.entries().unwrap()[0].id, false)
        .unwrap();
    assert_eq!(
        image::load_from_memory(&preview).unwrap().into_rgba8(),
        source
    );
    assert!(w.active().unwrap().mask().is_none());
}

#[test]
#[cfg(windows)]
#[ignore = "requires a built custom-protocol desktop app and WebView2"]
fn desktop_library_journey() {
    let profile = tempfile::tempdir().unwrap();
    let root = profile.path().join("library");
    std::fs::create_dir(&root).unwrap();
    let lib = Library::new(&root);
    for name in ["moon.png", "sun.png"] {
        let (opacity, mask) = if name == "moon.png" {
            (64, 128)
        } else {
            (255, 255)
        };
        let source = image::RgbaImage::from_pixel(192, 96, image::Rgba([0, 0, 0, opacity]));
        let mut s = lib.import(name, source).unwrap();
        if name == "moon.png" {
            let mut worker = Processor::with_loader(move || Ok(Synthetic(mask)));
            let job = s
                .start_processing(Mode::Cpu)
                .unwrap()
                .with_model(weedout_application::SegmenterId::Portrait);
            s.complete_processing(job.run(&mut worker, |_| {})).unwrap();
        } else {
            assert!(s.apply_mask(image::GrayImage::from_pixel(192, 96, image::Luma([mask]))));
        }
        let done = s.start_save().unwrap().write();
        s.complete_save(done);
        assert!(s.save_error().is_none());
    }
    let status = std::process::Command::new("node")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
        .arg("tests/library.mjs")
        .arg(profile.path())
        .arg(env!("CARGO_BIN_EXE_weedout"))
        .status()
        .unwrap();
    assert!(status.success());
    // The moon project was only inspected. Its full-resolution export must be unchanged.
    let moon = lib
        .entries()
        .unwrap()
        .into_iter()
        .find(|entry| entry.name == "moon.png")
        .unwrap();
    let mut reopened = lib.reopen(&moon.id).unwrap();
    let export = reopened.start_export().unwrap();
    assert_eq!(
        export.pixels(),
        &image::RgbaImage::from_pixel(192, 96, image::Rgba([0, 0, 0, 64]))
    );
}

#[test]
fn late_import_cannot_replace_a_newer_session_even_with_the_same_photo_id() {
    use std::sync::Mutex;
    let workspace = Mutex::new(Workspace::default());
    workspace.lock().unwrap().open(1, &photo()).unwrap();
    let pending = workspace.lock().unwrap().begin_replace(true).unwrap();
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| pending.import(1, &photo(), None).unwrap());
        let mut current = workspace.lock().unwrap();
        current.import(1, &photo(), None, true).unwrap();
        assert!(current.install(worker.join().unwrap()).is_err());
        assert_eq!(current.status().0, "private");
    });
}

#[test]
fn discard_permission_does_not_cover_a_later_processing_result() {
    let mut w = Workspace::default();
    w.open(1, &photo()).unwrap();
    let pending = w
        .begin_replace(true)
        .unwrap()
        .import(2, &photo(), None)
        .unwrap();
    let mut worker = Processor::with_loader(|| Ok(Synthetic(0)));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    assert!(w.install(pending).is_err());
    assert!(w.edit_state(1).is_ok());
}

#[test]
fn closing_an_empty_window_invalidates_pending_and_queued_opens() {
    let mut w = Workspace::default();
    let pending = w.begin_replace(false).unwrap();
    assert!(!w.close_if_empty(), "queue close while opening");
    w.mark_closed();
    assert!(
        w.install(pending.import(1, &photo(), None).unwrap())
            .is_err()
    );
    assert!(w.open(2, &photo()).is_err());
    assert!(w.active().is_none());
}

#[test]
fn reopen_rechecks_export_before_installing_the_prepared_project() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut s = lib.import("saved", RgbImage::new(8, 8)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let mut w = Workspace::default();
    w.open(1, &photo()).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Synthetic(0)));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    let project = w
        .begin_replace(true)
        .unwrap()
        .reopen(2, &lib, &lib.entries().unwrap()[0].id)
        .unwrap();
    let _export = w.start_export(1).unwrap();
    assert!(w.install(project).unwrap_err().contains("export"));
    assert!(w.edit_state(1).is_ok());
}

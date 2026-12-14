use image::{GrayImage, Luma, Rgb, RgbImage};
use weedout_application::{CloseDecision::*, Library};

#[test]
fn reset_round_trips_refined_full_size_pixels_and_saved_corrections_offline() {
    use image::{Rgba, RgbaImage};
    use weedout_application::{Edge, Matting, Mode};

    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let photo = RgbaImage::from_fn(2049, 5, |x, _| match x {
        0..=1023 => Rgba([0, 0, 255, 255]),
        1024 => Rgba([128, 0, 127, 255]),
        2048 => Rgba([255, 0, 0, 83]),
        _ => Rgba([255, 0, 0, 255]),
    });
    let mut session = library.import("edges.png", photo).unwrap();
    assert!(session.apply_mask(GrayImage::from_fn(2049, 5, |x, _| {
        Luma([match x {
            0..=1023 => 0,
            1024 => 128,
            _ => 255,
        }])
    })));
    let mut worker = Matting::new(dir.path().join("missing"), dir.path().join("cuda"));
    let clean = session
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Cpu, |_| {});
    session.complete_refinement(clean).unwrap();
    let automatic = session.start_export().unwrap().pixels().clone();
    assert_eq!(automatic.dimensions(), (2049, 5));
    assert!(automatic[(1024, 2)][0] > 128);
    assert_eq!(automatic[(2048, 2)][3], 83);

    session.preview_adjust(25, 2, 1);
    session.finish();
    session.begin(2048., 2., 0.5, 1., false);
    session.finish();
    session.begin(0., 2., 0.5, 1., true);
    session.finish();
    let corrected = session.start_export().unwrap().pixels().clone();
    assert_eq!(corrected[(2048, 2)][3], 0);
    assert_eq!(corrected[(0, 2)][3], 255);
    assert_ne!(corrected[(1024, 2)], automatic[(1024, 2)]);
    let save = session.start_save().unwrap();
    session.complete_save(save.write());
    assert_eq!(session.close_decision(), Safe);
    drop(session);

    let id = &library.entries().unwrap()[0].id;
    let mut saved = library.reopen(id).unwrap();
    assert!(!saved.can_undo());
    assert!(saved.can_reset_mask());
    assert_eq!(saved.start_export().unwrap().pixels(), &corrected);
    assert!(saved.reset_mask());
    assert_eq!(saved.adjustments(), ([0; 3], "clean"));
    assert_eq!(saved.start_export().unwrap().pixels(), &automatic);
    assert!(!saved.reset_mask());
    assert!(saved.undo());
    assert!(!saved.can_undo());
    assert_eq!(saved.adjustments(), ([25, 2, 1], "clean"));
    assert_eq!(saved.start_export().unwrap().pixels(), &corrected);
    let pending = saved.start_save().unwrap();
    assert!(saved.redo());
    assert_eq!(saved.start_export().unwrap().pixels(), &automatic);
    saved.complete_save(pending.write());
    assert_eq!(saved.close_decision(), WaitForSave);
    let newest = saved.start_save().unwrap();
    saved.complete_save(newest.write());
    assert_eq!(saved.close_decision(), Safe);
    drop(saved);

    let mut reopened = Library::new(dir.path()).reopen(id).unwrap();
    assert_eq!(reopened.adjustments(), ([0; 3], "clean"));
    assert!(!reopened.can_reset_mask());
    assert!(!reopened.can_undo());
    assert_eq!(reopened.start_export().unwrap().pixels(), &automatic);
}

#[test]
fn private_reset_requires_discard_after_export_and_never_autosaves() {
    use weedout_application::Session;

    let library = tempfile::tempdir().unwrap();
    let output = tempfile::tempdir().unwrap();
    let mut private = Session::open(RgbImage::new(2, 1)).unwrap();
    assert!(private.apply_mask(GrayImage::from_pixel(2, 1, Luma([255]))));
    private.begin(0., 0., 0.5, 1., false);
    private.finish();
    private
        .export_png(&output.path().join("corrected.png"))
        .unwrap();
    assert_eq!(private.close_decision(), Safe);
    assert!(private.reset_mask());
    assert_eq!(private.close_decision(), ConfirmDiscard);
    assert!(private.start_save().is_none());
    assert!(Library::new(library.path()).entries().unwrap().is_empty());
    assert_eq!(library.path().read_dir().unwrap().count(), 0);
}

#[test]
fn reopen_without_models_preserves_full_resolution_and_editable_mask() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let photo = RgbImage::from_fn(2049, 4, |x, y| Rgb([x as u8, y as u8, 31]));
    let mut session = library.import("example.png", photo.clone()).unwrap();
    session.apply_mask(GrayImage::from_pixel(2049, 4, Luma([128])));
    session.preview_adjust(25, 0, 0);
    session.finish();
    session.begin(2048., 2., 0.5, 1., false);
    session.finish();
    let expected = session.start_export().unwrap().pixels().clone();
    assert_eq!(expected[(2048, 2)].0, [0, 2, 31, 0]);
    let done = session.start_save().unwrap().write();
    session.complete_save(done);
    assert_eq!(session.close_decision(), Safe);
    drop(session);
    let fresh = Library::new(dir.path());
    let items = fresh.entries().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "example.png");
    let mut reopened = fresh.reopen(&items[0].id).unwrap();
    assert_eq!(reopened.photo(), &photo);
    assert_eq!(reopened.start_export().unwrap().pixels(), &expected);
    reopened.preview_adjust(0, 0, 0);
    reopened.finish();
    assert_eq!(reopened.mask().unwrap()[(2047, 2)][0], 128);
    assert_eq!(reopened.mask().unwrap()[(2048, 2)][0], 0);
}

#[test]
fn only_newest_finished_edit_follows_a_write_even_when_completion_arrives_mid_drag() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut s = lib.import("test", RgbImage::new(3, 1)).unwrap();
    let first = s.start_save().unwrap();
    s.apply_mask(GrayImage::from_pixel(3, 1, Luma([255])));
    s.begin(0., 0., 0.5, 1., false);
    s.finish();
    assert!(s.start_save().is_none());
    assert_eq!(s.close_decision(), WaitForSave);
    s.begin(1., 0., 0.5, 1., false);
    s.complete_save(first.write());
    let newest = s.start_save().unwrap();
    s.complete_save(newest.write());
    assert!(s.start_save().is_none());
    assert_eq!(s.close_decision(), PendingGesture);
    let id = &lib.entries().unwrap()[0].id;
    let saved = lib.reopen(id).unwrap();
    assert_eq!(saved.revision(), 2);
    assert_eq!(saved.mask().unwrap().as_raw(), &[0, 255, 255]);
    s.finish();
    assert_eq!(s.close_decision(), WaitForSave);
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert_eq!(
        lib.reopen(id).unwrap().mask().unwrap().as_raw(),
        &[0, 0, 255]
    );
}

#[test]
fn disconnected_storage_requires_explicit_retry_or_informed_discard() {
    let dir = tempfile::tempdir().unwrap();
    let drive = dir.path().join("drive");
    std::fs::create_dir(&drive).unwrap();
    let lib = Library::new(&drive);
    let mut s = lib.import("test", RgbImage::new(2, 1)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let id = &lib.entries().unwrap()[0].id;
    s.apply_mask(GrayImage::from_pixel(2, 1, Luma([125])));
    let writing = s.start_save().unwrap();
    let offline = dir.path().join("offline");
    std::fs::rename(&drive, &offline).unwrap();
    s.complete_save(writing.write());
    assert!(matches!(s.close_decision(),SaveFailed(reason) if reason.contains("Reconnect")));
    assert!(s.start_save().is_none());
    assert!(!drive.exists());
    s.begin(1., 0., 0.5, 1., false);
    s.finish();
    std::fs::rename(&offline, &drive).unwrap();
    assert_eq!(lib.reopen(id).unwrap().revision(), 0);
    s.retry_save();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert_eq!(s.close_decision(), Safe);
    assert_eq!(lib.reopen(id).unwrap().mask().unwrap().as_raw(), &[125, 0]);
}

#[test]
fn save_failure_stays_visible_during_export_and_survives_png_success() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path().join("offline"));
    let mut s = lib.import("photo", RgbImage::new(1, 1)).unwrap();
    s.apply_mask(GrayImage::new(1, 1));
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let job = s.start_export().unwrap();
    assert_eq!(s.close_decision(), WaitForExport);
    assert!(s.save_error().unwrap().contains("Reconnect"));
    s.complete_export(job.write(&dir.path().join("copy.png")))
        .unwrap();
    assert!(matches!(s.close_decision(), SaveFailed(_)));
}

#[test]
fn unrelated_files_do_not_hide_valid_entries_or_get_replaced_on_retry() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let other = dir
        .path()
        .join("42ebc110-e034-48fe-bbbc-8243ae04fa9b.weedout");
    std::fs::write(&other, b"untouched").unwrap();
    let mut s = lib.import("../name.png", RgbImage::new(2, 2)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let entries = lib.entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert!(lib.reopen("../name.png").is_err());
    let replaced = dir.path().join(format!("{}.weedout", entries[0].id));
    std::fs::write(&replaced, b"someone else").unwrap();
    s.apply_mask(GrayImage::new(2, 2));
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert!(matches!(s.close_decision(), SaveFailed(_)));
    assert_eq!(std::fs::read(other).unwrap(), b"untouched");
    assert_eq!(std::fs::read(replaced).unwrap(), b"someone else");
}

#[test]
fn offline_cleanup_foreground_and_original_are_both_preserved() {
    use weedout_application::{Edge, Matting, Mode};
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let photo = RgbImage::from_raw(3, 1, vec![0, 0, 255, 128, 0, 127, 255, 0, 0]).unwrap();
    let mut s = lib.import("clean.png", photo.clone()).unwrap();
    s.apply_mask(GrayImage::from_raw(3, 1, vec![0, 128, 255]).unwrap());
    let mut worker = Matting::new(dir.path().join("missing"), dir.path().join("cuda"));
    let clean = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Cpu, |_| {});
    s.complete_refinement(clean).unwrap();
    let expected = s.start_export().unwrap().pixels().clone();
    assert!(expected[(1, 0)][0] > 128);
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let mut reopened = lib.reopen(&lib.entries().unwrap()[0].id).unwrap();
    assert_eq!(reopened.photo(), &photo);
    assert_eq!(reopened.adjustments().1, "clean");
    assert_eq!(reopened.start_export().unwrap().pixels(), &expected);
}

#[test]
fn saving_an_older_photo_moves_it_to_the_front_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    for name in ["first", "second", "third"] {
        let mut s = lib.import(name, RgbImage::new(2, 2)).unwrap();
        let done = s.start_save().unwrap().write();
        s.complete_save(done);
    }
    let entries = lib.entries().unwrap();
    let mut first = lib
        .reopen(&entries.iter().find(|e| e.name == "first").unwrap().id)
        .unwrap();
    first.apply_mask(GrayImage::new(2, 2));
    let done = first.start_save().unwrap().write();
    first.complete_save(done);
    let fresh = Library::new(dir.path()).entries().unwrap();
    assert_eq!(
        fresh.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
        ["first", "third", "second"]
    );
    assert!(fresh[0].imported_us > 0);
}

#[test]
fn organizing_survives_a_pending_save_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut s = lib.import("sun.png", RgbImage::new(2, 2)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let id = lib.entries().unwrap().remove(0).id;
    s.apply_mask(GrayImage::new(2, 2));
    let pending = s.start_save().unwrap();
    lib.organize(
        &id,
        true,
        vec![" Coast ".into(), "coast".into(), "Sky".into()],
    )
    .unwrap();
    s.complete_save(pending.write());
    let fresh = Library::new(dir.path());
    let entry = fresh.entries().unwrap().remove(0);
    assert!(entry.favorite);
    assert_eq!(entry.tags, ["Coast", "Sky"]);
    assert!(fresh.reopen(&id).unwrap().mask().is_some());
    fresh.organize(&id, false, vec![]).unwrap();
    let entry = lib.entries().unwrap().remove(0);
    assert!(!entry.favorite && entry.tags.is_empty());
    assert!(lib.organize("../other", true, vec![]).is_err());
}

#[test]
fn switching_libraries_never_moves_work_or_recreates_disconnected_storage() {
    use std::fs;
    let home = tempfile::tempdir().unwrap();
    let drive = tempfile::tempdir().unwrap();
    let default = Library::new(home.path());
    default.choose(Some(drive.path())).unwrap();
    let selected = Library::new(home.path()).selected().unwrap();
    let mut s = selected.import("one.png", RgbImage::new(2, 2)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert_eq!(s.close_decision(), Safe);
    let path = drive.path().join("Weedout Library");
    let offline = drive.path().join("offline");
    fs::rename(&path, &offline).unwrap();
    assert!(default.selected().unwrap().entries().is_err());
    assert!(!path.exists());
    fs::create_dir(&path).unwrap();
    fs::write(path.join("other"), b"keep").unwrap();
    assert!(default.choose(Some(drive.path())).is_err());
    assert!(default.selected().unwrap().entries().is_err());
    s.apply_mask(GrayImage::new(2, 2));
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert!(s.save_error().is_some());
    assert_eq!(fs::read(path.join("other")).unwrap(), b"keep");
    fs::rename(&path, drive.path().join("unrelated")).unwrap();
    fs::rename(offline, &path).unwrap();
    default.choose(None).unwrap();
    assert!(default.selected().unwrap().entries().unwrap().is_empty());
    s.retry_save();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    default.choose(Some(drive.path())).unwrap();
    let fresh = default.selected().unwrap();
    let entry = fresh.entries().unwrap().remove(0);
    assert!(fresh.reopen(&entry.id).unwrap().mask().is_some());
}

#[test]
fn interrupted_selection_keeps_the_last_library_and_never_replaces_foreign_settings() {
    use std::fs;
    let home = tempfile::tempdir().unwrap();
    let drive = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let lib = Library::new(home.path());
    lib.choose(Some(drive.path())).unwrap();
    let partial = other.path().join("Weedout Library");
    fs::create_dir(&partial).unwrap();
    fs::write(partial.join(".weedout-library-v1"), b"unfinished").unwrap();
    fs::write(home.path().join(".tmp-stranded"), b"partial").unwrap();
    assert!(lib.choose(Some(other.path())).is_err());
    let fresh = Library::new(home.path()).selected().unwrap();
    assert_eq!(fresh.directory(), drive.path().join("Weedout Library"));
    let foreign = home.path().join("weedout-location.json");
    fs::write(&foreign, b"{}").unwrap();
    assert!(lib.choose(None).is_err());
    assert_eq!(fs::read(foreign).unwrap(), b"{}");
}

#[test]
fn foreign_label_files_cannot_hide_projects_or_be_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let mut s = library.import("sun.png", RgbImage::new(2, 2)).unwrap();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let id = library.entries().unwrap().remove(0).id;
    let foreign = dir.path().join(format!("{id}.labels"));
    std::fs::write(&foreign, b"unrelated").unwrap();
    assert_eq!(library.entries().unwrap()[0].name, "sun.png");
    assert!(library.organize(&id, true, vec![]).is_err());
    assert_eq!(std::fs::read(foreign).unwrap(), b"unrelated");
}

#[test]
fn rerun_keeps_saved_corrections_and_new_edits_in_undo_history() {
    use weedout_application::{Edge, Matting, Mode};
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut s = lib.import("photo", RgbImage::new(4, 1)).unwrap();
    s.apply_mask(GrayImage::from_pixel(4, 1, Luma([140])));
    let mut worker = Matting::new(dir.path().join("missing"), dir.path().join("cuda"));
    let clean = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Cpu, |_| {});
    s.complete_refinement(clean).unwrap();
    s.preview_adjust(10, 0, 0);
    s.finish();
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    let id = &lib.entries().unwrap()[0].id;
    let mut s = lib.reopen(id).unwrap();
    let original = s.mask().unwrap().clone();
    s.begin(0., 0., 1., 1., false);
    s.finish();
    let corrected = s.mask().unwrap().clone();
    assert!(s.apply_mask(GrayImage::new(4, 1)));
    assert_eq!(s.adjustments(), ([0; 3], "standard"));
    assert!(s.undo());
    assert_eq!(s.mask(), Some(&corrected));
    assert_eq!(s.adjustments(), ([10, 0, 0], "clean"));
    assert!(s.undo());
    assert_eq!(s.mask(), Some(&original));
    assert!(s.redo() && s.redo());
    assert_eq!(s.mask().unwrap().as_raw(), &[0; 4]);
    let done = s.start_save().unwrap().write();
    s.complete_save(done);
    assert_eq!(lib.reopen(id).unwrap().mask(), s.mask());
}

#[test]
fn concurrent_writers_publish_one_revision_and_keep_the_loser_exportable() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut first = lib.import("photo", RgbImage::new(4, 1)).unwrap();
    let done = first.start_save().unwrap().write();
    first.complete_save(done);
    let id = &lib.entries().unwrap()[0].id;
    let gate = std::sync::Barrier::new(8);
    let writers = std::thread::scope(|scope| {
        let handles: Vec<_> = (1..=8)
            .map(|value| {
                let mut s = Library::new(dir.path()).reopen(id).unwrap();
                s.apply_mask(GrayImage::from_pixel(4, 1, Luma([value])));
                let save = s.start_save().unwrap();
                let gate = &gate;
                scope.spawn(move || {
                    gate.wait();
                    s.complete_save(save.write());
                    s
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    let winners: Vec<_> = writers.iter().filter(|s| !s.needs_save()).collect();
    assert_eq!(winners.len(), 1);
    assert_eq!(lib.reopen(id).unwrap().mask(), winners[0].mask());
    for mut loser in writers.into_iter().filter(|s| s.needs_save()) {
        assert!(loser.save_error().unwrap().contains("another window"));
        assert!(loser.start_export().is_ok());
        loser.retry_save();
        let done = loser.start_save().unwrap().write();
        loser.complete_save(done);
        assert!(loser.needs_save());
    }
}

#[cfg(windows)]
#[test]
fn locked_project_does_not_hide_readable_neighbors_or_directory_errors() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    for name in ["locked", "available"] {
        let mut session = library.import(name, RgbImage::new(1, 1)).unwrap();
        let done = session.start_save().unwrap().write();
        session.complete_save(done);
    }
    let locked = library
        .entries()
        .unwrap()
        .into_iter()
        .find(|e| e.name == "locked")
        .unwrap();
    let path = dir.path().join(format!("{}.weedout", locked.id));
    let handle = std::fs::File::options()
        .read(true)
        .share_mode(0)
        .open(path)
        .unwrap();
    let entries = library.entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "available");
    drop(handle);
    assert_eq!(library.entries().unwrap().len(), 2);
    dir.close().unwrap();
    assert!(library.entries().is_err());
}

#[test]
fn library_thumbnail_is_a_bounded_png_of_the_saved_source_without_models() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let pixel = image::Rgba([13, 20, 77, 81]);
    let mut session = lib
        .import("photo", image::RgbaImage::from_pixel(2048, 1024, pixel))
        .unwrap();
    let done = session.start_save().unwrap().write();
    session.complete_save(done);
    let id = &lib.entries().unwrap()[0].id;
    let bytes = lib.thumbnail(id).unwrap();
    let png = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .unwrap()
        .into_rgba8();
    assert_eq!(png.dimensions(), (320, 160));
    assert_eq!(png[(20, 30)], pixel);
    assert!(lib.thumbnail("../other").is_err());
}

#[test]
fn removal_preserves_original_and_detaches_the_open_edit_only_on_success() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let original = dir.path().join("sun.png");
    std::fs::write(&original, b"original").unwrap();
    let mut session = lib.import("sun.png", RgbImage::new(3, 2)).unwrap();
    let done = session.start_save().unwrap().write();
    session.complete_save(done);
    let id = &lib.entries().unwrap()[0].id;
    lib.organize(id, true, vec!["Sky".into()]).unwrap();
    assert!(lib.remove("../sun.png", None).is_err());
    session.apply_mask(GrayImage::new(3, 2));
    let pending = session.start_save().unwrap();
    assert!(lib.remove(id, Some(&mut session)).is_err());
    assert!(lib.reopen(id).is_ok());
    session.complete_save(pending.write());
    assert!(lib.remove(id, Some(&mut session)).unwrap());
    assert!(Library::new(dir.path()).entries().unwrap().is_empty());
    assert!(!dir.path().join(format!("{id}.labels")).exists());
    assert_eq!(std::fs::read(original).unwrap(), b"original");
    assert_eq!(session.close_decision(), ConfirmDiscard);
    assert!(session.start_save().is_none());
    assert_eq!(
        session.start_export().unwrap().pixels().dimensions(),
        (3, 2)
    );
}

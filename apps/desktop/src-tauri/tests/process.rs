use image::{GrayImage, ImageFormat, RgbImage};
use std::io::Cursor;
use weedout::Workspace;
use weedout_application::{CpuModel, Mode, ProcessingError, Processor};

struct Half;
impl CpuModel for Half {
    fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError> {
        Ok(GrayImage::from_fn(photo.width(), photo.height(), |x, _| {
            image::Luma([if x < photo.width() / 2 { 0 } else { 255 }])
        }))
    }
}

fn photo(width: u32) -> Vec<u8> {
    let mut png = Cursor::new(Vec::new());
    RgbImage::from_pixel(width, 16, image::Rgb([20, 40, 60]))
        .write_to(&mut png, ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

#[test]
fn cutout_returns_bounded_transparent_png_and_keeps_full_mask() {
    let mut workspace = Workspace::default();
    workspace.open(1, &photo(3072)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = workspace
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    let png = workspace.finish(done).unwrap().encode().unwrap();
    let preview = image::load_from_memory_with_format(&png, ImageFormat::Png)
        .unwrap()
        .into_rgba8();
    assert_eq!(preview.dimensions(), (1536, 8));
    assert_eq!(preview.get_pixel(0, 0)[3], 0);
    assert_eq!(preview.get_pixel(1535, 7).0, [20, 40, 60, 255]);
    assert_eq!(
        workspace.active().unwrap().mask().unwrap().dimensions(),
        (3072, 16)
    );
}

#[test]
fn bounded_brush_patch_tracks_repeated_erasure_undo_and_reprocessing() {
    let mut workspace = Workspace::default();
    workspace.open(1, &photo(3072)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = workspace
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    workspace.finish(done).unwrap();
    let rect = [2048, 0, 2, 2];
    assert!(workspace.brush_patch(2, rect).is_err());
    assert!(workspace.brush_patch(1, [0, 0, 769, 1]).is_err());
    assert!(workspace.brush_patch(1, [u32::MAX, 0, 2, 2]).is_err());
    for _ in 0..2 {
        let png = workspace
            .edit(1, "erase", [1, 100], &[[2048.5, 0.5]])
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(
            image::load_from_memory(&png).unwrap().into_rgba8()[(1024, 0)][3],
            191
        );
        assert_eq!(
            workspace.brush_patch(1, rect).unwrap(),
            [0, 255, 255, 255, 255, 255, 255, 255]
        );
    }
    workspace.edit(1, "undo", [1, 100], &[]).unwrap();
    assert_eq!(workspace.brush_patch(1, rect).unwrap(), [255; 8]);
    workspace
        .edit(1, "erase", [1, 100], &[[2048.5, 0.5]])
        .unwrap();
    let done = workspace
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    workspace.finish(done).unwrap();
    assert_eq!(workspace.brush_patch(1, rect).unwrap(), [255; 8]);
}

#[test]
fn delayed_history_previews_match_full_resolution_pixels_after_replacement() {
    // Fractional scale on both axes, with color even under fully transparent pixels.
    let source = image::RgbaImage::from_fn(4096, 35, |x, y| {
        image::Rgba([x as u8, (x * y) as u8, (7 * y) as u8, (x + 9 * y) as u8])
    });
    let mut bytes = Cursor::new(Vec::new());
    source.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let mut w = Workspace::default();
    w.open(1, bytes.get_ref()).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(done).unwrap();
    let reference = |w: &mut Workspace| {
        image::imageops::thumbnail(w.start_export(1).unwrap().pixels(), 1536, 13)
    };
    let clean = reference(&mut w);
    let erased = w.edit(1, "erase", [31, 70], &[[3061., 17.]]).unwrap();
    let dab = reference(&mut w);
    assert_ne!(clean, dab);
    let undo = w.edit(1, "undo", [0, 0], &[]).unwrap();
    let redo = w.edit(1, "redo", [0, 0], &[]).unwrap();
    w.import(1, &photo(32), None, true).unwrap();
    for (preview, expected) in [(redo, &dab), (undo, &clean), (erased, &dab)] {
        let png = preview.encode().unwrap();
        assert_eq!(
            &image::load_from_memory(&png).unwrap().into_rgba8(),
            expected
        );
    }
}

#[test]
fn a_queued_request_cannot_start_on_a_replacement_photo() {
    let mut workspace = Workspace::default();
    workspace.open(1, &photo(32)).unwrap();
    workspace.import(2, &photo(32), None, true).unwrap();
    assert!(matches!(
        workspace.start(1, Mode::Cpu),
        Err(ProcessingError::Obsolete)
    ));
}

#[test]
fn reset_returns_the_automatic_preview_and_undo_restores_full_resolution() {
    let mut w = Workspace::default();
    w.open(7, &photo(3072)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = w.start(7, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    let automatic = w.finish(done).unwrap().encode().unwrap();
    assert!(!w.edit_state(7).unwrap().reset);
    w.adjust(7, [20, -2, 3], true).unwrap();
    w.edit(7, "erase", [6, 100], &[[2040.5, 8.5]]).unwrap();
    let corrected = w.active().unwrap().mask().unwrap().clone();
    assert_eq!(corrected[(2040, 8)][0], 0);
    assert!(w.edit_state(7).unwrap().reset);
    assert!(w.edit(6, "reset", [0, 100], &[]).is_err());
    let reset = w.edit(7, "reset", [0, 100], &[]).unwrap().encode().unwrap();
    assert_eq!(reset, automatic);
    assert_eq!(w.edit_state(7).unwrap().settings, [0; 3]);
    assert!(!w.edit_state(7).unwrap().reset);
    w.edit(7, "undo", [0, 100], &[]).unwrap();
    assert_eq!(w.edit_state(7).unwrap().settings, [20, -2, 3]);
    assert_eq!(w.active().unwrap().mask().unwrap(), &corrected);
}

#[test]
fn one_batch_is_one_full_resolution_edit() {
    let mut workspace = Workspace::default();
    workspace.open(7, &photo(3072)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = workspace
        .start(7, Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    workspace.finish(done).unwrap();
    let original = workspace.active().unwrap().photo().clone();
    let points = [[2000.5, 8.5], [2020.5, 8.5], [2040.5, 8.5]];
    let png = workspace
        .edit(7, "erase", [6, 100], &points)
        .unwrap()
        .encode()
        .unwrap();
    let preview = image::load_from_memory(&png).unwrap().into_rgba8();
    assert_eq!(preview.dimensions(), (1536, 8));
    assert_eq!(preview.get_pixel(1010, 4)[3], 0);
    let alpha = |w: &Workspace, x| w.active().unwrap().mask().unwrap().get_pixel(x, 8)[0];
    assert_eq!(alpha(&workspace, 1996), 255);
    assert_eq!(alpha(&workspace, 1997), 0);
    assert_eq!(alpha(&workspace, 2030), 0);
    let state = workspace.edit_state(7).unwrap();
    assert_eq!((state.width, state.height), (3072, 16));
    assert!(state.undo && !state.redo);
    assert_eq!(state.settings, [0; 3]);
    assert_eq!(state.edge, "clean");
    workspace.edit(7, "undo", [0, 100], &[]).unwrap();
    assert_eq!(alpha(&workspace, 2000), 255);
    assert_eq!(alpha(&workspace, 2040), 255);
    let state = workspace.edit_state(7).unwrap();
    assert!(!state.undo && state.redo);
    workspace.edit(7, "redo", [0, 100], &[]).unwrap();
    assert_eq!(alpha(&workspace, 2040), 0);
    workspace
        .edit(7, "restore", [2, 100], &points[..1])
        .unwrap();
    assert_eq!(alpha(&workspace, 2000), 255);
    assert_eq!(alpha(&workspace, 2040), 0);
    assert_eq!(workspace.active().unwrap().photo(), &original);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("corrected.png");
    let done = workspace.start_export(7).unwrap().write(&path);
    workspace.finish_export(done).unwrap();
    let pixels = image::open(path).unwrap().into_rgba8();
    assert_eq!(pixels.dimensions(), (3072, 16));
    assert_eq!(pixels[(2000, 8)].0, [20, 40, 60, 255]);
    assert_eq!(pixels[(2040, 8)].0, [20, 40, 60, 0]);
}

#[test]
fn export_blocks_replacement_until_cancel_and_keeps_the_document_on_failure() {
    let mut workspace = Workspace::default();
    workspace.open(1, &photo(3072)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let done = workspace
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    workspace.finish(done).unwrap();
    assert!(workspace.start_export(2).is_err());
    let job = workspace.start_export(1).unwrap();
    assert!(workspace.exporting());
    assert!(!workspace.close_if_empty());
    assert!(workspace.can_leave(true).is_err());
    assert!(workspace.open(2, &photo(20)).is_err());
    drop(job);
    assert!(!workspace.exporting());
    let dir = tempfile::tempdir().unwrap();
    let done = workspace
        .start_export(1)
        .unwrap()
        .write(&dir.path().join("missing/file.png"));
    assert!(
        workspace
            .finish_export(done)
            .unwrap_err()
            .contains("folder")
    );
    assert_eq!(workspace.status().0, "private");
    let path = dir.path().join("retry.png");
    let done = workspace.start_export(1).unwrap().write(&path);
    workspace.finish_export(done).unwrap();
    assert_eq!(
        image::open(path).unwrap().into_rgba8()[(3071, 15)].0,
        [20, 40, 60, 255]
    );
}

#[test]
fn slider_drag_has_one_revision_and_replays_at_full_size() {
    let mut w = Workspace::default();
    w.open(1, &photo(3072)).unwrap();
    let done = w
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut Processor::with_loader(|| Ok(Half)), |_| {});
    w.finish(done).unwrap();
    w.adjust(1, [0, -1, 0], false).unwrap();
    assert_eq!(w.active().unwrap().revision(), 1);
    assert!(w.start_export(1).is_err());
    let reverted = w.cancel_adjustment(1).unwrap().encode().unwrap();
    assert_eq!(reverted, w.result_preview(1).unwrap().encode().unwrap());
    assert_eq!(w.active().unwrap().revision(), 1);
    assert!(!w.edit_state(1).unwrap().undo);
    assert_eq!(w.edit_state(1).unwrap().settings, [0; 3]);
    assert!(w.start_export(1).is_ok());
    w.adjust(1, [0, -1, 0], false).unwrap();
    w.adjust(1, [0, 2, 0], true).unwrap();
    assert_eq!(w.active().unwrap().revision(), 2);
    assert_eq!(w.start_export(1).unwrap().pixels()[(1534, 8)][3], 255);
    w.edit(1, "undo", [0, 100], &[]).unwrap();
    assert_eq!(w.start_export(1).unwrap().pixels()[(1534, 8)][3], 0);
    assert_eq!(w.active().unwrap().adjustments(), ([0, 0, 0], "clean"));
    assert!(w.adjust(2, [0, 1, 0], true).is_err());
}

#[test]
fn restore_respects_source_alpha_in_private_and_saved_previews_and_exports() {
    let dir = tempfile::tempdir().unwrap();
    let library = weedout_application::Library::new(dir.path());
    let source = image::RgbaImage::from_fn(4, 1, |x, _| {
        image::Rgba([200, 21, 98, [0, 80, 0, 120][x as usize]])
    });
    let mut bytes = Cursor::new(Vec::new());
    source.write_to(&mut bytes, ImageFormat::Png).unwrap();
    let alpha = |preview: weedout::Preview| {
        let png = preview.encode().unwrap();
        image::load_from_memory(&png)
            .unwrap()
            .into_rgba8()
            .pixels()
            .map(|p| p[3])
            .collect::<Vec<_>>()
    };
    for saved in [false, true] {
        let mut w = Workspace::default();
        w.import(
            1,
            bytes.get_ref(),
            saved.then_some((&library, "alpha.png")),
            false,
        )
        .unwrap();
        let mut worker = Processor::with_loader(|| Ok(Half));
        let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
        let before = w.finish(done).unwrap();
        // One pixel from the center of a fully soft radius-2 brush, restore
        // half the original alpha of 80. The rightmost pixel stays unchanged.
        let soft = w.edit(1, "restore", [4, 0], &[[2.5, 0.5]]).unwrap();
        assert_eq!(alpha(soft), [0, 40, 0, 120]);
        assert_eq!(w.brush_patch(1, [1, 0, 2, 1]).unwrap(), [40, 80, 0, 0]);
        assert_eq!(w.start_export(1).unwrap().pixels()[(1, 0)][3], 40);
        w.edit(1, "undo", [0, 100], &[]).unwrap();
        let restored = w.edit(1, "restore", [10, 100], &[[2., 0.5]]).unwrap();
        assert_eq!(alpha(restored), [0, 80, 0, 120]);
        assert_eq!(alpha(before), [0, 0, 0, 120]);
        assert_eq!(
            alpha(w.edit(1, "undo", [0, 100], &[]).unwrap()),
            [0, 0, 0, 120]
        );
        assert_eq!(
            alpha(w.edit(1, "redo", [0, 100], &[]).unwrap()),
            [0, 80, 0, 120]
        );
        if saved {
            let done = w.next_save().unwrap().write();
            w.saved(done);
            w.reopen(1, &library, &library.entries().unwrap()[0].id, false)
                .unwrap();
            assert_eq!(alpha(w.result_preview(1).unwrap()), [0, 80, 0, 120]);
        }
        assert_eq!(w.start_export(1).unwrap().pixels(), &source);
    }
}

#[test]
fn encoding_an_edit_after_undo_still_shows_the_edited_pixels() {
    let workspace = std::sync::Mutex::new(Workspace::default());
    let mut w = workspace.lock().unwrap();
    w.open(1, &photo(32)).unwrap();
    let done = w
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut Processor::with_loader(|| Ok(Half)), |_| {});
    w.finish(done).unwrap();
    let erased = w.edit(1, "erase", [6, 100], &[[24., 8.]]).unwrap();
    w.edit(1, "undo", [0, 100], &[]).unwrap();
    assert_eq!(w.active().unwrap().mask().unwrap()[(24, 8)][0], 255);
    let png = std::thread::spawn(move || erased.encode().unwrap())
        .join()
        .unwrap();
    assert_eq!(
        image::load_from_memory(&png).unwrap().into_rgba8()[(24, 8)][3],
        0
    );
}

#[test]
fn refinement_progress_belongs_to_one_session_and_ticket() {
    let mut w = Workspace::default();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let mut load = |w: &mut Workspace| {
        w.import(1, &photo(16), None, true).unwrap();
        let done = w.start(1, Mode::Cpu).unwrap().run(&mut worker, |_| {});
        w.finish(done).unwrap();
    };

    load(&mut w);
    let first = w.refine(1, weedout_application::Edge::Clean).unwrap();
    let accepts = first.progress_filter();
    assert!(accepts(w.active().unwrap()));
    let second = w.refine(1, weedout_application::Edge::Clean).unwrap();
    assert!(!accepts(w.active().unwrap()));
    let accepts = second.progress_filter();
    load(&mut w);
    assert!(!accepts(w.active().unwrap()));
    let dir = tempfile::tempdir().unwrap();
    let mut matte =
        weedout_application::Matting::new(dir.path().join("missing"), dir.path().join("cuda"));
    let done = second.run(&mut matte, Mode::Cpu, |_| {});
    assert!(w.finish_refinement(done).is_err());
    assert_eq!(w.edit_state(1).unwrap().edge, "clean");
}

#[test]
fn lost_slider_release_does_not_block_export_close_or_undo() {
    let mut w = Workspace::default();
    w.open(1, &photo(32)).unwrap();
    let done = w
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut Processor::with_loader(|| Ok(Half)), |_| {});
    w.finish(done).unwrap();
    w.adjust(1, [0, 2, 0], true).unwrap();
    let draft = w.slider_preview(1, [0, -2, 0]).unwrap();
    assert_ne!(
        draft.encode().unwrap(),
        w.result_preview(1).unwrap().encode().unwrap()
    );
    assert_eq!(w.edit_state(1).unwrap().settings, [0, 2, 0]);
    assert!(w.start_export(1).is_ok());
    assert!(w.can_leave(true).is_ok());
    w.edit(1, "undo", [0, 100], &[]).unwrap();
    assert_eq!(w.edit_state(1).unwrap().settings, [0; 3]);
}

#[test]
fn brush_replays_in_order_after_adjustment_and_offline_reopen() {
    let models = tempfile::tempdir().unwrap();
    let lite = weedout_setup::Asset::Segmenter(weedout_setup::SegmenterId::Lite);
    let paths = weedout_setup::ModelPaths::new(models.path(), None);
    std::fs::write(paths.path(lite), b"synthetic").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let library = weedout_application::Library::new(dir.path());
    let mut w = Workspace::default();
    w.import(1, &photo(32), Some((&library, "paint.png")), false)
        .unwrap();
    let done = w
        .start(1, Mode::Cpu)
        .unwrap()
        .run(&mut Processor::with_loader(|| Ok(Half)), |_| {});
    w.finish(done).unwrap();
    let alpha = |w: &mut Workspace| w.start_export(1).unwrap().pixels()[(30, 0)][3];
    w.edit(1, "erase", [4, 0], &[[31.5, 0.5], [31.5, 3.5], [31.5, 0.5]])
        .unwrap();
    assert_eq!(alpha(&mut w), 128);
    w.edit(1, "undo", [0, 0], &[]).unwrap();
    assert_eq!(alpha(&mut w), 255);
    w.edit(1, "redo", [0, 0], &[]).unwrap();
    assert_eq!(alpha(&mut w), 128);
    w.edit(1, "restore", [1, 100], &[[31.1, 0.1]]).unwrap();
    w.adjust(1, [0, 2, 0], true).unwrap();
    let pixels = w.start_export(1).unwrap().pixels().clone();
    assert_eq!(pixels[(14, 0)][3], 255);
    assert_eq!(pixels[(30, 0)][3], 128);
    assert_eq!(pixels[(31, 0)][3], 255);
    let done = w.next_save().unwrap().write();
    w.saved(done);
    drop(w);
    drop(library);
    weedout::storage::Storage::new(models.path(), models.path(), None)
        .remove(weedout::storage::Component::Model(lite), 9)
        .unwrap();
    let library = weedout_application::Library::new(dir.path());
    let mut offline = Workspace::default();
    offline
        .reopen(1, &library, &library.entries().unwrap()[0].id, false)
        .unwrap();
    assert_eq!(offline.start_export(1).unwrap().pixels(), &pixels);
    offline.adjust(1, [0, 0, 0], true).unwrap();
    assert_ne!(offline.start_export(1).unwrap().pixels(), &pixels);
}

#[test]
fn only_the_latest_confirmed_switch_can_replace_the_displayed_cutout() {
    use weedout_application::SegmenterId::{General, Lite};
    let mut w = Workspace::default();
    w.open(7, &photo(32)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let run =
        |job: weedout_application::ProcessingJob, worker: &mut Processor| job.run(worker, |_| {});
    let first = run(w.switch(7, 1, Mode::Cpu, false).unwrap(), &mut worker);
    w.stage(1, first).unwrap();
    w.accept_switch(7, 1).unwrap();
    let state = w.edit_state(7).unwrap();
    assert!(!state.corrected && !state.undo);
    let summary = state.run.unwrap();
    assert!(summary.contains("Segmentation · CPU only"));
    assert!(summary.contains("Cleanup · CPU"));
    assert!(summary.contains("ms"));
    assert!(!summary.contains("cached"));
    w.adjust(7, [20, 0, 0], true).unwrap();
    assert!(w.edit_state(7).unwrap().corrected);
    assert!(w.switch(7, 2, Mode::Cpu, false).is_err());
    let old = run(w.switch(7, 3, Mode::Cpu, true).unwrap(), &mut worker);
    w.stage(3, old).unwrap();
    assert!(w.start_export(7).is_err());
    let new = w
        .switch(7, 5, Mode::Auto, true)
        .unwrap()
        .with_model(General);
    assert!(w.switch(7, 4, Mode::Cpu, true).is_err());
    assert!(w.accept_switch(7, 3).is_err());
    w.stage(5, run(new, &mut worker)).unwrap();
    w.accept_switch(7, 5).unwrap();
    assert!(!w.edit_state(7).unwrap().corrected);
    assert_eq!(w.edit_state(7).unwrap().model, Some(General.label()));
    w.edit(7, "undo", [0, 0], &[]).unwrap();
    let state = w.edit_state(7).unwrap();
    assert_eq!(state.model, Some(Lite.label()));
    assert_eq!(state.settings, [20, 0, 0]);
    assert!(w.start_export(7).is_ok());
}

#[test]
fn failed_preview_delivery_preserves_the_saved_edit_and_lost_commit_replies_are_recoverable() {
    let dir = tempfile::tempdir().unwrap();
    let library = weedout_application::Library::new(dir.path());
    let mut w = Workspace::default();
    w.import(7, &photo(32), Some((&library, "photo")), false)
        .unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let first = w
        .switch(7, 1, Mode::Cpu, false)
        .unwrap()
        .run(&mut worker, |_| {});
    w.stage(1, first).unwrap();
    w.accept_switch(7, 1).unwrap();
    w.adjust(7, [20, 2, 0], true).unwrap();
    let save = w.next_save().unwrap().write();
    w.saved(save);
    let prior = w.start_export(7).unwrap().pixels().clone();
    for request in [2, 3] {
        let done = w
            .switch(7, request, Mode::Cpu, true)
            .unwrap()
            .run(&mut worker, |_| {});
        w.stage(request, done).unwrap();
        let png = w.processing_preview(7, request).unwrap().encode().unwrap();
        assert_ne!(image::load_from_memory(&png).unwrap().into_rgba8(), prior);
        assert!(w.next_save().is_none());
        assert!(w.start_export(7).is_err());
        if request == 2 {
            assert!(!w.resolve_switch(7, request));
            assert!(w.accept_switch(7, request).is_err());
            assert_eq!(w.start_export(7).unwrap().pixels(), &prior);
            assert!(w.edit_state(7).unwrap().corrected);
        } else {
            w.accept_switch(7, request).unwrap();
            assert!(w.resolve_switch(7, request));
            assert!(w.resolve_switch(7, request));
            assert_eq!(
                w.start_export(7).unwrap().pixels(),
                &image::load_from_memory(&png).unwrap().into_rgba8()
            );
            assert!(w.next_save().is_some());
        }
    }
}

#[test]
fn cancelling_a_lost_request_also_rejects_its_late_worker_result() {
    let mut w = Workspace::default();
    w.open(7, &photo(32)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Half));
    let first = w.start(7, Mode::Cpu).unwrap().run(&mut worker, |_| {});
    w.finish(first).unwrap();
    let job = w.switch(7, 1, Mode::Cpu, false).unwrap();
    assert!(!w.resolve_switch(7, 1));
    assert!(w.start_export(7).is_ok());
    assert!(w.stage(1, job.run(&mut worker, |_| {})).is_err());
    assert!(w.accept_switch(7, 1).is_err());
    assert!(!w.edit_state(7).unwrap().undo);
}

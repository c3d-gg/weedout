use image::{GrayImage, Luma, RgbImage};
use weedout_application::{
    CpuModel, Device, Library, Mode, ProcessingError, Processor,
    SegmenterId::{General, Lite, Portrait},
};

struct Solid;
impl CpuModel for Solid {
    fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError> {
        Ok(GrayImage::from_pixel(
            photo.width(),
            photo.height(),
            Luma([255]),
        ))
    }
}

#[test]
fn saves_capture_the_displayed_segmentation_even_across_undo_and_redo() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let mut session = library.import("same.png", RgbImage::new(8, 8)).unwrap();
    let mut processor = Processor::with_model_loader(|_| Ok(Solid));
    for model in [General, Lite, Portrait] {
        let job = session
            .start_processing(Mode::Cpu)
            .unwrap()
            .with_model(model);
        session
            .complete_processing(job.run(&mut processor, |_| {}))
            .unwrap();
        let save = session.start_save().unwrap();
        if model != General {
            assert!(session.undo());
        }
        session.complete_save(save.write());
        let id = &library.entries().unwrap()[0].id;
        let reopened = library.reopen(id).unwrap();
        assert_eq!(reopened.last_model(), Some(model));
        assert_eq!(reopened.last_device(), Some(Device::Cpu));
        assert!(reopened.last_run().is_none());
        if model != General {
            let previous = if model == Lite { General } else { Lite };
            let save = session.start_save().unwrap();
            assert!(session.redo());
            session.complete_save(save.write());
            assert_eq!(library.reopen(id).unwrap().last_model(), Some(previous));
            assert_eq!(session.last_model(), Some(model));
        }
    }
}

#[test]
fn offline_reopen_and_failed_retries_preserve_full_size_png_and_reset_baseline() {
    use image::{Rgba, RgbaImage};
    use weedout_application::{Edge, Matting};

    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let source = RgbaImage::from_fn(2051, 9, |x, y| {
        Rgba([x as u8, y as u8, 123, if x == 2050 { 81 } else { 255 }])
    });
    let mut s = library.import("wide.png", source.clone()).unwrap();
    let job = s.start_processing(Mode::Auto).unwrap().with_model(Portrait);
    s.complete_processing(job.run(&mut Processor::with_loader(|| Ok(Solid)), |_| {}))
        .unwrap();
    let missing = dir.path().join("absent");
    let mut matte = Matting::new(missing.clone(), missing.clone());
    let standard = s
        .start_refinement(Edge::Standard)
        .unwrap()
        .run(&mut matte, Mode::Cpu, |_| {});
    s.complete_refinement(standard).unwrap();
    assert_eq!(s.start_export().unwrap().pixels(), &source);
    s.preview_adjust(-17, 1, 2);
    s.finish();
    s.begin(2047.5, 4.5, 4.5, 0.25, false);
    s.paint(2040.5, 4.5);
    s.finish();
    s.begin(2047.5, 4.5, 1., 1., true);
    s.finish();
    let before = s.start_export().unwrap().pixels().clone();
    assert_eq!(before[(2047, 4)][3], 255);
    assert_eq!(before[(2040, 4)][3], 0);
    let save = s.start_save().unwrap();
    s.complete_save(save.write());
    drop(s);

    let id = &library.entries().unwrap()[0].id;
    let mut s = library.reopen(id).unwrap();
    let retry = s.start_processing(Mode::Cpu).unwrap().with_model(General);
    assert_eq!(
        s.complete_processing(retry.run(&mut Processor::new(missing), |_| {})),
        Err(ProcessingError::ModelUnavailable)
    );
    let refinement = s
        .start_refinement(Edge::Matte)
        .unwrap()
        .run(&mut matte, Mode::Cpu, |_| {});
    assert!(s.complete_refinement(refinement).is_err());
    assert_eq!(s.last_model(), Some(Portrait));
    assert_eq!(
        s.last_device(),
        Some(Device::CpuFallback(
            weedout_application::FallbackCause::Unsupported
        ))
    );
    assert_eq!(s.adjustments(), ([-17, 1, 2], "standard"));
    assert!(!s.needs_save());
    let png = dir.path().join("offline.png");
    s.export_png(&png).unwrap();
    assert_eq!(image::open(png).unwrap().into_rgba8(), before);
    assert!(s.reset_mask());
    let save = s.start_save().unwrap();
    s.complete_save(save.write());
    let mut reset = library.reopen(id).unwrap();
    assert!(!reset.can_reset_mask());
    assert_eq!(reset.last_model(), Some(Portrait));
    assert_eq!(reset.adjustments(), ([0; 3], "standard"));
    assert_eq!(reset.start_export().unwrap().pixels(), &source);
}

#[test]
fn switching_retains_recent_models_and_runs_across_eviction_and_branching() {
    let mut s = weedout_application::Session::open(RgbImage::new(8, 8)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let models = [General, Lite, Portrait];
    for i in 0usize..40 {
        let job = s
            .start_processing(Mode::Cpu)
            .unwrap()
            .with_model(models[i % 3]);
        s.complete_processing(job.run(&mut worker, |_| {})).unwrap();
        s.preview_adjust(i as i32 + 1, 0, 0);
        s.finish();
    }
    for i in (8..40).rev() {
        assert_eq!(s.adjustments().0[0], i + 1);
        assert_eq!(s.last_model(), Some(models[i as usize % 3]));
        assert!(s.last_run().is_some());
        assert!(s.undo());
        assert_eq!(s.undo(), i != 8);
    }
    assert!(s.redo());
    let job = s.start_processing(Mode::Cpu).unwrap().with_model(General);
    s.complete_processing(job.run(&mut worker, |_| {})).unwrap();
    assert!(!s.can_redo());
    assert!(s.undo());
    assert_eq!(s.last_model(), Some(Portrait));
    assert_eq!(s.adjustments().0[0], 9);
    assert!(s.redo());
    assert_eq!(s.last_model(), Some(General));
}

#[test]
fn typed_fallback_survives_reopening_without_runtime_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let library = Library::new(dir.path());
    let mut session = library.import("safe.png", RgbImage::new(8, 8)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Solid)).with_cuda_model_loader(|_| {
        Err::<Solid, _>(weedout_application::FallbackCause::Initialization)
    });
    let job = session.start_processing(Mode::Auto).unwrap();
    session
        .complete_processing(job.run(&mut worker, |_| {}))
        .unwrap();
    let save = session.start_save().unwrap();
    session.complete_save(save.write());
    let reopened = library.reopen(&library.entries().unwrap()[0].id).unwrap();
    assert_eq!(
        reopened.last_device(),
        Some(Device::CpuFallback(
            weedout_application::FallbackCause::Initialization
        ))
    );
    let project = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension() == Some("weedout".as_ref()))
        .unwrap();
    let bytes = std::fs::read(project).unwrap();
    let data = String::from_utf8_lossy(&bytes);
    assert!(data.contains(r#""cause":"Initialization""#));
    assert!(!data.contains("CUDA initialization failed"));
}

#[test]
fn saved_fallback_codes_are_independent_of_display_copy() {
    use weedout_application::FallbackCause::*;
    for (cause, code) in [
        (Unsupported, "Unsupported"),
        (Missing, "Missing"),
        (Damaged, "Damaged"),
        (CpuLoaded, "CpuLoaded"),
        (Access, "Access"),
        (Runtime, "Runtime"),
        (Weights, "Weights"),
        (Initialization, "Initialization"),
        (Inference, "Inference"),
    ] {
        assert_eq!(serde_json::to_value(cause).unwrap(), code);
        assert_eq!(
            serde_json::from_value::<weedout_application::FallbackCause>(serde_json::json!(code))
                .unwrap(),
            cause
        );
    }
    assert!(serde_json::to_value(Unknown).is_err());
}

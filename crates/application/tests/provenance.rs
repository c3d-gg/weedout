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
    assert!(matches!(s.last_device(), Some(Device::CpuFallback(_))));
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

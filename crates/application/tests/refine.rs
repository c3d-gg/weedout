use image::{GrayImage, Luma, Rgb, RgbImage};
use weedout_application::{Device, Edge, Matting, Mode, Session};

#[test]
fn offline_cleanup_survives_failed_matte_retry_and_stale_completion() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = Matting::new(dir.path().join("missing.onnx"), dir.path().join("cuda"));
    let photo = RgbImage::from_fn(3, 1, |x, _| {
        Rgb([[0, 0, 255], [128, 0, 127], [255, 0, 0]][x as usize])
    });
    let mut s = Session::open(photo.clone()).unwrap();
    s.apply_mask(GrayImage::from_fn(3, 1, |x, _| {
        Luma([[0, 128, 255][x as usize]])
    }));
    let mut stages = vec![];
    let stale = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Auto, |_| {});
    let done = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Auto, |d| stages.push(d));
    assert!(s.complete_refinement(stale).is_err());
    s.complete_refinement(done).unwrap();
    assert_eq!(stages, [("Cleanup", Device::Cpu)]);
    assert_eq!(s.photo(), &photo);
    let good = s.start_export().unwrap().pixels().clone();
    assert!(good[(1, 0)][0] > 128);
    for _ in 0..2 {
        let done = s
            .start_refinement(Edge::Matte)
            .unwrap()
            .run(&mut worker, Mode::Auto, |_| {});
        assert!(
            s.complete_refinement(done)
                .unwrap_err()
                .contains("ViTMatte")
        );
        assert_eq!(s.revision(), 2);
        assert_eq!(s.start_export().unwrap().pixels(), &good);
    }
    assert!(s.undo());
    assert_eq!(s.foreground(), &photo);
    assert!(s.redo());
    assert_ne!(s.foreground(), &photo);
    assert!(!dir.path().join("missing.onnx").exists());
}

#[test]
#[ignore = "requires local Lite and ViTMatte, ONNX Runtime and fine/translucent PNGs"]
fn real_edges_export_at_source_size() {
    use std::path::PathBuf;
    use weedout_application::Processor;
    let dir = PathBuf::from(std::env::var_os("WEEDOUT_MODEL_DIR").unwrap());
    let inputs = PathBuf::from(std::env::var_os("WEEDOUT_FIXTURES").unwrap());
    let mut processor = Processor::new(dir.join("birefnet-general-lite.onnx"));
    let mut worker = Matting::new(dir.join("vitmatte.onnx"), PathBuf::new());
    let output = tempfile::tempdir().unwrap();
    for name in ["fine.png", "translucent.png"] {
        let photo = image::open(inputs.join(name)).unwrap().into_rgb8();
        let projects = tempfile::tempdir().unwrap();
        let library = weedout_application::Library::new(projects.path());
        let mut source = image::DynamicImage::ImageRgb8(photo.clone()).into_rgba8();
        source[(0, 0)][3] = 71;
        let mut s = library.import(name, source).unwrap();
        let done = s
            .start_processing(Mode::Cpu)
            .unwrap()
            .run(&mut processor, |_| {});
        s.complete_processing(done).unwrap();
        let base = s.mask().unwrap().clone();
        let mut stages = vec![];
        let done = s
            .start_refinement(Edge::Matte)
            .unwrap()
            .run(&mut worker, Mode::Cpu, |d| stages.push(d));
        s.complete_refinement(done).unwrap();
        assert_eq!(
            stages,
            [("ViTMatte", Device::Cpu), ("Cleanup", Device::Cpu)]
        );
        assert_eq!(s.photo(), &photo);
        let matte = s.mask().unwrap().clone();
        assert_ne!(matte, base);
        assert!(matte.iter().any(|v| (10..245).contains(v)));
        assert!(s.undo());
        assert_eq!(s.mask(), Some(&base));
        assert!(s.redo());
        s.preview_adjust(10, 0, 1);
        s.finish();
        assert_ne!(s.mask(), Some(&matte));
        let path = output.path().join(name);
        s.export_png(&path).unwrap();
        let png = image::open(path).unwrap().into_rgba8();
        assert_eq!(png.dimensions(), photo.dimensions());
        assert!(
            png.pixels()
                .map(|p| p[3])
                .eq(s.mask().unwrap().iter().copied())
        );
        let save = s.start_save().unwrap().write();
        s.complete_save(save);
        let entry = library.entries().unwrap().pop().unwrap();
        let mut reopened = library.reopen(&entry.id).unwrap();
        assert_eq!(reopened.source_alpha().unwrap()[(0, 0)][0], 71);
        assert_eq!(reopened.photo(), &photo);
        assert_eq!(reopened.start_export().unwrap().pixels(), &png);
        // RGBA, base alpha and matte each occupy one byte per channel, plus small edit metadata.
        let size = std::fs::read_dir(projects.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .metadata()
            .unwrap()
            .len();
        assert!(
            size < matte.len() as u64 * 6 + 4096,
            "{size} bytes for {name}"
        );
        println!(
            "{name} {:?} · {stages:?} · {} partial pixels",
            png.dimensions(),
            png.pixels().filter(|p| (1..255).contains(&p[3])).count()
        );
    }
}

#[test]
fn saved_refinement_excludes_live_slider_and_reopens_without_inference() {
    let photo = RgbImage::from_fn(3, 1, |x, _| {
        Rgb([[0, 0, 255], [128, 0, 127], [255, 0, 0]][x as usize])
    });
    let mut s = Session::open(photo.clone()).unwrap();
    s.apply_mask(GrayImage::from_raw(3, 1, vec![0, 128, 255]).unwrap());
    let mut worker = Matting::new("missing".into(), "missing".into());
    let done = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Cpu, |_| {});
    s.complete_refinement(done).unwrap();
    s.preview_adjust(25, 0, 0);
    s.finish();
    let committed = s.start_export().unwrap().pixels().clone();
    s.preview_adjust(-25, 0, 0);
    let (base, edits) = s.committed_edits().unwrap();
    assert_eq!(base.as_raw(), &[0, 128, 255]);
    let doc = weedout_editing::Document::reopen(3, 1, base.as_raw().clone(), edits).unwrap();
    assert_eq!(doc.render(&photo).unwrap(), committed);
    assert_eq!(doc.settings(), (25, 0, 0));
}
#[test]
fn matte_reports_attempt_before_fallback_and_respects_explicit_cpu() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = Matting::new(dir.path().join("missing.onnx"), dir.path().join("cuda"));
    let mut s = Session::open(RgbImage::new(2, 2)).unwrap();
    s.apply_mask(GrayImage::new(2, 2));
    for mode in [Mode::Auto, Mode::Cpu] {
        let mut stages = vec![];
        let done = s
            .start_refinement(Edge::Matte)
            .unwrap()
            .run(&mut worker, mode, |stage| stages.push(stage));
        assert!(s.complete_refinement(done).is_err());
        match mode {
            Mode::Cpu => assert_eq!(stages, [("ViTMatte", Device::Cpu)]),
            Mode::Auto => {
                #[cfg(all(windows, target_arch = "x86_64"))]
                assert_eq!(stages.remove(0), ("ViTMatte", Device::TryingCuda));
                assert!(
                    matches!(stages.as_slice(), [("ViTMatte", Device::CpuFallback(reason))] if !reason.is_empty())
                );
            }
        }
    }
}

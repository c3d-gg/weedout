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
                    matches!(stages.as_slice(), [("ViTMatte", Device::CpuFallback(reason))] if !reason.to_string().is_empty())
                );
            }
        }
    }
}

#[test]
fn invalid_alpha_trimap_keeps_the_previous_export_and_allows_cleanup() {
    let mut s = Session::open(RgbImage::new(32, 32)).unwrap();
    assert!(s.apply_mask(GrayImage::from_pixel(32, 32, Luma([128]))));
    let before = s.start_export().unwrap().pixels().clone();
    let mut worker = Matting::new("missing".into(), "missing".into());
    let done = s
        .start_refinement(Edge::AlphaMatting)
        .unwrap()
        .run(&mut worker, Mode::Auto, |_| {});
    assert!(
        s.complete_refinement(done)
            .unwrap_err()
            .contains("Decontaminate")
    );
    assert_eq!(s.revision(), 1);
    assert_eq!(s.start_export().unwrap().pixels(), &before);
    let done = s
        .start_refinement(Edge::Clean)
        .unwrap()
        .run(&mut worker, Mode::Auto, |_| {});
    s.complete_refinement(done).unwrap();
    assert_eq!(s.adjustments().1, "clean");
}

// Full RGBA output of the 6f0e3fa solver and foreground estimator, compressed
// by equal columns and the few differing pixels near the foreground corners.
fn reference(x: u32, y: u32) -> [u8; 4] {
    match (x, y) {
        (0..=8, _) => [0, 80, 255, 0],
        (9..=10, _) => [255, 79, 0, [31, 63][x as usize - 9]],
        (11..=15, _) => [254, 79, 0, [95, 128, 160, 192, 224][x as usize - 11]],
        (19 | 23, 5 | 11) | (25, 13) | (24, 15) => [255, 80, 0, 255],
        (19..=23, 5..=11) | (25..=27, 13..=15) => [255, 79, 0, 255],
        _ => [255, 79, 0, 254],
    }
}

#[test]
fn alpha_matting_matches_reference_and_reopens_offline() {
    let dir = tempfile::tempdir().unwrap();
    let library = weedout_application::Library::new(dir.path());
    let photo = RgbImage::from_fn(28, 16, |x, _| {
        let a = ((x as i32 - 8) * 32).clamp(0, 255) as u8;
        Rgb([a, 80, 255 - a])
    });
    let base = GrayImage::from_fn(28, 16, |x, _| {
        Luma([match x {
            0..=10 => 0,
            11..=13 => 128,
            _ => 255,
        }])
    });
    let mut s = library.import("edge.png", photo).unwrap();
    assert!(s.apply_mask(base.clone()));
    let mut worker = Matting::new(dir.path().join("missing.onnx"), dir.path().join("cuda"));
    let mut stages = vec![];
    let done =
        s.start_refinement(Edge::AlphaMatting)
            .unwrap()
            .run(&mut worker, Mode::Auto, |stage| stages.push(stage));
    s.complete_refinement(done).unwrap();
    assert_eq!(
        stages,
        [("Alpha Matting", Device::Cpu), ("Cleanup", Device::Cpu)]
    );
    assert_eq!(s.committed_edits().unwrap().0, &base);
    let path = dir.path().join("result.png");
    s.export_png(&path).unwrap();
    let png = image::open(path).unwrap().into_rgba8();
    assert_eq!(png.dimensions(), (28, 16));
    let mut errors = [Vec::new(), Vec::new(), Vec::new()];
    for (x, y, p) in png.enumerate_pixels() {
        let expected = reference(x, y);
        errors[0].push(p[3].abs_diff(expected[3]));
        if expected[3] == 0 {
            assert_eq!(p.0, expected);
        }
        for (i, bg) in [0u32, 255].into_iter().enumerate() {
            for c in 0..3 {
                let composite = |v: [u8; 4]| {
                    let a = u32::from(v[3]);
                    ((u32::from(v[c]) * a + bg * (255 - a) + 127) / 255) as u8
                };
                errors[i + 1].push(composite(p.0).abs_diff(composite(expected)));
            }
        }
    }
    for (diff, limit) in errors.iter().zip([2, 3, 3]) {
        let peak = *diff.iter().max().unwrap();
        let mean = diff.iter().map(|&n| f64::from(n)).sum::<f64>() / diff.len() as f64;
        println!("peak {peak}, MAE {mean}");
        assert!(peak <= limit && mean <= 0.1);
    }
    assert!(s.undo());
    assert_eq!(s.mask(), Some(&base));
    assert!(s.redo());
    let save = s.start_save().unwrap().write();
    s.complete_save(save);
    let mut reopened = library.reopen(&library.entries().unwrap()[0].id).unwrap();
    assert_eq!(reopened.start_export().unwrap().pixels(), &png);
    assert_eq!(reopened.adjustments().1, "alpha");
}

#[test]
fn offline_edges_keep_hidden_source_rgb_and_limit_opacity() {
    let photo = image::RgbaImage::from_fn(32, 16, |x, _| {
        let a = ((x as i32 - 8) * 32).clamp(0, 255) as u8;
        image::Rgba([
            a,
            80,
            255 - a,
            match x {
                12 => 0,
                13 => 51,
                _ => 255,
            },
        ])
    });
    let mut s = Session::open_image(photo.clone().into()).unwrap();
    assert!(
        s.apply_mask(GrayImage::from_fn(32, 16, |x, _| Luma([if x < 12 {
            0
        } else {
            255
        }])))
    );
    let mut worker = Matting::new("missing".into(), "missing".into());
    for edge in [Edge::AlphaMatting, Edge::Standard, Edge::Clean] {
        let done = s
            .start_refinement(edge)
            .unwrap()
            .run(&mut worker, Mode::Cpu, |_| {});
        s.complete_refinement(done).unwrap();
        let export = s.start_export().unwrap();
        assert_eq!(export.pixels()[(12, 8)], photo[(12, 8)]);
        assert_eq!(export.pixels()[(13, 8)][3], 51);
        assert_eq!(s.snapshot().unwrap().pixels().0[(12, 8)].0, [128, 80, 127]);
    }
}

#[test]
#[ignore = "requires local WEEDOUT_MATTE and CPU ONNX Runtime"]
fn all_edges_replay_the_same_rgba_after_adjustments_without_segmenter_weights() {
    let root = tempfile::tempdir().unwrap();
    let mut worker = Matting::new(
        std::env::var_os("WEEDOUT_MATTE").unwrap().into(),
        root.path().join("missing"),
    );
    let source = image::RgbaImage::from_fn(64, 32, |x, _| {
        let a = ((x as i32 - 28) * 32).clamp(0, 255) as u8;
        image::Rgba([
            a,
            80,
            255 - a,
            match x {
                32 => 0,
                33 => 51,
                _ => 255,
            },
        ])
    });
    let mut session = Session::open_image(source.clone().into()).unwrap();
    assert!(
        session.apply_mask(GrayImage::from_fn(64, 32, |x, _| Luma([if x < 32 {
            0
        } else {
            255
        }])))
    );
    session.preview_adjust(5, 1, 1);
    session.finish();
    session.begin(48.5, 16.5, 2., 1., false);
    session.finish();
    let mut expected = Vec::new();
    for cycle in 0..2 {
        for (i, edge) in [Edge::Standard, Edge::Clean, Edge::AlphaMatting, Edge::Matte]
            .into_iter()
            .enumerate()
        {
            let done = session
                .start_refinement(edge)
                .unwrap()
                .run(&mut worker, Mode::Cpu, |_| {});
            session.complete_refinement(done).unwrap();
            let stages = &session.last_run().unwrap().stages;
            assert!(stages[0].cached && stages[0].device.is_none());
            if i >= 2 {
                assert!(!stages[1].cached);
                assert_eq!(stages[1].device, Some(Device::Cpu));
                assert_eq!(stages[2].name, "Cleanup");
                assert_eq!(stages[2].cached, cycle == 1);
            }
            assert_eq!(session.adjustments().0, [5, 1, 1]);
            session.preview_adjust(-40, -2, 0);
            assert!(session.start_refinement(Edge::Standard).is_none());
            session.cancel();
            let path = root.path().join(format!("{cycle}-{i}.png"));
            session.export_png(&path).unwrap();
            let png = image::open(&path).unwrap().into_rgba8();
            assert_eq!(png.dimensions(), source.dimensions());
            assert_eq!(png[(48, 16)][3], 0);
            for (pixel, original) in png.pixels().zip(source.pixels()) {
                assert!(pixel[3] <= original[3]);
                if original[3] == 0 || edge == Edge::Standard {
                    assert_eq!(pixel.0[..3], original.0[..3]);
                }
            }
            if cycle == 0 {
                expected.push(png);
            } else {
                assert_eq!(png, expected[i]);
            }
        }
    }
    assert!(
        expected[0]
            .pixels()
            .zip(expected[1].pixels())
            .all(|(a, b)| a[3] == b[3])
    );
    assert_ne!(expected[0], expected[1]);
}

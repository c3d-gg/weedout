use image::RgbaImage;
use std::{env, fs, path::PathBuf, time::Instant};
use weedout_application::{
    Device, Edge, Library, Matting, Mode, Processor,
    SegmenterId::{General, Lite, Portrait},
    Session,
};

fn path(key: &str) -> PathBuf {
    env::var_os(key).expect(key).into()
}

#[test]
#[ignore = "requires independent references and pinned models, see scripts/parity"]
fn processing_matrix() {
    let root = path("WEEDOUT_REFERENCE");

    let output = path("WEEDOUT_OUTPUT");
    fs::create_dir(&output).unwrap();
    let (mode, device) = target();
    let (mut processor, mut matte) = workers(device);
    for model in [Portrait, Lite, General] {
        for name in ["headshot", "fine", "translucent"] {
            let case = format!("{name}-{model:?}");
            let photo = image::open(root.join(format!("{name}.png")))
                .unwrap()
                .into_rgba8();
            assert_eq!(photo.dimensions(), (901, 1281));
            fs::create_dir(output.join(&case)).unwrap();
            let library = Library::new(output.join(&case));
            let mut session = library.import(name, photo.clone()).unwrap();
            let job = session.start_processing(mode).unwrap().with_model(model);
            session
                .complete_processing(job.run(&mut processor, |_| {}))
                .unwrap();
            assert_eq!(session.last_device(), Some(device));
            assert_eq!(session.last_model(), Some(model));
            stages(&session, device, None);
            for (edge, label) in [
                (Edge::Standard, "Standard"),
                (Edge::Clean, "Decontaminate"),
                (Edge::AlphaMatting, "AlphaMatting"),
                (Edge::Matte, "VitMatte"),
            ] {
                println!("case {case} {label}");
                let job = session.start_refinement(edge).unwrap();
                session
                    .complete_refinement(job.run(&mut matte, mode, |_| {}))
                    .unwrap();
                stages(&session, device, Some(edge));
                let file = format!("{case}-{label}.png");
                let now = Instant::now();
                session.export_png(&output.join(&file)).unwrap();
                println!("export {:?}", now.elapsed());
                let actual = image::open(output.join(&file)).unwrap().into_rgba8();
                let reference = image::open(root.join(&file)).unwrap().into_rgba8();
                compare(&actual, &reference, &photo, edge);
            }
            let save = session.start_save().unwrap();
            session.complete_save(save.write());
            assert_eq!(session.save_error(), None);
            assert!(!session.needs_save());
        }
    }
}

fn target() -> (Mode, Device) {
    match env::var("WEEDOUT_DEVICE").unwrap().as_str() {
        "cuda" => (Mode::Auto, Device::Cuda),
        "cpu" => (Mode::Cpu, Device::Cpu),
        "fallback" => (
            Mode::Auto,
            Device::CpuFallback(if cfg!(all(windows, target_arch = "x86_64")) {
                "NVIDIA acceleration is not installed."
            } else {
                "This build has no GPU backend."
            }),
        ),
        _ => panic!("expected cpu, cuda or fallback"),
    }
}

fn stages(session: &Session, device: Device, edge: Option<Edge>) {
    let run = session.last_run().unwrap();
    let mut expected = vec![("Segmentation", device)];
    match edge {
        Some(Edge::AlphaMatting) => expected.push(("Alpha Matting", Device::Cpu)),
        Some(Edge::Matte) => expected.push(("ViTMatte", device)),
        _ => {}
    }
    if edge != Some(Edge::Standard) {
        expected.push(("Cleanup", Device::Cpu));
    }
    assert_eq!(run.stages.len(), expected.len());
    for (stage, (name, d)) in run.stages.iter().zip(expected) {
        assert_eq!((stage.name, stage.device), (name, Some(d)));
        if name == "Segmentation" {
            assert_eq!(stage.cached, edge.is_some());
            if stage.cached {
                assert!(stage.elapsed.is_zero());
            }
        }
        println!("{name} {d:?} cached={} {:?}", stage.cached, stage.elapsed);
    }
}

fn compare(actual: &RgbaImage, reference: &RgbaImage, photo: &RgbaImage, edge: Edge) {
    assert_eq!(actual.dimensions(), photo.dimensions());
    assert_eq!(actual.dimensions(), reference.dimensions());
    let mut peaks = [0u8; 3];
    let mut sums = [0u64; 3];
    let mut hidden = 0;
    for ((p, q), src) in actual.pixels().zip(reference.pixels()).zip(photo.pixels()) {
        assert!(p[3] <= src[3]);
        if p[3] == 0 {
            assert_eq!(&p.0[..3], &src.0[..3]);
            hidden += 1;
        }
        let mut record = |i: usize, delta: u8| {
            peaks[i] = peaks[i].max(delta);
            sums[i] += u64::from(delta);
        };
        record(0, p[3].abs_diff(q[3]));
        for c in 0..3 {
            for (index, bg) in [(1, 0u32), (2, 255)] {
                let blend = |v: &image::Rgba<u8>| {
                    let a = u32::from(v[3]);
                    ((u32::from(v[c]) * a + bg * (255 - a) + 127) / 255) as u8
                };
                record(index, blend(p).abs_diff(blend(q)));
            }
        }
    }
    let n = (photo.len() / 4) as f64;
    let means = [
        sums[0] as f64 / n,
        sums[1] as f64 / (3. * n),
        sums[2] as f64 / (3. * n),
    ];
    println!("hidden={hidden} peaks={peaks:?} means={means:?}");
    assert!(hidden > 0);
    if edge == Edge::AlphaMatting {
        assert!(peaks[0] <= 2 && peaks[1] <= 3 && peaks[2] <= 3 && means.iter().all(|&m| m <= 0.1));
    } else {
        assert!(actual == reference, "full-size RGBA mismatch");
    }
}

#[test]
#[ignore = "run in a fresh process with the matrix output but without models or runtime"]
fn saved_mattes_reopen_offline() {
    let output = path("WEEDOUT_OUTPUT");
    for key in ["WEEDOUT_MODEL_DIR", "WEEDOUT_CUDA_DIR", "ORT_DYLIB_PATH"] {
        assert!(!path(key).exists(), "{key} must point to a missing path");
    }
    let saved_device = match target().1 {
        Device::CpuFallback(_) => Device::CpuFallback("Reason unavailable for saved cutout."),
        device => device,
    };
    for model in [Portrait, Lite, General] {
        for name in ["headshot", "fine", "translucent"] {
            let case = format!("{name}-{model:?}");
            let library = Library::new(output.join(&case));
            let entries = library.entries().unwrap();
            assert_eq!(entries.len(), 1);
            let mut session = library.reopen(&entries[0].id).unwrap();
            assert_eq!(session.last_device(), Some(saved_device));
            assert_eq!(session.last_model(), Some(model));
            assert_eq!(session.adjustments().1, "matte");
            assert!(session.last_run().is_none());
            let expected = image::open(output.join(format!("{case}-VitMatte.png")))
                .unwrap()
                .into_rgba8();
            assert!(
                session.start_export().unwrap().pixels() == &expected,
                "reopened {case} differs"
            );
            println!("reopened {case} {saved_device:?}");
        }
    }
}

#[test]
#[ignore = "requires the pinned weights and synthetic headshot, see scripts/parity"]
fn repeat_switches_and_undo() {
    use std::collections::HashSet;
    let (mode, device) = target();
    let (mut processor, mut matte) = workers(device);
    let input = image::open(path("WEEDOUT_REFERENCE").join("headshot.png")).unwrap();
    let mut session = Session::open_image(input).unwrap();
    let mut history = Vec::new();
    for model in [Portrait, Lite, General].into_iter().cycle().take(6) {
        let job = session.start_processing(mode).unwrap().with_model(model);
        session
            .complete_processing(job.run(&mut processor, |_| {}))
            .unwrap();
        assert_eq!(session.last_device(), Some(device));
        history.push((model, "clean"));
        for (edge, label) in [
            (Edge::AlphaMatting, "alpha"),
            (Edge::Matte, "matte"),
            (Edge::Clean, "clean"),
        ] {
            let job = session.start_refinement(edge).unwrap();
            session
                .complete_refinement(job.run(&mut matte, mode, |_| {}))
                .unwrap();
            stages(&session, device, Some(edge));
            history.push((model, label));
        }
        println!("switch {} {model:?}", history.len() / 4);
    }
    // Count distinct RGB allocations exposed while walking still-live history.
    // Do not keep clones of the buffers alive for this measurement.
    let mut buffers = HashSet::new();
    for (i, &(model, edge)) in history.iter().rev().enumerate() {
        if i > 0 {
            assert!(session.undo());
        }
        assert_eq!(session.last_model(), Some(model));
        assert_eq!(session.last_device(), Some(device));
        assert_eq!(session.adjustments().1, edge);
        let rgb = session.foreground();
        if rgb.as_ptr() != session.photo().as_ptr() {
            buffers.insert(rgb.as_ptr());
        }
    }
    assert!(!session.can_undo());
    println!(
        "{} history states, {} distinct foregrounds, {} RGB bytes",
        history.len(),
        buffers.len(),
        buffers.len() * session.photo().len()
    );
    for &(model, edge) in history.iter().skip(1) {
        assert!(session.redo());
        assert_eq!(session.last_model(), Some(model));
        assert_eq!(session.adjustments().1, edge);
    }
    assert!(!session.can_redo());
}

fn workers(device: Device) -> (Processor, Matting) {
    let models = path("WEEDOUT_MODEL_DIR");
    let cuda = if matches!(device, Device::Cuda) {
        path("WEEDOUT_CUDA_DIR")
    } else {
        path("WEEDOUT_OUTPUT").join("missing")
    };
    let processor = Processor::catalog(
        models.join(Lite.filename()),
        models.join(General.filename()),
        models.join(Portrait.filename()),
        cuda.clone(),
    );
    let matte = Matting::new(models.join("vitmatte.onnx"), cuda);
    (processor, matte)
}

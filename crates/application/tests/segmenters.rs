#![cfg(all(windows, target_arch = "x86_64"))]
use std::{env, fs};
use weedout_application::{Device, Mode, Processor};

#[test]
#[ignore = "requires both pinned models, CPU runtime, synthetic input and Standard reference PNGs"]
fn standard_switches_at_full_resolution_and_rejects_replacement() {
    use weedout_application::{
        SegmenterId::{General, Lite},
        Session,
    };
    let path = |key| std::path::PathBuf::from(env::var_os(key).unwrap());
    let dir = tempfile::tempdir().unwrap();
    let lite = dir.path().join(Lite.filename());
    fs::copy(path("WEEDOUT_WEIGHTS"), &lite).unwrap();
    let mut worker = Processor::catalog(
        lite.clone(),
        path("WEEDOUT_GENERAL"),
        dir.path().join("portrait"),
        dir.path().join("missing"),
    );
    let mut doc = Session::open(image::open(path("WEEDOUT_INPUT")).unwrap().into_rgb8()).unwrap();
    for (id, expected) in [
        (Lite, "WEEDOUT_EXPECTED"),
        (General, "WEEDOUT_GENERAL_EXPECTED"),
        (Lite, "WEEDOUT_EXPECTED"),
    ] {
        let reference = image::open(path(expected)).unwrap().into_rgba8();
        for mode in [Mode::Cpu, Mode::Auto] {
            let job = doc.start_processing(mode).unwrap().with_model(id);
            doc.complete_processing(job.run(&mut worker, |_| {}))
                .unwrap();
            assert_eq!(
                doc.last_device(),
                Some(match mode {
                    Mode::Cpu => Device::Cpu,
                    Mode::Auto => Device::CpuFallback("NVIDIA acceleration is not installed."),
                })
            );
            let standard = doc
                .start_refinement(weedout_application::Edge::Standard)
                .unwrap()
                .run(
                    &mut weedout_application::Matting::new("missing".into(), "missing".into()),
                    Mode::Cpu,
                    |_| {},
                );
            doc.complete_refinement(standard).unwrap();
            assert_eq!(doc.start_export().unwrap().pixels(), &reference);
        }
    }
    fs::write(&lite, b"corrupt").unwrap();
    assert!(worker.preload_model(Lite, Mode::Cpu).is_err());
}

#[test]
#[ignore = "requires verified CUDA runtime, NVIDIA hardware, all pinned models and synthetic input"]
fn automatic_runs_all_models_with_cuda() {
    use weedout_application::{
        SegmenterId::{General, Lite},
        Session,
    };
    let path = |key| std::path::PathBuf::from(env::var_os(key).unwrap());
    let mut worker = Processor::catalog(
        path("WEEDOUT_WEIGHTS"),
        path("WEEDOUT_GENERAL"),
        path("WEEDOUT_PORTRAIT"),
        path("WEEDOUT_CUDA_DIR"),
    );
    let photo = image::open(path("WEEDOUT_INPUT")).unwrap().into_rgb8();
    let size = photo.dimensions();
    let mut doc = Session::open(photo).unwrap();
    for id in [General, Lite, weedout_application::SegmenterId::Portrait] {
        let job = doc.start_processing(Mode::Auto).unwrap().with_model(id);
        doc.complete_processing(job.run(&mut worker, |_| {}))
            .unwrap();
        assert_eq!(doc.last_device(), Some(Device::Cuda));
        assert_eq!(doc.last_model(), Some(id));
        assert_eq!(doc.mask().unwrap().dimensions(), size);
        assert!(doc.mask().unwrap().pixels().any(|p| p[0] != 0));
    }
}

#[test]
#[ignore = "requires isolated Portrait and Lite weights, CPU runtime and a synthetic headshot reference"]
fn portrait_only_then_switch_and_reject_corruption() {
    use weedout_application::{
        ProcessingError,
        SegmenterId::{Lite, Portrait},
        Session,
    };
    let path = |key| std::path::PathBuf::from(env::var_os(key).unwrap());
    let dir = tempfile::tempdir().unwrap();
    let lite = dir.path().join(Lite.filename());
    let portrait = dir.path().join(Portrait.filename());
    fs::copy(path("WEEDOUT_PORTRAIT"), &portrait).unwrap();
    let mut worker = Processor::catalog(
        lite.clone(),
        dir.path().join("missing"),
        portrait.clone(),
        dir.path().join("cuda"),
    );
    let mut doc = Session::open(image::open(path("WEEDOUT_INPUT")).unwrap().into_rgb8()).unwrap();
    let reference = image::open(path("WEEDOUT_PORTRAIT_EXPECTED"))
        .unwrap()
        .into_rgba8();
    for (mode, device) in [
        (Mode::Cpu, Device::Cpu),
        (
            Mode::Auto,
            Device::CpuFallback("NVIDIA acceleration is not installed."),
        ),
    ] {
        let job = doc.start_processing(mode).unwrap().with_model(Portrait);
        doc.complete_processing(job.run(&mut worker, |_| {}))
            .unwrap();
        assert_eq!(doc.last_model(), Some(Portrait));
        assert_eq!(doc.last_device(), Some(device));
        let standard = doc
            .start_refinement(weedout_application::Edge::Standard)
            .unwrap()
            .run(
                &mut weedout_application::Matting::new("missing".into(), "missing".into()),
                Mode::Cpu,
                |_| {},
            );
        doc.complete_refinement(standard).unwrap();
        assert_eq!(doc.start_export().unwrap().pixels(), &reference);
    }
    fs::copy(path("WEEDOUT_WEIGHTS"), &lite).unwrap();
    for id in [Lite, Portrait] {
        let job = doc.start_processing(Mode::Cpu).unwrap().with_model(id);
        doc.complete_processing(job.run(&mut worker, |_| {}))
            .unwrap();
        assert_eq!(doc.last_model(), Some(id));
    }
    fs::write(&portrait, b"corrupt").unwrap();
    let retry = doc
        .start_processing(Mode::Auto)
        .unwrap()
        .with_model(Portrait);
    assert_eq!(
        doc.complete_processing(retry.run(&mut worker, |_| {})),
        Err(ProcessingError::ModelUnavailable)
    );
    let standard = doc
        .start_refinement(weedout_application::Edge::Standard)
        .unwrap()
        .run(
            &mut weedout_application::Matting::new("missing".into(), "missing".into()),
            Mode::Cpu,
            |_| {},
        );
    doc.complete_refinement(standard).unwrap();
    assert_eq!(doc.start_export().unwrap().pixels(), &reference);
    let job = doc.start_processing(Mode::Cpu).unwrap().with_model(Lite);
    doc.complete_processing(job.run(&mut worker, |_| {}))
        .unwrap();
    assert_eq!(doc.last_model(), Some(Lite));
}

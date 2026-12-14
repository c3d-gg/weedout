use image::RgbImage;
use weedout_application::{Mode, ProcessingError, Processor, Session};

#[test]
fn missing_model_gives_private_install_guidance() {
    let dir = tempfile::tempdir().unwrap();
    let mut worker = Processor::new(dir.path().join("private.onnx"));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    let done = doc
        .start_processing(Mode::Cpu)
        .unwrap()
        .run(&mut worker, |_| {});
    assert_eq!(
        doc.complete_processing(done),
        Err(ProcessingError::ModelUnavailable)
    );
    assert!(
        ProcessingError::ModelUnavailable
            .to_string()
            .contains("Install BiRefNet General Lite")
    );
    assert!(doc.mask().is_none());
}

use image::{GrayImage, Luma};
use weedout_application::{CpuModel, Device, Stage};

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
fn automatic_fallback_is_visible_during_inference_and_after_success() {
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    for (mode, device) in [
        (
            Mode::Auto,
            Device::CpuFallback(weedout_application::FallbackCause::Unsupported),
        ),
        (Mode::Cpu, Device::Cpu),
    ] {
        let mut events = vec![];
        let done = doc.start_processing(mode).unwrap().run(&mut worker, |p| {
            events.push((p.stage, p.device));
        });
        doc.complete_processing(done).unwrap();
        assert_eq!(
            events,
            [
                (Stage::PreparingModel, device),
                (Stage::Segmenting, device),
                (Stage::Cleanup, Device::Cpu)
            ]
        );
        assert_eq!(doc.last_device(), Some(device));
        assert_eq!(doc.mask().unwrap().get_pixel(0, 0)[0], 255);
    }
}

#[test]
fn verified_session_survives_removal_of_the_weights_between_photos() {
    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("model");
    std::fs::write(&weights, b"fixture").unwrap();
    let source = weights.clone();
    let mut worker = Processor::with_loader(move || {
        if std::fs::read(&source).ok().as_deref() == Some(b"fixture") {
            Ok(Solid)
        } else {
            Err(ProcessingError::ModelUnavailable)
        }
    });
    for size in [8, 16] {
        let mut doc = Session::open(RgbImage::new(size, size)).unwrap();
        let done = doc
            .start_processing(Mode::Cpu)
            .unwrap()
            .run(&mut worker, |_| {});
        doc.complete_processing(done).unwrap();
        assert_eq!(doc.mask().unwrap().dimensions(), (size, size));
        if size == 8 {
            std::fs::remove_file(&weights).unwrap();
        }
    }
}

#[test]
fn failed_retry_keeps_the_cutout_editable_and_exportable_and_allows_recovery() {
    struct Once(bool);
    impl CpuModel for Once {
        fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError> {
            if self.0 {
                return Err(ProcessingError::Inference);
            }
            self.0 = true;
            Solid.segment(photo)
        }
    }
    let mut worker = Processor::with_loader(|| Ok(Once(false)));
    let mut doc = Session::open(RgbImage::new(16, 16)).unwrap();
    let mut process = |doc: &mut Session| {
        let done = doc
            .start_processing(Mode::Cpu)
            .unwrap()
            .run(&mut worker, |_| {});
        doc.complete_processing(done)
    };
    process(&mut doc).unwrap();
    assert_eq!(process(&mut doc), Err(ProcessingError::Inference));
    assert_eq!(doc.revision(), 1);
    doc.begin(5., 5., 3., 1., false);
    doc.finish();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("result.png");
    doc.export_png(&file).unwrap();
    let output = image::open(file).unwrap().into_rgba8();
    assert_eq!(output.get_pixel(5, 5)[3], 0);
    assert_eq!(output.get_pixel(15, 15)[3], 255);
    process(&mut doc).unwrap();
}

#[test]
fn changing_photos_discards_late_progress_and_results_even_at_identical_size() {
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    let old = doc.start_processing(Mode::Auto).unwrap();
    doc = Session::open(RgbImage::new(8, 8)).unwrap();
    let done = old.run(&mut worker, |event| assert!(!doc.accepts(&event)));
    assert_eq!(
        doc.complete_processing(done),
        Err(ProcessingError::Obsolete)
    );
    assert_eq!(doc.last_device(), None);
    assert!(doc.mask().is_none());
}

#[test]
fn only_the_latest_request_for_an_unchanged_revision_can_commit() {
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    let first = doc.start_processing(Mode::Auto).unwrap();
    let second = doc.start_processing(Mode::Cpu).unwrap();
    let done = second.run(&mut worker, |event| assert!(doc.accepts(&event)));
    doc.complete_processing(done).unwrap();
    let stale = first.run(&mut worker, |_| {});
    assert_eq!(
        doc.complete_processing(stale),
        Err(ProcessingError::Obsolete)
    );
    assert_eq!(doc.last_device(), Some(Device::Cpu));

    let retry = doc.start_processing(Mode::Auto).unwrap();
    doc.begin(4., 4., 2., 1., false);
    doc.finish();
    let late = retry.run(&mut worker, |_| {});
    assert_eq!(
        doc.complete_processing(late),
        Err(ProcessingError::Obsolete)
    );
    assert_eq!(doc.mask().unwrap().get_pixel(4, 4)[0], 0);
    assert_eq!(doc.revision(), 2);
}

#[test]
fn late_completion_cannot_interrupt_a_brush_gesture() {
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    doc.apply_mask(GrayImage::from_pixel(8, 8, Luma([255])));
    let job = doc.start_processing(Mode::Auto).unwrap();
    doc.begin(4., 4., 2., 1., false);
    assert!(doc.start_processing(Mode::Cpu).is_none());
    let done = job.run(&mut worker, |_| {});
    assert_eq!(
        doc.complete_processing(done),
        Err(ProcessingError::Obsolete)
    );
    assert_eq!(doc.last_device(), None);
    doc.finish();
    assert_eq!(doc.mask().unwrap().get_pixel(4, 4)[0], 0);
}
#[test]
fn failed_cuda_inference_retries_on_cpu_and_explains_why() {
    struct Broken;
    impl CpuModel for Broken {
        fn segment(&mut self, _: &RgbImage) -> Result<GrayImage, ProcessingError> {
            Err(ProcessingError::Inference)
        }
    }
    let mut worker = Processor::with_loader(|| Ok(Solid)).with_cuda_loader(|| Ok(Broken));
    assert_eq!(worker.preload(Mode::Auto), Ok(Device::Cuda));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    let mut events = vec![];
    let done = doc
        .start_processing(Mode::Auto)
        .unwrap()
        .run(&mut worker, |p| events.push((p.stage, p.device)));
    doc.complete_processing(done).unwrap();
    let fallback = Device::CpuFallback(weedout_application::FallbackCause::Inference);
    assert_eq!(
        events,
        [
            (Stage::PreparingModel, Device::TryingCuda),
            (Stage::Segmenting, Device::TryingCuda),
            (Stage::PreparingModel, fallback),
            (Stage::Segmenting, fallback),
            (Stage::Cleanup, Device::Cpu)
        ]
    );
    assert_eq!(doc.last_device(), Some(fallback));
}

#[test]
fn processing_and_export_reserve_the_result_until_completion_or_drop() {
    let mut session = Session::open(RgbImage::new(2, 2)).unwrap();
    assert!(session.apply_mask(GrayImage::new(2, 2)));
    let job = session.start_processing(Mode::Cpu).unwrap();
    assert!(session.start_export().is_err());
    drop(job);
    let export = session.start_export().unwrap();
    assert!(session.start_processing(Mode::Auto).is_none());
    drop(export);
    assert!(session.start_processing(Mode::Auto).is_some());
}

#[test]
fn switching_segmenters_evicts_old_sessions_and_reuses_the_current_one() {
    use weedout_application::SegmenterId::{General, Lite};
    let loads = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let record = loads.clone();
    let mut worker = Processor::with_model_loader(move |id| {
        record.lock().unwrap().push(id);
        Ok(Solid)
    });
    let mut doc = Session::open(RgbImage::new(12, 8)).unwrap();
    for id in [General, General, Lite, Lite, General] {
        let done = doc
            .start_processing(Mode::Cpu)
            .unwrap()
            .with_model(id)
            .run(&mut worker, |_| {});
        doc.complete_processing(done).unwrap();
        assert_eq!(doc.last_model(), Some(id));
    }
    assert_eq!(*loads.lock().unwrap(), [General, Lite, General]);
}

#[test]
fn switching_models_and_devices_releases_previous_sessions_and_reuses_general_preload() {
    use std::sync::{Arc, Mutex};
    use weedout_application::SegmenterId::{self, General, Lite};
    type Events = Arc<Mutex<Vec<(&'static str, SegmenterId, Device)>>>;
    struct Tracked(Events, SegmenterId, Device);
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.lock().unwrap().push(("drop", self.1, self.2));
        }
    }
    impl CpuModel for Tracked {
        fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError> {
            self.0.lock().unwrap().push(("run", self.1, self.2));
            Solid.segment(photo)
        }
    }
    let events = Events::default();
    let loader = |device| {
        let log = events.clone();
        move |id| {
            log.lock().unwrap().push(("load", id, device));
            Tracked(log.clone(), id, device)
        }
    };
    let cpu = loader(Device::Cpu);
    let cuda = loader(Device::Cuda);
    let mut worker = Processor::with_model_loader(move |id| Ok(cpu(id)))
        .with_cuda_model_loader(move |id| Ok(cuda(id)));
    assert_eq!(worker.preload_model(General, Mode::Auto), Ok(Device::Cuda));
    let mut doc = Session::open(RgbImage::new(12, 8)).unwrap();
    let job = doc
        .start_processing(Mode::Auto)
        .unwrap()
        .with_model(General);
    let mut progress = Vec::new();
    doc.complete_processing(job.run(&mut worker, |event| {
        progress.push((event.stage, event.device))
    }))
    .unwrap();
    assert_eq!(
        progress,
        [
            (Stage::PreparingModel, Device::TryingCuda),
            (Stage::Segmenting, Device::TryingCuda),
            (Stage::Segmenting, Device::Cuda),
            (Stage::Cleanup, Device::Cpu),
        ]
    );
    assert_eq!(doc.last_device(), Some(Device::Cuda));
    assert_eq!(worker.preload_model(Lite, Mode::Auto), Ok(Device::Cuda));
    assert_eq!(worker.preload_model(Lite, Mode::Cpu), Ok(Device::Cpu));
    assert_eq!(worker.preload_model(General, Mode::Cpu), Ok(Device::Cpu));
    assert_eq!(worker.preload_model(General, Mode::Auto), Ok(Device::Cuda));
    assert_eq!(
        *events.lock().unwrap(),
        [
            ("load", General, Device::Cuda),
            ("run", General, Device::Cuda),
            ("drop", General, Device::Cuda),
            ("load", Lite, Device::Cuda),
            ("drop", Lite, Device::Cuda),
            ("load", Lite, Device::Cpu),
            ("drop", Lite, Device::Cpu),
            ("load", General, Device::Cpu),
            // Only a successful CUDA load can displace the warm fallback.
            ("load", General, Device::Cuda),
            ("drop", General, Device::Cpu),
        ]
    );
}

#[test]
fn general_preload_reuses_warm_cpu_when_cuda_loading_fails() {
    use weedout_application::SegmenterId::General;
    let mut cold = true;
    let mut worker = Processor::with_model_loader(move |id| {
        assert_eq!(id, General);
        assert!(cold, "reloaded a warm CPU session");
        cold = false;
        Ok(Solid)
    })
    .with_cuda_model_loader(|id| {
        assert_eq!(id, General);
        Err::<Solid, _>(weedout_application::FallbackCause::Missing)
    });
    assert_eq!(worker.preload_model(General, Mode::Cpu), Ok(Device::Cpu));
    let fallback = Device::CpuFallback(weedout_application::FallbackCause::Missing);
    assert_eq!(worker.preload_model(General, Mode::Auto), Ok(fallback));
    let mut doc = Session::open(RgbImage::new(12, 8)).unwrap();
    let job = doc
        .start_processing(Mode::Auto)
        .unwrap()
        .with_model(General);
    doc.complete_processing(job.run(&mut worker, |_| {}))
        .unwrap();
    assert_eq!(doc.last_device(), Some(fallback));
    assert_eq!(doc.last_model(), Some(General));
}

#[test]
fn failed_general_switch_preserves_edited_lite_pixels_and_device() {
    use weedout_application::SegmenterId::{General, Lite};
    let mut worker = Processor::with_model_loader(|id| match id {
        Lite => Ok(Solid),
        _ => Err(ProcessingError::ModelUnavailable),
    })
    .with_cuda_model_loader(|id| match id {
        Lite => Ok(Solid),
        _ => Err(weedout_application::FallbackCause::Missing),
    });
    let mut doc = Session::open(RgbImage::new(16, 16)).unwrap();
    let first = doc.start_processing(Mode::Auto).unwrap().with_model(Lite);
    doc.complete_processing(first.run(&mut worker, |_| {}))
        .unwrap();
    doc.begin(4., 4., 2., 1., false);
    doc.finish();
    let before = doc.start_export().unwrap().pixels().clone();
    let revision = doc.revision();
    let retry = doc
        .start_processing(Mode::Auto)
        .unwrap()
        .with_model(General);
    assert_eq!(
        doc.complete_processing(
            retry.run(&mut worker, |event| assert_ne!(event.device, Device::Cuda))
        ),
        Err(ProcessingError::ModelUnavailable)
    );
    assert_eq!(doc.last_device(), Some(Device::Cuda));
    assert_eq!(doc.last_model(), Some(Lite));
    assert_eq!(doc.revision(), revision);
    assert_eq!(doc.start_export().unwrap().pixels(), &before);
    doc.begin(12., 12., 2., 1., false);
    doc.finish();
    let export = doc.start_export().unwrap();
    for x in [4, 12] {
        assert_eq!(export.pixels().get_pixel(x, x)[3], 0);
    }
    assert_eq!(export.pixels().get_pixel(0, 0)[3], 255);
}

#[test]
fn undo_and_branch_restore_the_model_and_device_even_for_identical_masks() {
    use weedout_application::SegmenterId::{General, Lite};
    let mut worker = Processor::with_model_loader(|_| Ok(Solid));
    let mut doc = Session::open(RgbImage::new(8, 8)).unwrap();
    for (id, mode) in [(Lite, Mode::Auto), (General, Mode::Cpu)] {
        let done = doc
            .start_processing(mode)
            .unwrap()
            .with_model(id)
            .run(&mut worker, |_| {});
        doc.complete_processing(done).unwrap();
    }
    assert!(doc.undo());
    assert_eq!(doc.last_model(), Some(Lite));
    assert!(matches!(doc.last_device(), Some(Device::CpuFallback(_))));
    assert!(doc.redo());
    assert_eq!(doc.last_model(), Some(General));
    assert_eq!(doc.last_device(), Some(Device::Cpu));
    assert!(doc.undo());
    assert!(doc.apply_mask(GrayImage::new(8, 8)));
    assert_eq!(doc.last_model(), None);
    assert!(!doc.can_redo());
    assert!(doc.undo());
    assert_eq!(doc.last_model(), Some(Lite));
}

#[test]
fn automatic_cleanup_is_the_unedited_baseline_even_after_reopen_and_switch() {
    use weedout_application::{Edge, Library, Matting};
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::new(dir.path());
    let mut s = lib.import("edge.png", RgbImage::new(8, 8)).unwrap();
    let mut worker = Processor::with_loader(|| Ok(Solid));
    let mut matte = Matting::new("missing".into(), "missing".into());
    for pass in 0..2 {
        let done = s
            .start_processing(Mode::Cpu)
            .unwrap()
            .run(&mut worker, |_| {});
        s.complete_processing(done).unwrap();
        assert_eq!(s.adjustments().1, "clean");
        assert!(!s.has_corrections());
        if pass == 0 {
            assert!(!s.can_undo());
            let save = s.start_save().unwrap().write();
            s.complete_save(save);
            s = lib.reopen(&lib.entries().unwrap()[0].id).unwrap();
            assert!(!s.has_corrections());
            let done =
                s.start_refinement(Edge::Standard)
                    .unwrap()
                    .run(&mut matte, Mode::Cpu, |_| {});
            s.complete_refinement(done).unwrap();
            assert!(s.has_corrections());
        }
    }
    assert!(s.undo());
    assert_eq!(s.adjustments().1, "standard");
    assert!(s.has_corrections());
    assert!(s.undo());
    assert_eq!(s.adjustments().1, "clean");
    assert!(!s.has_corrections());
}

#[test]
fn edge_runs_report_only_work_done_and_replay_without_another_segmentation() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use weedout_application::{Edge, Matting};
    struct Count(Arc<AtomicUsize>);
    impl CpuModel for Count {
        fn segment(&mut self, _: &RgbImage) -> Result<GrayImage, ProcessingError> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Ok(GrayImage::from_raw(3, 1, vec![0, 128, 255]).unwrap())
        }
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut worker = Processor::with_loader(move || Ok(Count(count.clone())));
    let mut matte = Matting::new("missing".into(), "missing".into());
    let photo = RgbImage::from_raw(3, 1, vec![0, 0, 255, 128, 0, 127, 255, 0, 0]).unwrap();
    let mut s = Session::open(photo).unwrap();
    let done = s
        .start_processing(Mode::Auto)
        .unwrap()
        .run(&mut worker, |_| {});
    s.complete_processing(done).unwrap();
    let first = s.last_run().unwrap().clone();
    assert_eq!(first.stages.len(), 2);
    assert_eq!(first.stages[0].device, s.last_device());
    assert!(!first.stages[0].cached);
    assert!(!first.stages[1].cached);
    assert_eq!(first.stages[1].device, Some(Device::Cpu));
    assert!(first.elapsed >= first.stages.iter().map(|s| s.elapsed).sum());
    let cleaned = s.start_export().unwrap().pixels().clone();
    assert!(cleaned[(1, 0)][0] > 128);
    for _ in 0..3 {
        for edge in [Edge::Standard, Edge::Clean] {
            let done = s
                .start_refinement(edge)
                .unwrap()
                .run(&mut matte, Mode::Cpu, |_| {});
            s.complete_refinement(done).unwrap();
            let run = s.last_run().unwrap();
            assert!(run.stages.iter().all(|stage| stage.cached));
            assert_eq!(run.stages[0].device, first.stages[0].device);
            if edge == Edge::Standard {
                assert_eq!(run.stages.len(), 1);
                assert_eq!(
                    s.start_export().unwrap().pixels().as_raw(),
                    &[0, 0, 255, 0, 128, 0, 127, 128, 255, 0, 0, 255]
                );
            } else {
                assert_eq!(run.stages.len(), 2);
                assert_eq!(s.start_export().unwrap().pixels(), &cleaned);
            }
        }
    }
    assert!(s.undo());
    assert_eq!(s.last_run().unwrap().stages.len(), 1);
    assert_eq!(calls.load(Ordering::Relaxed), 1);
}

#[test]
fn staged_edge_choice_is_part_of_one_undoable_run() {
    use weedout_application::{Edge, Matting};
    let dir = tempfile::tempdir().unwrap();
    let mut matte = Matting::new(dir.path().join("missing.onnx"), dir.path().into());
    struct Split;
    impl CpuModel for Split {
        fn segment(&mut self, _: &RgbImage) -> Result<GrayImage, ProcessingError> {
            Ok(GrayImage::from_fn(128, 64, |x, _| {
                Luma([if x < 64 { 255 } else { 0 }])
            }))
        }
    }
    let mut worker = Processor::with_loader(|| Ok(Split));
    let mut doc = Session::open(RgbImage::new(128, 64)).unwrap();
    doc.apply_mask(GrayImage::new(128, 64));
    for edge in [Edge::Standard, Edge::AlphaMatting] {
        let done = doc.start_processing(Mode::Cpu).unwrap().run_with_edge(
            &mut worker,
            edge,
            &mut matte,
            |_| {},
        );
        let staged = doc.processing_snapshot(&done).unwrap();
        assert_eq!(doc.mask().unwrap().as_raw()[0], 0);
        doc.complete_processing(done).unwrap();
        assert_eq!(
            doc.adjustments().1,
            if edge == Edge::Standard {
                "standard"
            } else {
                "alpha"
            }
        );
        assert_eq!(staged.pixels(), doc.snapshot().unwrap().pixels());
        assert!(!doc.has_corrections());
        assert!(doc.undo());
        assert_eq!(doc.mask().unwrap().as_raw()[0], 0);
    }
}

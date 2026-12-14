use std::{env, fs, path::PathBuf};
use weedout_application::{Device, Mode, Processor, Session};

#[test]
#[ignore = "requires the pinned wheels, NVIDIA hardware, Lite weights and reference inputs"]
fn automatic_cuda_reuses_preloaded_session() {
    let path = |key| PathBuf::from(env::var_os(key).expect(key));
    // Windows keeps loaded DLLs locked until this process exits.
    let output = path("WEEDOUT_OUTPUT");
    let dir = tempfile::tempdir_in(output.parent().unwrap()).unwrap();
    let wheels = path("WEEDOUT_WHEELS");
    weedout_acceleration::install(
        dir.path(),
        true,
        |url| fs::File::open(wheels.join(url.rsplit('/').next().unwrap())),
        |_| true,
    )
    .unwrap();
    let weights = dir.path().join("model.onnx");
    fs::copy(path("WEEDOUT_WEIGHTS"), &weights).unwrap();
    let mut worker = Processor::accelerated(weights.clone(), dir.path().to_owned());
    assert_eq!(worker.preload(Mode::Auto), Ok(Device::Cuda));
    fs::remove_file(weights).unwrap();
    fs::create_dir(&output).unwrap();
    for name in ["small.png", "large.png", "fine.png", "translucent.png"] {
        let file = path("WEEDOUT_INPUTS").join(name);
        let mut doc = Session::open(weedout_processing::decode(&file).unwrap()).unwrap();
        let done = doc
            .start_processing(Mode::Auto)
            .unwrap()
            .run(&mut worker, |event| {
                assert!(matches!(
                    (event.stage, event.device),
                    (weedout_application::Stage::Cleanup, Device::Cpu)
                        | (_, Device::TryingCuda | Device::Cuda)
                ))
            });
        doc.complete_processing(done).unwrap();
        assert_eq!(doc.last_device(), Some(Device::Cuda));
        doc.export_png(&output.join(name)).unwrap();
    }
}

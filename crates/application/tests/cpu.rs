#![cfg(all(windows, target_arch = "x86_64"))]
use std::{env, fs};
use weedout_application::{Device, Mode, Processor};

#[test]
#[ignore = "requires CPU ONNX Runtime and verified Lite weights"]
fn cpu_only_and_automatic_share_a_session_without_nvidia() {
    let dir = tempfile::tempdir().unwrap();
    let weights = dir.path().join("model.onnx");
    fs::copy(env::var_os("WEEDOUT_WEIGHTS").unwrap(), &weights).unwrap();
    let mut worker = Processor::accelerated(weights.clone(), dir.path().join("missing"));
    assert_eq!(worker.preload(Mode::Cpu), Ok(Device::Cpu));
    fs::remove_file(weights).unwrap();
    assert_eq!(
        worker.preload(Mode::Auto),
        Ok(Device::CpuFallback(
            weedout_application::FallbackCause::Missing
        ))
    );
}

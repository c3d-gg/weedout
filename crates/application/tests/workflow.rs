//! Opt-in release measurement. See docs/release/verification.md#performance for fixture and timing boundaries.
use image::{ImageFormat, RgbaImage};
use std::{env, path::PathBuf, time::Instant};
use weedout_application::{Device, Edge, Matting, Mode, Processor, SegmenterId, Session};

fn path(key: &str) -> PathBuf {
    env::var_os(key).expect(key).into()
}

fn check_png(bytes: &[u8], expected: &RgbaImage) {
    let decoded = image::load_from_memory_with_format(bytes, ImageFormat::Png).unwrap();
    let actual = decoded.as_rgba8().expect("expected RGBA8");
    assert_eq!(actual.dimensions(), expected.dimensions());
    assert!(actual == expected, "full-size RGBA mismatch");
}

#[test]
#[ignore = "requires isolated Lite runtime, synthetic inputs and device-specific reference exports"]
fn warm_cutouts_and_redone_erase_match_reference() {
    let (mode, device) = match env::var("WEEDOUT_DEVICE").as_deref() {
        Ok("cpu") => (Mode::Cpu, Device::Cpu),
        Ok("cuda") => (Mode::Auto, Device::Cuda),
        _ => panic!("set WEEDOUT_DEVICE to cpu or cuda"),
    };
    let mut worker = Processor::accelerated(path("WEEDOUT_WEIGHTS"), path("WEEDOUT_CUDA_DIR"));
    let mut matte = Matting::new(
        path("WEEDOUT_WEIGHTS").with_file_name("vitmatte.onnx"),
        path("WEEDOUT_CUDA_DIR"),
    );
    let inputs = path("WEEDOUT_INPUTS");
    let reference = path("WEEDOUT_REFERENCE");
    let mut process = |name: &str| {
        let photo = weedout_processing::decode(&inputs.join(name)).unwrap();
        let mut session = Session::open(photo).unwrap();
        let start = Instant::now();
        let job = session
            .start_processing(mode)
            .unwrap()
            .with_model(SegmenterId::Lite);
        let result = job.run(&mut worker, |_| {});
        session.complete_processing(result).unwrap();
        let elapsed = start.elapsed();
        assert_eq!(session.last_device(), Some(device));
        // Processing defaults to Clean. The reference uses the original segmentation.
        let standard = session.start_refinement(Edge::Standard).unwrap();
        session
            .complete_refinement(standard.run(&mut matte, mode, |_| {}))
            .unwrap();
        assert_eq!(session.adjustments().1, "standard");
        (session, elapsed)
    };
    let (_, prime) = process("small.png");
    println!("{device:?} prime {prime:?}");
    for name in ["small.png", "large.png", "fine.png", "translucent.png"] {
        let (mut session, warm) = process(name);
        let start = Instant::now();
        let mut png = Vec::new();
        let export = session.start_export().unwrap();
        export.encode_png(&mut png).unwrap();
        let elapsed = start.elapsed();
        drop(export);
        println!("{name} warm with cleanup {warm:?} Standard export {elapsed:?}");
        let mut expected = image::open(reference.join(name)).unwrap().into_rgba8();
        assert_eq!(expected.dimensions(), session.photo().dimensions());
        check_png(&png, &expected);
        if name == "large.png" {
            assert_eq!(expected.dimensions(), (4096, 3072));
            assert!(expected.get_pixel(2048, 1536)[3] > 0);
            session.begin(2048., 1536., 20., 1., false);
            session.finish();
            assert!(session.undo());
            assert!(session.start_export().unwrap().pixels() == &expected);
            assert!(session.redo());
            // Pixel centers in doubled coordinates, independent of brush rasterization.
            for y in 1516..1556 {
                for x in 2028..2068 {
                    let dx = 2 * x as i32 + 1 - 4096;
                    let dy = 2 * y as i32 + 1 - 3072;
                    if dx * dx + dy * dy <= 40 * 40 {
                        expected.get_pixel_mut(x, y)[3] = 0;
                    }
                }
            }
            let dir = tempfile::tempdir().unwrap();
            let file = dir.path().join("edited.png");
            session.export_png(&file).unwrap();
            check_png(&std::fs::read(file).unwrap(), &expected);
        }
    }
}

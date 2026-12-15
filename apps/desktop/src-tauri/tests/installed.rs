use image::{ImageFormat, Rgb, RgbImage};
use std::{io::Cursor, path::PathBuf};
use weedout::{PackageFormat, Workspace};
use weedout_application::{Device, Library, Mode, Processor, Stage};

#[test]
#[ignore = "run beside a packaged application"]
fn identifies_this_copy_outside_its_directory() {
    let expected = match std::env::var("WEEDOUT_SMOKE_FORMAT").unwrap().as_str() {
        "zip" => PackageFormat::Zip,
        "tar.gz" => PackageFormat::TarGz,
        "setup" => PackageFormat::Setup,
        "deb" => PackageFormat::Deb,
        other => panic!("unexpected format {other}"),
    };
    assert_eq!(PackageFormat::current(), Some(expected));
}

#[test]
#[ignore = "run beside the installed CPU runtime with verified smoke weights"]
fn offline_cutout_edit_export_and_reopen() {
    assert!(std::env::var_os("ORT_DYLIB_PATH").is_none());
    let model = PathBuf::from(std::env::var_os("WEEDOUT_SMOKE_MODEL").unwrap());
    let dir = PathBuf::from(std::env::var_os("WEEDOUT_SMOKE_PROFILE").unwrap());
    let library = Library::new(&dir);
    let mut png = Cursor::new(Vec::new());
    RgbImage::from_fn(96, 64, |x, y| {
        if (24..72).contains(&x) && (8..56).contains(&y) {
            Rgb([0, 0, 128])
        } else {
            Rgb([255, 160, 0])
        }
    })
    .write_to(&mut png, ImageFormat::Png)
    .unwrap();
    let mut app = Workspace::default();
    app.import(1, png.get_ref(), None, false).unwrap();
    assert_eq!(app.status().0, "private");
    let mut processor = Processor::accelerated(model, dir.join("absent"));
    let mut fallback = false;
    let result = app.start(1, Mode::Auto).unwrap().run(&mut processor, |p| {
        if let (Stage::Segmenting, Device::CpuFallback(reason)) = (p.stage, p.device) {
            println!("CPU fallback: {reason}");
            fallback = !reason.to_string().is_empty();
        }
    });
    app.finish(result).unwrap();
    assert!(fallback);
    let result = app.start(1, Mode::Cpu).unwrap().run(&mut processor, |_| {});
    app.finish(result).unwrap();
    app.edit(1, "erase", [12, 100], &[[48., 32.]]).unwrap();
    app.edit(1, "undo", [1, 100], &[]).unwrap();
    app.edit(1, "restore", [12, 100], &[[12., 12.]]).unwrap();
    app.edit(1, "erase", [12, 100], &[[48., 32.]]).unwrap();
    assert!(library.entries().unwrap().is_empty());
    app.save_to_library(1, &library, "square.png").unwrap();
    while let Some(save) = app.next_save() {
        app.saved(save.write());
        assert_ne!(app.status().0, "failed");
    }
    app.can_leave(false).unwrap();
    let path = dir.join("result.png");
    let done = app.start_export(1).unwrap().write(&path);
    app.finish_export(done).unwrap();
    let exported = image::open(path).unwrap().into_rgba8();
    assert_eq!(exported.dimensions(), (96, 64));
    assert_eq!(exported[(12, 12)][3], 255);
    assert_eq!(exported[(48, 32)][3], 0);
    drop(app);
    drop(processor);
    let mut fresh = Workspace::default();
    fresh
        .reopen(2, &library, &library.entries().unwrap()[0].id, false)
        .unwrap();
    assert_eq!(fresh.start_export(2).unwrap().pixels(), &exported);
}

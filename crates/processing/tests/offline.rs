use weedout_processing::CpuSegmenter;

#[test]
fn missing_weights_explain_what_to_install() {
    let dir = tempfile::tempdir().unwrap();
    let error = CpuSegmenter::load(&dir.path().join("missing.onnx"))
        .err()
        .unwrap();
    assert!(
        error.to_string().contains("Install BiRefNet General Lite"),
        "{error}"
    );
}

#[test]
fn corrupt_weights_require_replacement_before_runtime_loading() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("birefnet-general-lite.onnx");
    std::fs::write(&path, b"broken").unwrap();
    let error = CpuSegmenter::load(&path).err().unwrap();
    assert!(error.to_string().contains("Reinstall"), "{error}");
}

#[test]
fn invalid_photo_explains_supported_formats() {
    let error = weedout_processing::decode(std::path::Path::new("Cargo.toml")).unwrap_err();
    assert!(error.to_string().contains("JPEG, PNG or WebP"), "{error}");
}

#[test]
#[ignore = "requires CPU ONNX Runtime, verified Lite weights, a photo and a reference PNG"]
fn standard_cpu_cutout_matches_reference_alpha() {
    let path = |key| std::path::PathBuf::from(std::env::var_os(key).expect(key));
    let mut cpu = CpuSegmenter::load(&path("WEEDOUT_WEIGHTS")).unwrap();
    let photo = weedout_processing::decode(&path("WEEDOUT_INPUT")).unwrap();
    let expected = image::open(path("WEEDOUT_EXPECTED")).unwrap().into_rgba8();
    let mask = cpu.segment(&photo).unwrap();
    assert_eq!(mask.dimensions(), photo.dimensions());
    assert_eq!(mask.dimensions(), expected.dimensions());
    assert!(
        mask.as_raw()
            .iter()
            .copied()
            .eq(expected.pixels().map(|p| p[3]))
    );
}

#[test]
fn alpha_matting_rejects_over_a_million_unknowns_before_matrix_allocation() {
    let photo = image::RgbImage::new(1024, 1024);
    let mask = image::GrayImage::from_pixel(1024, 1024, image::Luma([128]));
    let error = weedout_processing::alpha_matte(&photo, &mask).unwrap_err();
    assert!(
        error.contains("1,000,000") && error.contains("Decontaminate"),
        "{error}"
    );
}

#[test]
fn general_rejects_invalid_weights_before_loading_runtime() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.onnx");
    std::fs::write(&path, b"damaged").unwrap();
    let error = CpuSegmenter::load_model(weedout_processing::SegmenterId::General, &path)
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "Invalid weights. Reinstall BiRefNet General."
    );
}

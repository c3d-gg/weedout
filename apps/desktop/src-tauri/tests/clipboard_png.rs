#![cfg(target_os = "linux")]

#[test]
fn clipboard_refusal_allows_retry_with_the_same_full_size_alpha() {
    let pixels = image::RgbaImage::from_fn(3072, 2, |x, _| {
        image::Rgba([20, 40, 60, if x == 0 { 0 } else { 128 }])
    });
    assert!(
        weedout::copy_png(&pixels, |_| false)
            .unwrap_err()
            .contains("PNG")
    );
    weedout::copy_png(&pixels, |png| {
        let rgba = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .unwrap()
            .into_rgba8();
        assert_eq!(rgba.dimensions(), (3072, 2));
        assert_eq!(rgba[(0, 0)].0, [20, 40, 60, 0]);
        assert_eq!(rgba[(3071, 1)].0, [20, 40, 60, 128]);
        true
    })
    .unwrap();
}

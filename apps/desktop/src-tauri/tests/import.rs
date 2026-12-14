use image::ImageFormat;
use std::io::Cursor;
use weedout::Workspace;

#[test]
fn rotated_jpeg_opens_full_size_with_a_bounded_upright_preview() {
    let mut jpeg = Cursor::new(Vec::new());
    // The red left half must become the top, ruling out a counterclockwise turn.
    image::RgbImage::from_fn(3072, 768, |x, _| {
        image::Rgb(if x < 1536 { [255, 0, 0] } else { [0, 0, 255] })
    })
    .write_to(&mut jpeg, ImageFormat::Jpeg)
    .unwrap();
    // EXIF orientation 6 (90 degrees clockwise).
    let mut bytes = jpeg.into_inner();
    bytes.splice(
        2..2,
        *b"\xff\xe1\x00\x22Exif\0\0II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0",
    );
    let mut workspace = Workspace::default();
    let preview = workspace.open(1, &bytes).unwrap();
    let photo = workspace.active().unwrap().photo();
    let preview = image::load_from_memory_with_format(&preview, ImageFormat::Png)
        .unwrap()
        .to_rgb8();
    assert_eq!(photo.dimensions(), (768, 3072));
    assert_eq!(preview.dimensions(), (384, 1536));
    for image in [photo, &preview] {
        assert!(image[(10, 10)][0] > 240);
        assert!(image[(10, image.height() - 10)][2] > 240);
    }
}

#[test]
fn transparent_inputs_keep_preview_alpha_and_survive_invalid_replacements() {
    let mut workspace = Workspace::default();
    for format in [ImageFormat::Png, ImageFormat::WebP] {
        let mut file = Cursor::new(Vec::new());
        let photo = image::RgbaImage::from_pixel(3, 2, image::Rgba([14, 27, 42, 90]));
        photo.write_to(&mut file, format).unwrap();
        let preview = workspace.import(1, file.get_ref(), None, true).unwrap();
        assert_eq!(image::load_from_memory(&preview).unwrap().to_rgba8(), photo);
        for invalid in [&[][..], b"GIF89a", &file.get_ref()[..12]] {
            assert!(workspace.import(1, invalid, None, true).is_err());
            assert_eq!(
                workspace.active().unwrap().photo().get_pixel(2, 1).0,
                [14, 27, 42]
            );
        }
    }
}

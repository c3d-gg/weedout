/// Encode on the export worker before offering the PNG to the desktop clipboard.
pub fn copy_png(
    pixels: &image::RgbaImage,
    offer: impl FnOnce(Vec<u8>) -> bool,
) -> Result<(), &'static str> {
    const FAILED: &str = "Couldn’t copy. Retry when the clipboard is available or choose Save PNG.";
    let mut png = std::io::Cursor::new(Vec::new());
    pixels
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|_| FAILED)?;
    if !offer(png.into_inner()) {
        return Err(FAILED);
    }
    Ok(())
}

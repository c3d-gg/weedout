use anyhow::{Context, Result, ensure};
use image::{Rgba, RgbaImage};
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::PathBuf,
};
use weedout_processing::{CpuSegmenter, decode};

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1).map(PathBuf::from);
    let weights = args.next().context("Provide the Lite ONNX file.")?;
    let out = args.next().context("Provide a new output directory.")?;
    ensure!(args.len() > 0, "Provide at least one photo.");
    eprintln!("CPU only — verifying BiRefNet General Lite");
    let mut cpu = CpuSegmenter::load(&weights)?;
    fs::create_dir(&out).context("Choose a new output directory in an existing folder.")?;
    for (i, path) in args.enumerate() {
        let photo = decode(&path)?;
        let (w, h) = photo.dimensions();
        eprintln!("CPU only — processing photo {} ({w} × {h})", i + 1);
        let mask = cpu.segment(&photo)?;
        let rgba = RgbaImage::from_fn(w, h, |x, y| {
            let [r, g, b] = photo[(x, y)].0;
            Rgba([r, g, b, mask[(x, y)][0]])
        });
        let name = path.file_name().context("Missing input filename.")?;
        let file = fs::File::create_new(out.join(name).with_extension("png"))
            .context("Cannot create PNG. Check permissions and use distinct photo names.")?;
        let mut writer = BufWriter::new(file);
        rgba.write_to(&mut writer, image::ImageFormat::Png)?;
        writer.flush()?;
    }
    Ok(())
}

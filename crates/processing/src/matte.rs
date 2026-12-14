use super::{AREA, SIDE, Segmenter, resample, weights};
use anyhow::{Result, ensure};
use image::{GrayImage, RgbImage};
use ort::value::TensorRef;
use std::path::Path;

pub struct Matte(Segmenter);

impl Matte {
    fn verified(path: &Path) -> Result<Vec<u8>> {
        weights(
            path,
            114_423_212,
            "d232841ac9d9657df3e62f6c92ed425ee25df18d337245cd8b903fc1ba183631",
            "ViTMatte",
        )
    }

    pub fn load(path: &Path) -> Result<Self> {
        Segmenter::cpu_bytes(Self::verified(path)?).map(Self)
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    pub fn cuda(path: &Path, dir: &Path) -> Result<Self, crate::FallbackCause> {
        Segmenter::cuda_bytes(|| Self::verified(path), dir).map(Self)
    }

    pub fn predict(&mut self, photo: &RgbImage, mask: &GrayImage) -> Result<GrayImage> {
        ensure!(
            !photo.is_empty() && photo.dimensions() == mask.dimensions(),
            "Invalid trimap dimensions"
        );
        let (w, h) = photo.dimensions();
        let rgb = resample::<3>(photo.as_raw(), w as usize, h as usize, SIDE, SIDE, true);
        let guide = trimap(mask);
        let mut input = vec![0.; 4 * AREA];
        for (i, color) in rgb.chunks_exact(3).enumerate() {
            for c in 0..3 {
                input[c * AREA + i] = color[c] as f32 / 255.;
            }
            // Nearest neighbour at the center of each output pixel.
            let coord = |x: usize, n: u32| ((2 * x + 1) * n as usize / (2 * SIDE)) as u32;
            input[3 * AREA + i] = guide[(coord(i % SIDE, w), coord(i / SIDE, h))][0] as f32 / 255.;
        }
        let tensor = TensorRef::from_array_view(([1, 4, SIDE, SIDE], input.as_slice()))?;
        let options = self.0.run_options()?;
        let output = self
            .0
            .session
            .run_with_options(ort::inputs![tensor], &options)?;
        let (shape, values) = output[0].try_extract_tensor::<f32>()?;
        ensure!(
            **shape == [1, 1, SIDE as i64, SIDE as i64] && values.iter().all(|v| v.is_finite()),
            "Invalid ViTMatte output"
        );
        let alpha: Vec<_> = values.iter().map(|v| (v * 255.) as u8).collect();
        Ok(GrayImage::from_raw(
            w,
            h,
            resample::<1>(&alpha, SIDE, SIDE, w as usize, h as usize, true),
        )
        .unwrap())
    }
}
// Match rembg's 10×10 erosion. Outside the image is known background.
pub(super) fn trimap(mask: &GrayImage) -> GrayImage {
    let (w, h) = mask.dimensions();
    let pass = |src: &GrayImage, horizontal: bool| {
        GrayImage::from_fn(w, h, |x, y| {
            let mut lo = 255;
            let mut hi = 0;
            for offset in -5..5 {
                let (u, v) = if horizontal {
                    (x.wrapping_add_signed(offset), y)
                } else {
                    (x, y.wrapping_add_signed(offset))
                };
                let value = src.get_pixel_checked(u, v).map_or(0, |p| p[0]);
                lo = lo.min(value);
                hi = hi.max(value);
            }
            image::Luma([if lo > 240 {
                255
            } else if hi < 10 {
                0
            } else {
                128
            }])
        })
    };
    pass(&pass(mask, true), false)
}

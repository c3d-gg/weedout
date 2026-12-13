//! Multilevel foreground estimation (Germer et al., 2020).
//! Adapted from PyMatting 1.1.16, foreground/estimate_foreground_ml.py.
//!
//! MIT License
//!
//! Copyright (c) 2020 PyMatting
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.

use image::{GrayImage, RgbImage};

#[derive(Clone, Copy, Default)]
struct Colors {
    foreground: [f32; 3],
    background: [f32; 3],
}

fn seed(photo: &RgbImage, mask: &GrayImage) -> Colors {
    let mut colors = Colors::default();
    let (mut fg, mut bg) = (0usize, 0usize);
    for (rgb, alpha) in photo.pixels().zip(mask.as_raw()) {
        let sum = match *alpha {
            230.. => {
                fg += 1;
                &mut colors.foreground
            }
            ..=25 => {
                bg += 1;
                &mut colors.background
            }
            _ => continue,
        };
        for (value, byte) in sum.iter_mut().zip(rgb.0) {
            *value += byte as f32 / 255.0;
        }
    }
    for (sum, count) in [(&mut colors.foreground, fg), (&mut colors.background, bg)] {
        for value in sum {
            *value = (*value as f64 / (count as f64 + 1e-5)) as f32;
        }
    }
    colors
}

// PyMatting samples the top left of each cell. imageops::Nearest samples the center.
fn resize<T: Copy>(source: &[T], old_width: usize, width: usize, height: usize) -> Vec<T> {
    let old_height = source.len() / old_width;
    let columns: Vec<_> = (0..width).map(|x| x * old_width / width).collect();
    let mut result = Vec::with_capacity(width * height);
    for y in 0..height {
        let start = y * old_height / height * old_width;
        let row = &source[start..start + old_width];
        result.extend(columns.iter().map(|&x| row[x]));
    }
    result
}

// One in-place sweep. Left and top neighbors have already been updated, so
// parallelizing rows would change the result. Match Numba's mixed precision.
fn sweep(colors: &mut [Colors], source: &[[u8; 4]], width: usize, height: usize) {
    for y in 0..height {
        let row = y * width;
        let above = row.saturating_sub(width);
        let below = (y + 1).min(height - 1) * width;
        for x in 0..width {
            let i = row + x;
            let [r, g, b, alpha] = source[i];
            let rgb = [r, g, b].map(|v| v as f32 / 255.0);
            let a = alpha as f32 / 255.0;
            let inverse = 1.0 - a as f64;
            let mut aa = a * a;
            let ab = a as f64 * inverse;
            let mut bb = inverse * inverse;
            let mut fg = rgb.map(|v| a * v);
            let mut bg = rgb.map(|v| (inverse * v as f64) as f32);

            for j in [
                row + x.saturating_sub(1),
                row + (x + 1).min(width - 1),
                above + x,
                below + x,
            ] {
                let weight = 1e-5 + (a - source[j][3] as f32 / 255.0).abs();
                aa += weight;
                bb += weight as f64;
                let neighbor = colors[j];
                for c in 0..3 {
                    fg[c] += weight * neighbor.foreground[c];
                    bg[c] += weight * neighbor.background[c];
                }
            }

            let det_inv = 1.0 / (aa as f64 * bb - ab * ab);
            let (ff, fb, bb) = (det_inv * bb, -det_inv * ab, det_inv * aa as f64);
            let pixel = &mut colors[i];
            for c in 0..3 {
                let (f, b) = (fg[c] as f64, bg[c] as f64);
                pixel.foreground[c] = (ff * f + fb * b).clamp(0.0, 1.0) as f32;
                pixel.background[c] = (fb * f + bb * b).clamp(0.0, 1.0) as f32;
            }
        }
    }
}

pub fn decontaminate(photo: &RgbImage, mask: &GrayImage) -> RgbImage {
    assert_eq!(photo.dimensions(), mask.dimensions());
    let (width, height) = (photo.width() as usize, photo.height() as usize);
    if width == 0 || height == 0 || width.max(height) == 1 || mask.as_raw().iter().all(|a| *a == 0)
        // With no color contrast there is no fringe to remove. Avoid rounding drift.
        || photo.pixels().all(|pixel| *pixel == photo[(0, 0)])
    {
        return photo.clone();
    }
    let mut colors = vec![seed(photo, mask)];
    let source: Vec<_> = photo
        .pixels()
        .zip(mask.as_raw())
        .map(|(rgb, &a)| {
            let [r, g, b] = rgb.0;
            [r, g, b, a]
        })
        .collect();
    let levels = (width.max(height) - 1).ilog2() + 1;
    let mut old_width = 1;
    for level in 0..=levels {
        let exponent = level as f64 / levels as f64;
        let w = (width as f64).powf(exponent).round_ties_even() as usize;
        let h = (height as f64).powf(exponent).round_ties_even() as usize;
        colors = resize(&colors, old_width, w, h);
        old_width = w;
        let scaled;
        let samples = if level == levels {
            &source
        } else {
            scaled = resize(&source, width, w, h);
            &scaled
        };
        let iterations = if w.max(h) <= 32 { 10 } else { 2 };
        for _ in 0..iterations {
            sweep(&mut colors, samples, w, h);
        }
    }
    // Restore needs the original RGB even where the automatic mask is zero.
    let mut result = photo.clone();
    for ((pixel, &alpha), color) in result.pixels_mut().zip(mask.as_raw()).zip(colors) {
        if alpha != 0 {
            pixel.0 = color.foreground.map(|v| (v * 255.0) as u8);
        }
    }
    result
}

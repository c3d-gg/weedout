//! Levin et al. closed-form matting. Matches PyMatting's 3×3 windows and
//! regularization (MIT notice in crates/editing/src/edges.rs). Use diagonal preconditioning
//! instead of building an incomplete Cholesky factor for the entire image.
use super::matte::trimap;
use image::{GrayImage, RgbImage};

type Result<T> = std::result::Result<T, &'static str>;

const MEMORY: &str = "Not enough memory for Alpha Matting. Try Clean edges.";
const FG: u32 = u32::MAX;
const BG: u32 = u32::MAX - 1;

fn labels(mask: &GrayImage) -> Result<(Vec<u32>, usize)> {
    let mut unknown = 0;
    let mut labels = Vec::new();
    labels.try_reserve_exact(mask.len()).map_err(|_| MEMORY)?;
    for a in trimap(mask).into_raw() {
        labels.push(match a {
            255 => FG,
            0 => BG,
            _ => {
                // Each additional unknown needs a 304-byte Laplacian row.
                if unknown == 1_000_000 {
                    return Err(
                        "Alpha Matting supports up to 1,000,000 uncertain pixels. Try Clean edges.",
                    );
                }
                unknown += 1;
                unknown - 1
            }
        });
    }
    if !labels.contains(&FG) || !labels.contains(&BG) {
        return Err("Alpha Matting needs both a clear foreground and background. Try Clean edges.");
    }
    Ok((labels, unknown as usize))
}

// Center the colors and solve L z = RGB, where L Lᵀ is the regularized
// scatter matrix. The dot products zᵢ · zⱼ then give the color affinities.
fn whiten(mut pixels: [[f64; 3]; 9]) -> [[f64; 3]; 9] {
    let mean: [f64; 3] = std::array::from_fn(|c| pixels.iter().map(|p| p[c]).sum::<f64>() / 9.);
    for pixel in &mut pixels {
        for c in 0..3 {
            pixel[c] -= mean[c];
        }
    }
    let scatter = |i: usize, j: usize| {
        pixels.iter().map(|p| p[i] * p[j]).sum::<f64>() + if i == j { 1e-7 } else { 0. }
    };
    let l00 = scatter(0, 0).sqrt();
    let l10 = scatter(1, 0) / l00;
    let l20 = scatter(2, 0) / l00;
    let l11 = (scatter(1, 1) - l10 * l10).sqrt();
    let l21 = (scatter(2, 1) - l20 * l10) / l11;
    let l22 = (scatter(2, 2) - l20 * l20 - l21 * l21).sqrt();
    for p in &mut pixels {
        p[0] /= l00;
        p[1] = (p[1] - l10 * p[0]) / l11;
        p[2] = (p[2] - l20 * p[0] - l21 * p[1]) / l22;
    }
    pixels
}

// A pixel only shares windows with pixels within two rows and columns.
#[derive(Clone, Default)]
struct Row {
    columns: [u32; 25],
    weights: [f64; 25],
}

fn laplacian(photo: &RgbImage, labels: &[u32], count: usize) -> Result<(Vec<Row>, Vec<f64>)> {
    let (w, h) = (photo.width() as usize, photo.height() as usize);
    let offsets = [0, 1, 2, w, w + 1, w + 2, 2 * w, 2 * w + 1, 2 * w + 2];
    let slots = [0, 1, 2, 5, 6, 7, 10, 11, 12];
    let mut rows = Vec::new();
    rows.try_reserve_exact(count).map_err(|_| MEMORY)?;
    rows.resize(count, Row::default());
    let mut rhs = vec![0.; count];
    for y in 0..h - 2 {
        for x in 0..w - 2 {
            let indices = offsets.map(|offset| y * w + x + offset);
            let ids = indices.map(|i| labels[i]);
            if ids.iter().all(|&id| id >= BG) {
                continue;
            }
            let colors = whiten(
                indices.map(|i| std::array::from_fn(|c| photo.as_raw()[i * 3 + c] as f64 / 255.)),
            );
            for i in 0..9 {
                let index = ids[i] as usize;
                if index >= count {
                    continue;
                }
                let row = &mut rows[index];
                for j in 0..9 {
                    if ids[j] == BG {
                        continue;
                    }
                    let affinity = 1. / 9. + dot(&colors[i], &colors[j]);
                    if ids[j] == FG {
                        rhs[index] += affinity;
                    } else {
                        let slot = 12 + slots[j] - slots[i];
                        row.columns[slot] = ids[j];
                        row.weights[slot] += if i == j { 1. - affinity } else { -affinity };
                    }
                }
            }
        }
    }
    Ok((rows, rhs))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn solve(rows: &[Row], mut residual: Vec<f64>) -> Result<Vec<f64>> {
    let mut x = vec![0.; rows.len()];
    let mut direction = x.clone();
    let mut product = x.clone();
    let diagonal: Vec<_> = rows.iter().map(|row| 1. / row.weights[12]).collect();
    let tolerance = dot(&residual, &residual) * 1e-14;
    let mut previous = 1.;
    for _ in 0..1_500 {
        if dot(&residual, &residual) <= tolerance {
            return Ok(x);
        }
        for i in 0..rows.len() {
            product[i] = residual[i] * diagonal[i];
        }
        let rho = dot(&residual, &product);
        let beta = rho / previous;
        previous = rho;
        for i in 0..rows.len() {
            direction[i] = product[i] + beta * direction[i];
        }
        for (dst, row) in product.iter_mut().zip(rows) {
            *dst = row
                .weights
                .iter()
                .zip(&row.columns)
                .map(|(value, &col)| value * direction[col as usize])
                .sum();
        }
        let step = rho / dot(&direction, &product);
        if !step.is_finite() {
            break;
        }
        for i in 0..rows.len() {
            x[i] += step * direction[i];
            residual[i] -= step * product[i];
        }
    }
    Err("Alpha matting did not converge. Try Clean edges.")
}

pub fn alpha_matte(photo: &RgbImage, mask: &GrayImage) -> Result<GrayImage> {
    if photo.dimensions() != mask.dimensions() {
        return Err("Mask size mismatch. Try Clean edges.");
    }
    let (labels, count) = labels(mask)?;
    let (rows, rhs) = laplacian(photo, &labels, count)?;
    let alpha = solve(&rows, rhs)?;
    let mut result = mask.clone();
    for (a, label) in result.as_mut().iter_mut().zip(labels) {
        *a = match label {
            FG => 255,
            BG => 0,
            index => (alpha[index as usize].clamp(0., 1.) * 255.) as u8,
        };
    }
    Ok(result)
}

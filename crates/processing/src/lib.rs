use anyhow::{Context, Result, ensure};
use image::{GrayImage, ImageDecoder, ImageReader, RgbImage};
use ort::{ep, session::Session, value::TensorRef};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};

/// Serialized variant codes are part of the Library format. Diagnostics stay local.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FallbackCause {
    #[serde(rename = "Unsupported")]
    Unsupported,
    #[serde(rename = "Missing")]
    Missing,
    #[serde(rename = "Damaged")]
    Damaged,
    #[serde(rename = "CpuLoaded")]
    CpuLoaded,
    #[serde(rename = "Access")]
    Access,
    #[serde(rename = "Runtime")]
    Runtime,
    #[serde(rename = "Weights")]
    Weights,
    #[serde(rename = "Initialization")]
    Initialization,
    #[serde(rename = "Inference")]
    Inference,
    #[serde(skip)]
    Unknown,
}

impl std::fmt::Display for FallbackCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unsupported => "This build has no GPU backend.",
            Self::Missing => "NVIDIA acceleration is not installed.",
            Self::Damaged => "NVIDIA files failed verification. Automatic repair is unavailable.",
            Self::CpuLoaded => {
                "CPU runtime already loaded. Restart with Automatic selected to try CUDA."
            }
            Self::Access => "Cannot access NVIDIA libraries.",
            Self::Runtime => "Cannot load NVIDIA runtime.",
            Self::Weights => "Cannot verify model weights.",
            Self::Initialization => {
                "CUDA initialization failed. Check NVIDIA driver and GPU memory."
            }
            Self::Inference => "CUDA inference failed. Try freeing GPU memory.",
            Self::Unknown => "Reason unavailable for saved cutout.",
        })
    }
}

mod alpha;
pub use alpha::alpha_matte;
mod matte;
pub use matte::Matte;

const SIDE: usize = 1024;
const AREA: usize = SIDE * SIDE;
pub use weedout_setup::{SegmenterId, SegmenterPaths};

fn verified(id: SegmenterId, path: &Path) -> Result<Vec<u8>> {
    let (model, _) = id.release();
    weights(path, model.size, model.sha256, id.label())
}

/// Reuse one verified BiRefNet session across photos.
pub struct Segmenter {
    session: Session,
    cuda: bool,
}
pub type CpuSegmenter = Segmenter;

pub fn decode(path: &Path) -> Result<RgbImage> {
    std::fs::read(path)
        .map_err(anyhow::Error::from)
        .and_then(|bytes| decode_bytes(&bytes))
        .context("Cannot open photo. Choose a valid JPEG, PNG or WebP.")
}

fn decode_bytes(bytes: &[u8]) -> Result<RgbImage> {
    let mut decoder = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()?
        .into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = image::DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok(image.into_rgb8())
}

fn weights(path: &Path, size: u64, digest: &str, name: &str) -> Result<Vec<u8>> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("Install {name} or choose a readable ONNX file."))?;
    let mut bytes = Vec::new();
    // Bound the read and give ORT the exact bytes we verified.
    file.take(size + 1)
        .read_to_end(&mut bytes)
        .context("Cannot read weights. Check file permissions.")?;
    ensure!(
        bytes.len() as u64 == size
            && Sha256::digest(&bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
                == digest,
        "Invalid weights. Reinstall {name}."
    );

    Ok(bytes)
}

// ORT fixes its dynamic library for the lifetime of the process.
static RUNTIME: std::sync::Mutex<Option<(ort::environment::Environment, bool)>> =
    std::sync::Mutex::new(None);

impl Segmenter {
    pub fn load(path: &Path) -> Result<Self> {
        Self::load_model(SegmenterId::Lite, path)
    }

    pub fn load_model(id: SegmenterId, path: &Path) -> Result<Self> {
        Self::cpu_bytes(verified(id, path)?)
    }

    fn cpu_bytes(bytes: Vec<u8>) -> Result<Self> {
        let mut slot = RUNTIME.lock().unwrap();
        if slot.is_none() {
            let dll = std::env::var_os("ORT_DYLIB_PATH")
                .map(std::path::PathBuf::from)
                .unwrap_or(std::env::current_exe()?.with_file_name(format!(
                    "{}onnxruntime{}",
                    std::env::consts::DLL_PREFIX,
                    std::env::consts::DLL_SUFFIX
                )));
            ensure!(
                dll.is_absolute(),
                "Use an absolute path for ORT_DYLIB_PATH."
            );
            *slot = Some((ort::init_from(dll)?.with_telemetry(false).build()?, false));
        }
        let runtime = &slot.as_ref().unwrap().0;
        let session = Session::builder(runtime)?
            .with_execution_providers([ep::CPU::default().with_arena_allocator(false).build()])
            .map_err(|e| anyhow::anyhow!("CPU registration: {e}"))?
            .commit_from_memory(&bytes)
            .context("Could not load model on CPU.")?;
        Ok(Self {
            session,
            cuda: false,
        })
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    pub fn cuda(path: &Path, dir: &Path) -> Result<Self, FallbackCause> {
        Self::cuda_model(SegmenterId::Lite, path, dir)
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    pub fn cuda_model(id: SegmenterId, path: &Path, dir: &Path) -> Result<Self, FallbackCause> {
        Self::cuda_bytes(|| verified(id, path), dir)
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    fn cuda_bytes(
        load: impl FnOnce() -> Result<Vec<u8>>,
        dir: &Path,
    ) -> Result<Self, FallbackCause> {
        use std::os::windows::ffi::OsStrExt;
        use weedout_acceleration::{State, inspect};
        use windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW;
        let mut slot = RUNTIME.lock().unwrap();
        if !matches!(*slot, Some((_, true))) {
            match inspect(dir) {
                State::Missing => return Err(FallbackCause::Missing),
                State::Damaged => return Err(FallbackCause::Damaged),
                State::Verified => {}
            }
            if slot.is_some() {
                return Err(FallbackCause::CpuLoaded);
            }
            let wide: Vec<_> = dir.as_os_str().encode_wide().chain([0]).collect();
            // SAFETY: absolute, verified directory, terminated for Win32. cuDNN loads engines lazily.
            if !dir.is_absolute() || unsafe { SetDllDirectoryW(wide.as_ptr()) } == 0 {
                return Err(FallbackCause::Access);
            }
            let env = ort::init_from(dir.join("onnxruntime.dll"))
                .ok()
                .and_then(|builder| builder.with_telemetry(false).build().ok());
            let Some(env) = env else {
                // SAFETY: null restores default search after a failed load.
                unsafe {
                    SetDllDirectoryW(std::ptr::null());
                }
                return Err(FallbackCause::Runtime);
            };
            *slot = Some((env, true));
        }
        let runtime = &slot.as_ref().unwrap().0;

        let bytes = load().map_err(|_| FallbackCause::Weights)?;
        cuda_session(runtime, &bytes)
            .map(|session| Self {
                session,
                cuda: true,
            })
            .map_err(|_| FallbackCause::Initialization)
    }

    fn run_options(&self) -> Result<ort::session::RunOptions> {
        let mut options = ort::session::RunOptions::new()?;
        if self.cuda {
            // Release temporary GPU buffers between photos while keeping the model loaded.
            options.set("memory.enable_memory_arena_shrinkage", "gpu:0")?;
        }
        Ok(options)
    }

    /// Return one alpha byte per original pixel in row-major order.
    pub fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage> {
        let (w, h) = photo.dimensions();
        ensure!(w > 0 && h > 0, "Empty photo");
        let rgb = lanczos::<3>(photo.as_raw(), w as usize, h as usize, SIDE, SIDE);
        // rembg scales by the brightest channel in this photo (not always 255).
        let peak = f64::from(*rgb.iter().max().unwrap()).max(1e-6);
        let mut input = vec![0.0; AREA * 3];
        for (c, (mean, std)) in [(0.485, 0.229), (0.456, 0.224), (0.406, 0.225)]
            .into_iter()
            .enumerate()
        {
            let lookup: [f32; 256] =
                std::array::from_fn(|i| ((i as f64 / peak - mean) / std) as f32);
            for (out, pixel) in input[c * AREA..].iter_mut().zip(rgb.chunks_exact(3)) {
                *out = lookup[pixel[c] as usize];
            }
        }

        let tensor = TensorRef::from_array_view(([1, 3, SIDE, SIDE], input.as_slice()))?;
        let options = self.run_options()?;
        let output = self
            .session
            .run_with_options(ort::inputs![tensor], &options)
            .context("Inference failed.")?;
        let (shape, logits) = output[0].try_extract_tensor::<f32>()?;
        ensure!(
            **shape == [1, 1, SIDE as i64, SIDE as i64],
            "Unexpected model output {shape:?}"
        );
        let mut values = logits.to_vec();
        let (mut min, mut max) = (1.0_f32, 0.0_f32);
        for x in &mut values {
            *x = 1.0 / (1.0 + (-*x).exp());
            min = min.min(*x);
            max = max.max(*x);
        }
        let span = (max - min).max(f32::MIN_POSITIVE);
        let mask: Vec<_> = values
            .iter()
            .map(|x| ((x - min) / span * 255.0) as u8)
            .collect();
        let pixels = lanczos::<1>(&mask, SIDE, SIDE, w as usize, h as usize);

        GrayImage::from_raw(w, h, pixels).context("Invalid alpha dimensions")
    }
}
// Match Pillow's horizontal-first, fixed-point Lanczos3 resampling. Rounding
// between passes affects dark photos in particular after peak normalization.
fn lanczos<const C: usize>(src: &[u8], w: usize, h: usize, width: usize, height: usize) -> Vec<u8> {
    resample::<C>(src, w, h, width, height, false)
}
fn resample<const C: usize>(
    src: &[u8],
    w: usize,
    h: usize,
    width: usize,
    height: usize,
    bilinear: bool,
) -> Vec<u8> {
    const ONE: i32 = 1 << 22;
    fn sinc(x: f64) -> f64 {
        let a = x * std::f64::consts::PI;
        if x == 0.0 { 1.0 } else { a.sin() / a }
    }
    fn weights(from: usize, to: usize, bilinear: bool) -> Vec<(usize, Vec<i32>)> {
        let scale = from as f64 / to as f64;
        let filter = scale.max(1.0);
        (0..to)
            .map(|i| {
                let center = (i as f64 + 0.5) * scale;
                let support = if bilinear { 1. } else { 3. };
                let start = (center - support * filter + 0.5) as usize;
                let end = ((center + support * filter + 0.5) as usize).min(from);
                let taps: Vec<_> = (start..end)
                    .map(|j| {
                        let t = (j as f64 + 0.5 - center) / filter;
                        if bilinear {
                            (1. - t.abs()).max(0.)
                        } else {
                            sinc(t) * sinc(t / 3.0)
                        }
                    })
                    .collect();
                let sum = taps.iter().sum::<f64>();
                (
                    start,
                    taps.iter()
                        .map(|t| (t / sum * ONE as f64).round() as i32)
                        .collect(),
                )
            })
            .collect()
    }
    let horizontal = weights(w, width, bilinear);
    let mut temp = vec![0; width * h * C];
    temp.par_chunks_mut(width * C)
        .enumerate()
        .for_each(|(y, row)| {
            for (pixel, (start, taps)) in row.chunks_exact_mut(C).zip(&horizontal) {
                let mut sum = [ONE / 2; C];
                for (i, &tap) in taps.iter().enumerate() {
                    let base = (w * y + start + i) * C;
                    for c in 0..C {
                        sum[c] += tap * src[base + c] as i32;
                    }
                }
                for c in 0..C {
                    pixel[c] = (sum[c] >> 22).clamp(0, 255) as u8;
                }
            }
        });
    let vertical = weights(h, height, bilinear);
    let mut out = vec![0; width * height * C];
    out.par_chunks_mut(width * C)
        .zip(&vertical)
        .for_each(|(row, (start, taps))| {
            for (x, v) in row.iter_mut().enumerate() {
                let mut sum = ONE / 2;
                for (i, &tap) in taps.iter().enumerate() {
                    sum += tap * temp[(start + i) * width * C + x] as i32;
                }
                *v = (sum >> 22).clamp(0, 255) as u8;
            }
        });
    out
}

#[cfg(all(windows, target_arch = "x86_64"))]
use {
    anyhow::anyhow,
    ort::AsPointer,
    std::{ffi::CStr, ptr},
};
#[cfg(all(windows, target_arch = "x86_64"))]
fn cuda_session(runtime: &ort::environment::Environment, bytes: &[u8]) -> Result<Session> {
    let provider = ep::CUDA::default()
        // Power-of-two growth can exhaust a 16 GiB card on General.
        .with_arena_extend_strategy(ep::ArenaExtendStrategy::SameAsRequested)
        .with_conv_algorithm_search(ep::cuda::ConvAlgorithmSearch::Heuristic)
        .build()
        .error_on_failure();
    let session = Session::builder(runtime)?
        .with_config_entry("session.record_ep_graph_assignment_info", "1")
        .and_then(|b| b.with_execution_providers([provider]))
        .map_err(|e| anyhow!("CUDA registration: {e}"))?
        .commit_from_memory(bytes)
        .context("CUDA session creation")?;
    // Provider registration alone doesn't prove any model nodes reached CUDA.
    // Use the ORT 1.24 C interface. ort-sys >= rc.13 is required here:
    // rc.12 has an incorrect function table offset for this query.
    let api = ort::api();
    let (mut groups, mut count) = (ptr::null(), 0);
    // SAFETY: ORT owns the arrays and C strings until session destruction.
    // Check every status before reading its outputs and stay within count.
    unsafe {
        ort::Error::result_from_status((api.Session_GetEpGraphAssignmentInfo)(
            session.ptr(),
            &mut groups,
            &mut count,
        ))
        .context("CUDA assignment query")?;
        for i in 0..count {
            let group = *groups.add(i);
            let mut name = ptr::null();
            ort::Error::result_from_status((api.EpAssignedSubgraph_GetEpName)(group, &mut name))?;
            if CStr::from_ptr(name).to_bytes() == b"CUDAExecutionProvider" {
                let (mut nodes, mut len) = (ptr::null(), 0);
                ort::Error::result_from_status((api.EpAssignedSubgraph_GetNodes)(
                    group, &mut nodes, &mut len,
                ))?;
                if len > 0 {
                    return Ok(session);
                }
            }
        }
    }
    Err(anyhow!("No model nodes assigned to CUDA"))
}

use super::Session;
use image::{GrayImage, RgbImage};
use std::{fmt, path::PathBuf, sync::Arc};
use weedout_processing::CpuSegmenter;

#[derive(Clone, Copy)]
pub enum Mode {
    Auto,
    Cpu,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProcessingError {
    ModelUnavailable,
    Inference,
    Obsolete,
}

impl fmt::Display for ProcessingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ModelUnavailable => {
                "Install BiRefNet General Lite and check the ONNX Runtime setup."
            }
            Self::Obsolete => "Processing request is no longer current.",
            Self::Inference => "Processing failed. Retry the cutout.",
        })
    }
}

impl std::error::Error for ProcessingError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    TryingCuda,
    Cuda,
    Cpu,
    CpuFallback(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    PreparingModel,
    Segmenting,
}

pub struct Progress {
    ticket: Arc<u64>,
    pub stage: Stage,
    pub device: Device,
}

/// CPU inference boundary. Implementations must return full-resolution alpha.
pub trait CpuModel: Send {
    fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError>;
}

impl CpuModel for CpuSegmenter {
    fn segment(&mut self, photo: &RgbImage) -> Result<GrayImage, ProcessingError> {
        self.segment(photo).map_err(|_| ProcessingError::Inference)
    }
}

type Model = Box<dyn CpuModel>;
pub struct Processor {
    cpu: Option<Model>,
    load: Box<dyn FnMut() -> Result<Model, ProcessingError> + Send>,
    cuda: Option<Model>,
    accelerate: Option<Box<dyn FnMut() -> Result<Model, &'static str> + Send>>,
}

impl Processor {
    pub fn preload(&mut self, mode: Mode) -> Result<Device, ProcessingError> {
        self.prepare(mode, |_| {})
    }

    fn prepare(
        &mut self,
        mode: Mode,
        mut report: impl FnMut(Device),
    ) -> Result<Device, ProcessingError> {
        let device = match mode {
            Mode::Cpu => Device::Cpu,
            Mode::Auto => match &mut self.accelerate {
                None => Device::CpuFallback("This build has no GPU backend."),
                Some(load) => {
                    report(Device::Cuda);
                    if self.cuda.is_some() {
                        return Ok(Device::Cuda);
                    }
                    match load() {
                        Ok(model) => {
                            self.cuda = Some(model);
                            return Ok(Device::Cuda);
                        }
                        Err(reason) => Device::CpuFallback(reason),
                    }
                }
            },
        };
        report(device);
        self.prepare_cpu()?;
        Ok(device)
    }

    fn prepare_cpu(&mut self) -> Result<(), ProcessingError> {
        if self.cpu.is_none() {
            self.cpu = Some((self.load)()?);
        }
        Ok(())
    }

    pub fn with_cuda_loader<M: CpuModel + 'static>(
        mut self,
        mut load: impl FnMut() -> Result<M, &'static str> + Send + 'static,
    ) -> Self {
        self.accelerate = Some(Box::new(move || Ok(Box::new(load()?))));
        self
    }

    pub fn accelerated(path: PathBuf, dir: PathBuf) -> Self {
        let cpu = Self::new(path.clone());
        #[cfg(all(windows, target_arch = "x86_64"))]
        return cpu.with_cuda_loader(move || weedout_processing::Segmenter::cuda(&path, &dir));
        #[cfg(not(all(windows, target_arch = "x86_64")))]
        {
            let _ = dir;
            cpu
        }
    }

    pub fn new(path: PathBuf) -> Self {
        Self::with_loader(move || {
            CpuSegmenter::load(&path).map_err(|_| ProcessingError::ModelUnavailable)
        })
    }

    /// Supply a trusted loader that verifies its weights before creating a session.
    pub fn with_loader<M: CpuModel + 'static>(
        mut load: impl FnMut() -> Result<M, ProcessingError> + Send + 'static,
    ) -> Self {
        Self {
            cpu: None,
            cuda: None,
            accelerate: None,
            load: Box::new(move || Ok(Box::new(load()?))),
        }
    }
}

#[must_use]
pub struct ProcessingJob {
    ticket: Arc<u64>,
    photo: Arc<RgbImage>,
    mode: Mode,
}

#[must_use]
pub struct ProcessingCompletion {
    ticket: Arc<u64>,
    result: Result<GrayImage, ProcessingError>,
    device: Device,
}

impl Session {
    pub fn start_processing(&mut self, mode: Mode) -> Option<ProcessingJob> {
        if self.preview.is_some() || self.exporting.upgrade().is_some() {
            return None;
        }
        let ticket = Arc::new(self.revision);
        self.processing = Arc::downgrade(&ticket);
        Some(ProcessingJob {
            ticket,
            photo: self.photo.clone(),
            mode,
        })
    }

    pub(super) fn current(&self, ticket: &Arc<u64>) -> bool {
        self.preview.is_none()
            && **ticket == self.revision
            && self.processing.ptr_eq(&Arc::downgrade(ticket))
    }

    /// Filter worker events against the active session before displaying them.
    pub fn accepts(&self, progress: &Progress) -> bool {
        self.current(&progress.ticket)
    }

    pub fn last_device(&self) -> Option<Device> {
        self.last_device
    }

    pub fn complete_processing(
        &mut self,
        done: ProcessingCompletion,
    ) -> Result<(), ProcessingError> {
        if !self.current(&done.ticket) {
            return Err(ProcessingError::Obsolete);
        }
        self.processing = Default::default();
        self.last_device = Some(done.device);
        self.apply_mask(done.result?)
            .then_some(())
            .ok_or(ProcessingError::Inference)
    }
}

impl ProcessingJob {
    pub fn run(
        self,
        worker: &mut Processor,
        mut report: impl FnMut(Progress),
    ) -> ProcessingCompletion {
        let mut device = Device::Cpu;
        let mut emit = |stage, d| {
            device = d;
            report(Progress {
                ticket: self.ticket.clone(),
                stage,
                device: d,
            });
        };
        let result = worker
            .prepare(self.mode, |d| emit(Stage::PreparingModel, d))
            .and_then(|mut d| {
                emit(Stage::Segmenting, d);
                if d == Device::Cuda {
                    if let Ok(mask) = worker.cuda.as_mut().unwrap().segment(&self.photo) {
                        return Ok(mask);
                    }
                    worker.cuda = None;
                    d = Device::CpuFallback("CUDA inference failed. Try freeing GPU memory.");
                    emit(Stage::PreparingModel, d);
                    worker.prepare_cpu()?;
                    emit(Stage::Segmenting, d);
                }
                let result = worker.cpu.as_mut().unwrap().segment(&self.photo);
                if result.is_err() {
                    worker.cpu = None;
                }
                result
            });
        ProcessingCompletion {
            ticket: self.ticket,
            result,
            device,
        }
    }
}

use super::{Edge, FallbackCause, Matting, Run, RunStage, Session};
use image::{GrayImage, RgbImage};
use std::time::Instant;
use std::{fmt, path::PathBuf, sync::Arc};
use weedout_editing::Cleanup;
pub use weedout_processing::SegmenterId;
use weedout_processing::{CpuSegmenter, SegmenterPaths};

#[derive(Clone, Copy)]
pub enum Mode {
    Auto,
    Cpu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessingError {
    ModelUnavailable,
    Inference,
    Refinement(&'static str),
    Obsolete,
}

impl fmt::Display for ProcessingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::ModelUnavailable => {
                "Install BiRefNet General Lite, General or Portrait and check the ONNX Runtime setup."
            }
            Self::Obsolete => "Processing request is no longer current.",
            Self::Refinement(reason) => reason,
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
    CpuFallback(FallbackCause),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    PreparingModel,
    Segmenting,
    Cleanup,
    Refining(&'static str),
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
#[derive(PartialEq, Eq)]
struct FileStamp {
    size: u64,
    modified: std::time::SystemTime,
    created: Option<std::time::SystemTime>,
}

impl FileStamp {
    fn read(path: &std::path::Path) -> std::io::Result<Self> {
        let meta = path.metadata()?;
        Ok(Self {
            size: meta.len(),
            modified: meta.modified()?,
            created: meta.created().ok(),
        })
    }
}

pub struct Processor {
    path: Option<Box<dyn Fn(SegmenterId) -> PathBuf + Send>>,
    stamp: Option<FileStamp>,
    active: Option<SegmenterId>,
    cpu: Option<Model>,
    load: Box<dyn FnMut(SegmenterId) -> Result<Model, ProcessingError> + Send>,
    cuda: Option<Model>,
    accelerate: Option<Box<dyn FnMut(SegmenterId) -> Result<Model, FallbackCause> + Send>>,
}

impl Processor {
    pub fn preload(&mut self, mode: Mode) -> Result<Device, ProcessingError> {
        self.preload_model(SegmenterId::Lite, mode)
    }

    pub fn preload_model(
        &mut self,
        model: SegmenterId,
        mode: Mode,
    ) -> Result<Device, ProcessingError> {
        self.prepare(model, mode, |_| {})
    }

    fn prepare(
        &mut self,
        model: SegmenterId,
        mode: Mode,
        mut report: impl FnMut(Device),
    ) -> Result<Device, ProcessingError> {
        // A removed file may still be served by its verified in-memory session.
        // A replacement must pass full verification before either device uses it.
        let stamp = match &self.path {
            Some(path) => match FileStamp::read(&path(model)) {
                Ok(stamp) => Some(stamp),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => return Err(ProcessingError::ModelUnavailable),
            },
            None => None,
        };
        if self.active != Some(model) || (stamp.is_some() && stamp != self.stamp) {
            self.stamp = stamp;
            self.cpu = None;
            self.cuda = None;
            self.active = Some(model);
        }
        let device = match mode {
            Mode::Cpu => Device::Cpu,
            Mode::Auto => match &mut self.accelerate {
                None => Device::CpuFallback(FallbackCause::Unsupported),
                Some(load) => {
                    report(Device::TryingCuda);
                    if self.cuda.is_some() {
                        return Ok(Device::Cuda);
                    }
                    match load(model) {
                        Ok(model) => {
                            // Keep a warm CPU fallback until CUDA actually loads.
                            self.cpu = None;
                            self.cuda = Some(model);
                            return Ok(Device::Cuda);
                        }
                        Err(reason) => Device::CpuFallback(reason),
                    }
                }
            },
        };
        report(device);
        self.prepare_cpu(model)?;
        Ok(device)
    }

    fn prepare_cpu(&mut self, model: SegmenterId) -> Result<(), ProcessingError> {
        self.cuda = None;
        if self.cpu.is_none() {
            self.cpu = Some((self.load)(model)?);
        }
        Ok(())
    }

    pub fn with_cuda_loader<M: CpuModel + 'static>(
        self,
        mut load: impl FnMut() -> Result<M, FallbackCause> + Send + 'static,
    ) -> Self {
        self.with_cuda_model_loader(move |_| load())
    }

    pub fn with_cuda_model_loader<M: CpuModel + 'static>(
        mut self,
        mut load: impl FnMut(SegmenterId) -> Result<M, FallbackCause> + Send + 'static,
    ) -> Self {
        self.accelerate = Some(Box::new(move |id| Ok(Box::new(load(id)?))));
        self
    }

    pub fn accelerated(path: PathBuf, dir: PathBuf) -> Self {
        Self::catalog(path.clone(), path.clone(), path, dir)
    }

    pub fn new(path: PathBuf) -> Self {
        Self::from_paths(
            SegmenterPaths {
                lite: path.clone(),
                general: path.clone(),
                portrait: path,
            },
            None,
        )
    }

    pub fn catalog(lite: PathBuf, general: PathBuf, portrait: PathBuf, dir: PathBuf) -> Self {
        Self::from_paths(
            SegmenterPaths {
                lite,
                general,
                portrait,
            },
            Some(dir),
        )
    }

    pub fn from_paths(paths: SegmenterPaths, dir: Option<PathBuf>) -> Self {
        let path = move |id| paths.path(id).to_owned();
        let cpu_path = path.clone();
        let mut worker = Self::with_model_loader(move |id| {
            CpuSegmenter::load_model(id, &cpu_path(id))
                .map_err(|_| ProcessingError::ModelUnavailable)
        });
        worker.path = Some(Box::new(path.clone()));
        #[cfg(all(windows, target_arch = "x86_64"))]
        if let Some(dir) = dir {
            worker = worker
                .with_cuda_model_loader(move |id| CpuSegmenter::cuda_model(id, &path(id), &dir));
        }
        #[cfg(not(all(windows, target_arch = "x86_64")))]
        let _ = dir;
        worker
    }

    /// Supply a trusted loader that verifies its weights before creating a session.
    pub fn with_loader<M: CpuModel + 'static>(
        mut load: impl FnMut() -> Result<M, ProcessingError> + Send + 'static,
    ) -> Self {
        Self::with_model_loader(move |_| load())
    }

    pub fn with_model_loader<M: CpuModel + 'static>(
        mut load: impl FnMut(SegmenterId) -> Result<M, ProcessingError> + Send + 'static,
    ) -> Self {
        Self {
            path: None,
            stamp: None,
            active: None,
            cpu: None,
            cuda: None,
            accelerate: None,
            load: Box::new(move |id| Ok(Box::new(load(id)?))),
        }
    }
}

#[must_use]
pub struct ProcessingJob {
    model: SegmenterId,
    ticket: Arc<u64>,
    photo: Arc<RgbImage>,
    alpha: Option<Arc<GrayImage>>,
    mode: Mode,
}

#[must_use]
pub struct ProcessingCompletion {
    model: SegmenterId,
    ticket: Arc<u64>,
    result: Result<(GrayImage, Cleanup, Run), ProcessingError>,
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
            model: SegmenterId::Lite,
            ticket,
            photo: self.photo.clone(),
            alpha: self.alpha.clone(),
            mode,
        })
    }

    /// Release the export guard and invalidate progress from a detached worker.
    pub fn cancel_processing(&mut self) {
        self.processing = Default::default();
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

    fn origin(&self) -> Option<(SegmenterId, Device)> {
        *self
            .origins
            .get(self.document.as_ref()?.segmentation_index())?
    }

    pub fn last_model(&self) -> Option<SegmenterId> {
        self.origin().map(|(model, _)| model)
    }

    pub fn last_device(&self) -> Option<Device> {
        self.origin().map(|(_, device)| device)
    }

    pub fn check_processing(&self, done: &ProcessingCompletion) -> Result<(), ProcessingError> {
        if !self.current(&done.ticket) {
            return Err(ProcessingError::Obsolete);
        }
        done.result.as_ref().map(|_| ()).map_err(|e| *e)
    }

    pub fn processing_snapshot(
        &self,
        done: &ProcessingCompletion,
    ) -> Result<super::Snapshot, ProcessingError> {
        self.check_processing(done)?;
        let (mask, cleanup, _) = done.result.as_ref().map_err(|e| *e)?;
        Ok(cleanup.snapshot(self.photo.clone(), mask, self.alpha.clone()))
    }

    pub fn complete_processing(
        &mut self,
        done: ProcessingCompletion,
    ) -> Result<(), ProcessingError> {
        if !self.current(&done.ticket) {
            return Err(ProcessingError::Obsolete);
        }
        self.processing = Default::default();
        let (mask, cleanup, run) = done.result?;
        self.apply_mask(mask)
            .then_some(())
            .ok_or(ProcessingError::Inference)?;
        self.document.as_mut().unwrap().default_cleanup(cleanup);
        self.record_run(Some(run));
        *self.origins.last_mut().unwrap() = Some((done.model, done.device));
        Ok(())
    }
}

impl ProcessingJob {
    pub fn with_model(mut self, model: SegmenterId) -> Self {
        self.model = model;
        self
    }

    pub fn run(self, worker: &mut Processor, report: impl FnMut(Progress)) -> ProcessingCompletion {
        self.process(worker, Edge::Clean, None, report)
    }

    pub fn run_with_edge(
        self,
        worker: &mut Processor,
        edge: Edge,
        matte: &mut Matting,
        report: impl FnMut(Progress),
    ) -> ProcessingCompletion {
        self.process(worker, edge, Some(matte), report)
    }

    fn process(
        self,
        worker: &mut Processor,
        edge: Edge,
        matte: Option<&mut Matting>,
        mut report: impl FnMut(Progress),
    ) -> ProcessingCompletion {
        let start = Instant::now();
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
            .prepare(self.model, self.mode, |d| emit(Stage::PreparingModel, d))
            .and_then(|mut d| {
                if d == Device::Cuda {
                    emit(Stage::Segmenting, Device::TryingCuda);
                    if let Ok(mask) = worker.cuda.as_mut().unwrap().segment(&self.photo)
                        && mask.dimensions() == self.photo.dimensions()
                    {
                        emit(Stage::Segmenting, Device::Cuda);
                        return Ok(mask);
                    }
                    worker.cuda = None;
                    d = Device::CpuFallback(FallbackCause::Inference);
                    emit(Stage::PreparingModel, d);
                    worker.prepare_cpu(self.model)?;
                }
                emit(Stage::Segmenting, d);
                let result = worker.cpu.as_mut().unwrap().segment(&self.photo);
                if result.is_err() {
                    worker.cpu = None;
                }
                result
            });
        let result = result.and_then(|mask| {
            if mask.dimensions() != self.photo.dimensions() {
                return Err(ProcessingError::Inference);
            }
            let mut stages = vec![RunStage {
                name: "Segmentation",
                device: Some(device),
                cached: false,
                elapsed: start.elapsed(),
            }];
            let timer = Instant::now();
            let mut refinement_device = Device::Cpu;
            let mut progress = |(name, d)| {
                refinement_device = d;
                report(Progress {
                    ticket: self.ticket.clone(),
                    stage: Stage::Refining(name),
                    device: d,
                });
            };
            let refined = match edge {
                Edge::AlphaMatting => {
                    progress(("Alpha Matting", Device::Cpu));
                    Some(weedout_processing::alpha_matte(&self.photo, &mask))
                }
                Edge::Matte => Some(matte.unwrap().predict(
                    &self.photo,
                    &mask,
                    self.mode,
                    &mut progress,
                )),
                _ => None,
            }
            .transpose()
            .map_err(ProcessingError::Refinement)?;
            if refined.is_some() {
                stages.push(RunStage {
                    name: if edge == Edge::Matte {
                        "ViTMatte"
                    } else {
                        "Alpha Matting"
                    },
                    device: Some(refinement_device),
                    cached: false,
                    elapsed: timer.elapsed(),
                });
            }
            let cleanup = if edge == Edge::Standard {
                Cleanup::standard()
            } else {
                report(Progress {
                    ticket: self.ticket.clone(),
                    stage: Stage::Cleanup,
                    device: Device::Cpu,
                });
                let timer = Instant::now();
                let cleanup = Cleanup::with_matte(
                    &self.photo,
                    &mask,
                    self.alpha.as_deref(),
                    refined,
                    edge == Edge::AlphaMatting,
                );
                stages.push(RunStage {
                    name: "Cleanup",
                    device: Some(Device::Cpu),
                    cached: false,
                    elapsed: timer.elapsed(),
                });
                cleanup
            };
            Ok((
                mask,
                cleanup,
                Run {
                    stages,
                    elapsed: start.elapsed(),
                },
            ))
        });
        ProcessingCompletion {
            model: self.model,
            ticket: self.ticket,
            result,
            device,
        }
    }
}

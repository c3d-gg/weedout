use super::{Device, Mode, Session};
use image::{GrayImage, RgbImage};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use weedout_editing::Document;
use weedout_processing::Matte;

#[derive(Clone)]
pub struct RunStage {
    pub name: &'static str,
    pub device: Option<Device>,
    pub cached: bool,
    pub elapsed: Duration,
}

#[derive(Clone)]
pub struct Run {
    pub stages: Vec<RunStage>,
    pub elapsed: Duration,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Edge {
    Standard,
    Clean,
    Matte,
    AlphaMatting,
}

pub struct Matting {
    path: PathBuf,
    #[cfg(all(windows, target_arch = "x86_64"))]
    dir: PathBuf,
    #[cfg(all(windows, target_arch = "x86_64"))]
    cuda: Option<Matte>,
    cpu: Option<Matte>,
}

type Report = (&'static str, Device);
const INSTALL: &str = "Check ViTMatte in Models and the ONNX runtime, or use Decontaminate.";
const FAILED: &str = "ViTMatte failed. Retry or use Decontaminate.";

impl Matting {
    pub fn new(path: PathBuf, _dir: PathBuf) -> Self {
        Self {
            path,
            cpu: None,
            #[cfg(all(windows, target_arch = "x86_64"))]
            dir: _dir,
            #[cfg(all(windows, target_arch = "x86_64"))]
            cuda: None,
        }
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    fn accelerated(
        &mut self,
        photo: &RgbImage,
        base: &GrayImage,
    ) -> Result<GrayImage, &'static str> {
        if self.cuda.is_none() {
            self.cuda = Some(Matte::cuda(&self.path, &self.dir)?);
        }
        self.cuda
            .as_mut()
            .unwrap()
            .predict(photo, base)
            .map_err(|_| {
                self.cuda = None;
                "CUDA inference failed. Try freeing GPU memory."
            })
    }

    fn predict(
        &mut self,
        photo: &RgbImage,
        base: &GrayImage,
        mode: Mode,
        report: &mut impl FnMut(Report),
    ) -> Result<GrayImage, &'static str> {
        let device = match mode {
            Mode::Cpu => Device::Cpu,
            Mode::Auto => {
                #[cfg(all(windows, target_arch = "x86_64"))]
                {
                    report(("ViTMatte", Device::TryingCuda));
                    match self.accelerated(photo, base) {
                        Ok(mask) => {
                            report(("ViTMatte", Device::Cuda));
                            return Ok(mask);
                        }
                        Err(reason) => Device::CpuFallback(reason),
                    }
                }
                #[cfg(not(all(windows, target_arch = "x86_64")))]
                Device::CpuFallback("This build has no GPU backend.")
            }
        };
        report(("ViTMatte", device));
        if self.cpu.is_none() {
            self.cpu = Some(Matte::load(&self.path).map_err(|_| INSTALL)?);
        }
        self.cpu
            .as_mut()
            .unwrap()
            .predict(photo, base)
            .map_err(|_| {
                self.cpu = None;
                FAILED
            })
    }
}

pub struct Refinement {
    ticket: Arc<u64>,
    doc: Document,
    photo: Arc<RgbImage>,
    edge: Edge,
    origin: Option<Device>,
}

pub struct Refined {
    ticket: Arc<u64>,
    run: Run,
    doc: Result<Document, &'static str>,
}

impl Session {
    pub fn last_run(&self) -> Option<&Run> {
        self.runs.get(self.document.as_ref()?.run_index())?.as_ref()
    }

    pub(super) fn record_run(&mut self, run: Option<Run>) {
        self.runs
            .resize(self.document.as_ref().unwrap().run_index(), None);
        self.runs.push(run);
    }

    /// Pair the original segmentation with the last completed edits for offline replay.
    pub fn committed_edits(&self) -> Option<(&GrayImage, weedout_editing::Edits)> {
        let doc = self.document.as_ref()?;
        Some((doc.segmentation(), doc.edits()))
    }

    pub fn adjustments(&self) -> ([i32; 3], &'static str) {
        let Some(doc) = self.preview.as_ref().or(self.document.as_ref()) else {
            return ([0; 3], "standard");
        };
        (doc.settings().into(), doc.refinement())
    }

    pub fn foreground(&self) -> &RgbImage {
        self.document
            .as_ref()
            .map_or(&self.photo, |doc| doc.foreground(&self.photo))
    }

    pub fn start_refinement(&mut self, edge: Edge) -> Option<Refinement> {
        if self.preview.is_some() || self.exporting.upgrade().is_some() {
            return None;
        }
        let doc = self.document.clone()?;
        let ticket = Arc::new(self.revision);
        self.processing = Arc::downgrade(&ticket);
        Some(Refinement {
            ticket,
            doc,
            photo: self.photo.clone(),
            edge,
            origin: self.last_device(),
        })
    }

    pub fn complete_refinement(&mut self, done: Refined) -> Result<(), &'static str> {
        if !self.current(&done.ticket) {
            return Err("Photo or edit changed.");
        }
        self.processing = Default::default();
        self.document = Some(done.doc?);
        self.record_run(Some(done.run));
        self.revision += 1;
        Ok(())
    }
}

impl Refinement {
    /// Check the original ticket against whichever session is active during inference.
    pub fn progress_filter(&self) -> impl Fn(&Session) -> bool + use<> {
        let ticket = Arc::downgrade(&self.ticket);
        move |session| {
            ticket
                .upgrade()
                .is_some_and(|ticket| session.current(&ticket))
        }
    }

    pub fn run(
        mut self,
        worker: &mut Matting,
        mode: Mode,
        mut report: impl FnMut(Report),
    ) -> Refined {
        let start = Instant::now();
        let mut stages = vec![RunStage {
            name: "Segmentation",
            device: self.origin,
            cached: true,
            elapsed: Duration::ZERO,
        }];
        let doc = (|| {
            let mut device = Device::Cpu;
            match self.edge {
                Edge::AlphaMatting => {
                    report(("Alpha Matting", Device::Cpu));
                    let mask =
                        weedout_processing::alpha_matte(&self.photo, self.doc.segmentation())?;
                    self.doc
                        .refine_alpha(mask.into_raw())
                        .ok_or("Alpha Matting failed. Try Decontaminate.")?;
                }
                Edge::Matte => {
                    let mask = worker.predict(
                        &self.photo,
                        self.doc.segmentation(),
                        mode,
                        &mut |event| {
                            device = event.1;
                            report(event);
                        },
                    )?;
                    self.doc.refine(true, Some(mask.into_raw())).ok_or(FAILED)?;
                }
                Edge::Standard | Edge::Clean => {
                    self.doc
                        .refine(self.edge == Edge::Clean, None)
                        .ok_or("Could not adjust edges.")?;
                }
            }
            if matches!(self.edge, Edge::Matte | Edge::AlphaMatting) {
                stages.push(RunStage {
                    name: if self.edge == Edge::Matte {
                        "ViTMatte"
                    } else {
                        "Alpha Matting"
                    },
                    device: Some(device),
                    cached: false,
                    elapsed: start.elapsed(),
                });
            }
            if self.edge != Edge::Standard {
                let cached = self.doc.foreground_cached();
                let cleanup = Instant::now();
                report(("Cleanup", Device::Cpu));
                self.doc.foreground(&self.photo);
                stages.push(RunStage {
                    name: "Cleanup",
                    device: Some(Device::Cpu),
                    cached,
                    elapsed: cleanup.elapsed(),
                });
            }
            Ok(self.doc)
        })();
        Refined {
            run: Run {
                stages,
                elapsed: start.elapsed(),
            },
            ticket: self.ticket,
            doc,
        }
    }
}

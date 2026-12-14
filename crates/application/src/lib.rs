use image::{DynamicImage, GenericImageView, GrayImage, ImageResult, RgbImage};
use std::{
    io,
    path::Path,
    sync::{Arc, Weak},
};
use weedout_editing::Document;
pub use weedout_editing::Snapshot;

#[derive(Debug, PartialEq, Eq)]
pub enum CloseDecision {
    ConfirmDiscard,
    PendingGesture,
    WaitForExport,
    WaitForSave,
    SaveFailed(&'static str),
    Safe,
}

mod library;
pub use library::{Entry, Library, Save, SaveCompletion};

pub struct Session {
    storage: Option<library::Storage>,
    photo: Arc<RgbImage>,
    alpha: Option<Arc<GrayImage>>,
    document: Option<Document>,
    preview: Option<Document>,
    revision: u64,
    exporting: Weak<()>,
    exported: Option<u64>,
    processing: Weak<u64>,
    runs: Vec<Option<Run>>,
    origins: Vec<Option<(SegmenterId, Device)>>,
}

impl Session {
    pub fn open(photo: RgbImage) -> Option<Self> {
        (!photo.is_empty()).then_some(Self {
            photo: Arc::new(photo),
            storage: None,
            alpha: None,
            document: None,
            preview: None,
            revision: 0,
            exporting: Weak::new(),
            exported: None,
            processing: Weak::new(),
            runs: Vec::new(),
            origins: Vec::new(),
        })
    }

    pub fn open_image(photo: DynamicImage) -> Option<Self> {
        let alpha = photo.color().has_alpha().then(|| {
            Arc::new(GrayImage::from_fn(photo.width(), photo.height(), |x, y| {
                image::Luma([photo.get_pixel(x, y)[3]])
            }))
        });
        let mut session = Session::open(photo.into_rgb8())?;
        session.alpha = alpha;
        Some(session)
    }

    pub fn photo(&self) -> &RgbImage {
        &self.photo
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn close_decision(&self) -> CloseDecision {
        if self.exporting.upgrade().is_some() {
            CloseDecision::WaitForExport
        } else if self.preview.is_some() {
            CloseDecision::PendingGesture
        } else if let Some(storage) = &self.storage {
            if let Some(reason) = self.save_error() {
                CloseDecision::SaveFailed(reason)
            } else if storage.saved == Some(self.revision) {
                CloseDecision::Safe
            } else {
                CloseDecision::WaitForSave
            }
        } else if self.exported == Some(self.revision) {
            CloseDecision::Safe
        } else {
            CloseDecision::ConfirmDiscard
        }
    }

    pub fn apply_mask(&mut self, alpha: GrayImage) -> bool {
        if self.preview.is_some() {
            return false;
        }
        if alpha.dimensions() != self.photo.dimensions() {
            return false;
        }
        if let Some(doc) = &mut self.document {
            let next_group = doc.segmentation_index() + 1;
            let next_run = doc.run_index() + 1;
            if !doc.reprocess(alpha) {
                return false;
            }
            // Trim metadata at the same group boundary as the pixel history.
            self.origins.drain(..next_group - doc.segmentation_index());
            let dropped = next_run - doc.run_index();
            self.runs.drain(..dropped.min(self.runs.len()));
        } else {
            let (w, h) = self.photo.dimensions();
            let Some(doc) = Document::from_alpha(w, h, alpha.into_raw())
                .and_then(|doc| doc.with_source_alpha(self.alpha.clone()))
            else {
                return false;
            };
            self.document = Some(doc);
        }
        let index = self.document.as_ref().unwrap().segmentation_index();
        // Drop any redo branch. Reopened and externally supplied masks can have unknown origin.
        self.origins.resize(index, None);
        self.origins.push(None);
        self.record_run(None);
        self.revision += 1;
        true
    }

    pub fn snapshot(&self) -> Option<Snapshot> {
        self.preview
            .as_ref()
            .or(self.document.as_ref())
            .map(|doc| doc.snapshot(self.photo.clone()))
    }

    pub fn mask(&self) -> Option<&GrayImage> {
        self.preview
            .as_ref()
            .or(self.document.as_ref())
            .map(Document::mask)
    }

    pub fn begin(&mut self, x: f32, y: f32, radius: f32, hardness: f32, restore: bool) {
        if self.preview.is_none()
            && let Some(mut doc) = self.document.clone()
        {
            doc.begin(x, y, radius, hardness, restore);
            self.preview = Some(doc);
        }
    }

    pub fn paint(&mut self, x: f32, y: f32) {
        if let Some(doc) = &mut self.preview {
            doc.paint(x, y);
        }
    }

    pub fn preview_adjust(&mut self, sensitivity: i32, expansion: i32, feather: i32) {
        if self.preview.is_none() {
            self.preview = self.document.clone();
        }
        if let Some(doc) = &mut self.preview
            && !doc.stroke_in_progress()
        {
            doc.preview_adjust(sensitivity, expansion, feather);
        }
    }

    pub fn finish(&mut self) {
        if let Some(mut doc) = self.preview.take() {
            if self
                .document
                .as_ref()
                .is_some_and(|old| old.settings() == doc.settings() && old.mask() == doc.mask())
            {
                return;
            }
            doc.finish();
            self.document = Some(doc);
            self.revision += 1;
        }
    }

    pub fn cancel(&mut self) {
        self.preview = None;
    }

    pub fn has_corrections(&self) -> bool {
        self.document
            .as_ref()
            .is_some_and(|doc| doc.can_reset() || doc.edge_changed())
    }

    pub fn can_reset_mask(&self) -> bool {
        self.preview.is_none()
            && !self.processing_current()
            && self.document.as_ref().is_some_and(Document::can_reset)
    }

    pub fn reset_mask(&mut self) -> bool {
        if self.can_reset_mask()
            && let Some(doc) = &mut self.document
        {
            doc.reset();
            self.revision += 1;
            return true;
        }
        false
    }

    pub fn can_undo(&self) -> bool {
        self.preview.is_none() && self.document.as_ref().is_some_and(Document::can_undo)
    }

    pub fn can_redo(&self) -> bool {
        self.preview.is_none() && self.document.as_ref().is_some_and(Document::can_redo)
    }

    pub fn undo(&mut self) -> bool {
        if self.preview.is_none()
            && let Some(doc) = &mut self.document
            && doc.can_undo()
        {
            doc.undo();
            self.revision += 1;
            return true;
        }
        false
    }

    pub fn redo(&mut self) -> bool {
        if self.preview.is_none()
            && let Some(doc) = &mut self.document
            && doc.can_redo()
        {
            doc.redo();
            self.revision += 1;
            return true;
        }
        false
    }

    pub fn export_png(&mut self, path: &Path) -> ImageResult<()> {
        let done = self.start_export()?.write(path);
        self.complete_export(done)
    }

    fn processing_current(&self) -> bool {
        self.processing
            .upgrade()
            .is_some_and(|ticket| self.current(&ticket))
    }

    pub fn start_export(&mut self) -> ImageResult<Export> {
        if self.processing_current() {
            return Err(io::Error::other("Wait for processing to finish.").into());
        }
        if self.exporting.upgrade().is_some() {
            return Err(io::Error::other("An export is already in progress.").into());
        }
        if self.preview.is_some() {
            return Err(io::Error::other("Finish or cancel the gesture first.").into());
        }
        let pixels = self
            .document
            .as_ref()
            .and_then(|doc| doc.render(&self.photo))
            .ok_or_else(|| io::Error::other("Process the photo before exporting."))?;
        let ticket = Arc::new(());
        self.exporting = Arc::downgrade(&ticket);
        Ok(Export {
            ticket,
            revision: self.revision,
            pixels,
        })
    }

    pub fn complete_export(&mut self, done: ExportCompletion) -> ImageResult<()> {
        if !self.exporting.ptr_eq(&Arc::downgrade(&done.ticket)) {
            return Err(io::Error::other("Export belongs to another session.").into());
        }
        done.result?;
        self.exported = Some(done.revision);
        Ok(())
    }
}

#[must_use]
pub struct Export {
    ticket: Arc<()>,
    revision: u64,
    pixels: image::RgbaImage,
}

#[must_use]
pub struct ExportCompletion {
    ticket: Arc<()>,
    revision: u64,
    result: ImageResult<()>,
}

impl Export {
    pub fn pixels(&self) -> &image::RgbaImage {
        &self.pixels
    }

    pub fn on_background(mut self, color: [u8; 3]) -> Self {
        for pixel in self.pixels.pixels_mut() {
            let alpha = u16::from(pixel[3]);
            for (channel, bg) in pixel.0[..3].iter_mut().zip(color) {
                let mix = u16::from(*channel) * alpha + u16::from(bg) * (255 - alpha);
                *channel = ((mix + 127) / 255) as u8;
            }
            pixel[3] = 255;
        }
        self
    }

    pub fn write(self, path: &Path) -> ExportCompletion {
        self.save(path, false)
    }

    /// Only after the user explicitly confirmed replacement of this path.
    pub fn replace(self, path: &Path) -> ExportCompletion {
        self.save(path, true)
    }

    fn save(self, path: &Path, replace: bool) -> ExportCompletion {
        let result = self.write_png(path, replace);
        ExportCompletion {
            ticket: self.ticket,
            revision: self.revision,
            result,
        }
    }

    /// Encode the file export without committing a destination or marking the edit saved.
    pub fn encode_png(&self, writer: impl io::Write) -> io::Result<()> {
        let (width, height) = self.pixels.dimensions();
        let mut encoder = png::Encoder::new(writer, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(png::Filter::Paeth);
        let mut png = encoder.write_header()?;
        png.write_image_data(&self.pixels)?;
        // Dropping the writer would discard errors writing the final chunk.
        png.finish()?;
        Ok(())
    }

    fn write_png(&self, path: &Path, replace: bool) -> ImageResult<()> {
        let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
        self.encode_png(&mut file)?;
        file.as_file().sync_all()?;
        if replace {
            file.persist(path).map_err(|e| e.error)?;
        } else {
            file.persist_noclobber(path).map_err(|e| e.error)?;
        }
        Ok(())
    }
}
pub use weedout_processing::FallbackCause;
mod processing;
pub use processing::{
    CpuModel, Device, Mode, ProcessingCompletion, ProcessingError, ProcessingJob, Processor,
    Progress, SegmenterId, Stage,
};

mod refinement;
pub use refinement::{Edge, Matting, Refined, Refinement, Run, RunStage};

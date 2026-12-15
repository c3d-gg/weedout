use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use std::{io::Cursor, sync::Arc};
use weedout_application::{Mode, ProcessingCompletion, ProcessingError, ProcessingJob, Session};
use weedout_preview::preview_size;

mod package;
mod storage;
mod switching;
mod update;
mod window_frame;
pub use package::PackageFormat;
pub use storage::{Component, Storage};
pub use switching::{label, stage_device};
pub use update::{Update, UpdateError};
pub use window_frame::workspace_rect;

#[derive(Default)]
pub struct Workspace {
    active: Option<Session>,
    request: u32,
    switch_state: switching::SwitchState,
    closed: bool,
    identity: Arc<()>,
    photo_id: u32,
}

impl Workspace {
    /// Each slider message carries all settings. Never depend on a later IPC
    /// release to clear a temporary gesture.
    pub fn slider_preview(&mut self, id: u32, values: [i32; 3]) -> Result<Preview, &'static str> {
        let preview = self.adjust(id, values, false)?;
        self.active.as_mut().unwrap().cancel();
        Ok(preview)
    }

    pub fn active(&self) -> Option<&Session> {
        self.active.as_ref()
    }

    pub fn open(&mut self, photo_id: u32, bytes: &[u8]) -> Result<Vec<u8>, &'static str> {
        self.import(photo_id, bytes, None, false)
    }

    pub fn import(
        &mut self,
        photo_id: u32,
        bytes: &[u8],
        saved: Option<(&Library, &str)>,
        discard: bool,
    ) -> Result<Vec<u8>, &'static str> {
        let prepared = self
            .begin_replace(discard)?
            .import(photo_id, bytes, saved)?;
        self.install(prepared)
    }

    pub fn close_if_empty(&mut self) -> bool {
        // An outstanding replacement also needs the queued close handshake.
        if self.active.is_some() || Arc::strong_count(&self.identity) > 1 {
            return false;
        }
        self.closed = true;
        true
    }

    pub fn mark_closed(&mut self) {
        self.switch_state = Default::default();
        self.active = None;
        self.closed = true;
    }

    pub fn begin_replace(&self, discard: bool) -> Result<Replacement, &'static str> {
        self.can_leave(discard)?;
        Ok(Replacement {
            identity: self.identity.clone(),
            revision: self.active().map(Session::revision),
            discard,
        })
    }

    pub fn install(&mut self, prepared: Prepared) -> Result<Vec<u8>, &'static str> {
        let prior = prepared.prior;
        if !Arc::ptr_eq(&self.identity, &prior.identity)
            || self.active().map(Session::revision) != prior.revision
        {
            return Err("Photo changed. Try again.");
        }
        self.can_leave(prior.discard)?;
        self.identity = Arc::new(());
        self.request = 0;
        self.switch_state = Default::default();
        self.active = Some(prepared.session);
        self.photo_id = prepared.photo_id;
        Ok(prepared.png)
    }
}

// Discard permission belongs to one document, even if the UI reuses a photo id.
pub struct Replacement {
    revision: Option<u64>,
    identity: Arc<()>,
    discard: bool,
}

pub struct Prepared {
    prior: Replacement,
    photo_id: u32,
    session: Session,
    png: Vec<u8>,
}

impl Replacement {
    pub fn import(
        self,
        photo_id: u32,
        bytes: &[u8],
        saved: Option<(&Library, &str)>,
    ) -> Result<Prepared, &'static str> {
        let reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|_| INVALID)?;
        if !matches!(
            reader.format(),
            Some(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP)
        ) {
            return Err(INVALID);
        }
        let mut decoder = reader.into_decoder().map_err(|_| INVALID)?;
        if decoder.total_bytes() > 256 * 1024 * 1024 {
            return Err("Photo too large. Try a smaller image.");
        }
        let orientation = decoder.orientation().map_err(|_| INVALID)?;
        let mut photo = DynamicImage::from_decoder(decoder).map_err(|_| INVALID)?;
        photo.apply_orientation(orientation);

        let (width, height) = preview_size(photo.width(), photo.height(), 1536);
        let preview = photo.thumbnail_exact(width, height);
        let mut png = Cursor::new(Vec::new());
        preview
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|_| INVALID)?;
        let session = match saved {
            Some((library, name)) => library.import(name, photo),
            None => Session::open_image(photo),
        }
        .ok_or(INVALID)?;
        Ok(Prepared {
            prior: self,
            photo_id,
            session,
            png: png.into_inner(),
        })
    }
}

const INVALID: &str = "Couldn’t open this photo. Try a valid JPEG, PNG or WebP.";

impl Workspace {
    pub fn start(&mut self, photo_id: u32, mode: Mode) -> Result<ProcessingJob, ProcessingError> {
        if self.photo_id != photo_id {
            return Err(ProcessingError::Obsolete);
        }
        self.active
            .as_mut()
            .and_then(|session| session.start_processing(mode))
            .ok_or(ProcessingError::Obsolete)
    }

    pub fn finish(&mut self, done: ProcessingCompletion) -> Result<Preview, ProcessingError> {
        let session = self.active.as_mut().ok_or(ProcessingError::Obsolete)?;
        session.complete_processing(done)?;
        Self::preview(session)
    }

    fn preview(session: &Session) -> Result<Preview, ProcessingError> {
        session
            .snapshot()
            .map(|pixels| Preview(Some(pixels)))
            .ok_or(ProcessingError::Inference)
    }
}

pub struct Preview(Option<weedout_application::Snapshot>);

impl Preview {
    pub fn foreground(self) -> Result<Vec<u8>, &'static str> {
        let snapshot = self.0.ok_or("No cutout.")?;
        let (photo, _) = snapshot.pixels();
        let (w, h) = preview_size(photo.width(), photo.height(), 1536);
        Ok(image::imageops::thumbnail(photo, w, h).into_raw())
    }

    pub fn encode(self) -> Result<Vec<u8>, &'static str> {
        let Some(pixels) = self.0 else {
            return Ok(Vec::new());
        };
        let (photo, mask) = pixels.pixels();
        let (w, h) = preview_size(photo.width(), photo.height(), 1536);
        let preview = cutout_thumbnail(photo, mask, w, h);
        let mut png = Cursor::new(Vec::new());
        preview
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|_| "Couldn’t display the preview. Try again.")?;
        Ok(png.into_inner())
    }
}

fn cutout_thumbnail(
    photo: &image::RgbImage,
    mask: &image::GrayImage,
    w: u32,
    h: u32,
) -> image::RgbaImage {
    use rayon::prelude::*;

    // Match image::imageops::thumbnail for downscaling. Keep the f32 addition
    // before ceil: multiplying the next index instead can move a boundary.
    let spans = |source: u32, target: u32| {
        let scale = source as f32 / target as f32;
        (0..target)
            .map(move |i| {
                let start = i as f32 * scale;
                start.ceil() as usize..((start + scale).ceil() as usize).min(source as usize)
            })
            .collect::<Vec<_>>()
    };
    let columns = spans(photo.width(), w);
    let rows = spans(photo.height(), h);
    let stride = photo.width() as usize;
    let mut preview = image::RgbaImage::new(w, h);
    preview
        .par_chunks_mut(w as usize * 4)
        .zip(rows)
        .for_each(|(row, ys)| {
            for (pixel, xs) in row.chunks_exact_mut(4).zip(&columns) {
                let count = (xs.len() * ys.len()) as u64;
                // Round each channel independently, including RGB under zero alpha.
                let mut sum = [count / 2; 4];
                for y in ys.clone() {
                    let start = y * stride + xs.start;
                    let end = y * stride + xs.end;
                    let rgb = &photo.as_raw()[start * 3..end * 3];
                    for (color, &alpha) in rgb.chunks_exact(3).zip(&mask.as_raw()[start..end]) {
                        sum[0] += u64::from(color[0]);
                        sum[1] += u64::from(color[1]);
                        sum[2] += u64::from(color[2]);
                        sum[3] += u64::from(alpha);
                    }
                }
                pixel.copy_from_slice(&sum.map(|v| (v / count) as u8));
            }
        });
    preview
}

mod edit;
pub use edit::EditState;
#[cfg(target_os = "linux")]
mod clipboard_png;
#[cfg(target_os = "linux")]
pub use clipboard_png::copy_png;
#[cfg(target_os = "linux")]
mod destination;
#[cfg(target_os = "linux")]
pub use destination::{PngDestination, choose_png};
#[cfg(windows)]
mod export;
#[cfg(target_os = "linux")]
#[path = "export_linux.rs"]
mod export;
#[cfg(any(windows, target_os = "linux"))]
pub use export::{copy_image, save_png};

use weedout_application::{CloseDecision, Export, ExportCompletion};

impl Workspace {
    pub fn exporting(&self) -> bool {
        self.active()
            .is_some_and(|s| s.close_decision() == CloseDecision::WaitForExport)
    }

    pub fn start_export(&mut self, photo_id: u32) -> Result<Export, &'static str> {
        let session = self
            .active
            .as_mut()
            .filter(|_| self.photo_id == photo_id)
            .ok_or("Photo changed. Try again.")?;
        session
            .start_export()
            .map_err(|_| "Wait for processing, editing or export to finish and try again.")
    }

    pub fn finish_export(&mut self, done: ExportCompletion) -> Result<(), &'static str> {
        self.active.as_mut().ok_or("Photo changed. Try again.")?
            .complete_export(done)
            .map_err(|_| "Couldn’t save PNG. Check free space or choose another writable folder and retry.")
    }
}

use weedout_application::{Library, Save};

impl Workspace {
    pub fn save_to_library(
        &mut self,
        photo_id: u32,
        library: &Library,
        name: &str,
    ) -> Result<(), &'static str> {
        let session = self
            .active
            .as_mut()
            .filter(|_| self.photo_id == photo_id)
            .ok_or("Photo changed. Try again.")?;
        if !library.attach(session, name) {
            return Err("Check the current save or finish editing and try again.");
        }
        Ok(())
    }

    pub fn remove_project(&mut self, library: &Library, id: &str) -> Result<bool, &'static str> {
        library
            .remove(id, self.active.as_mut())
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::WouldBlock => {
                    "Finish saving the active edit before removing it."
                }
                _ => "Couldn’t remove the saved edit. Check Library storage and try again.",
            })
    }

    pub fn next_save(&mut self) -> Option<Save> {
        self.active.as_mut()?.start_save()
    }

    pub fn status(&self) -> (&'static str, &'static str) {
        use CloseDecision::*;
        match self.active().map(Session::close_decision) {
            None => ("empty", ""),
            Some(Safe) => ("safe", "Up to date"),
            Some(ConfirmDiscard) => (
                "private",
                "Discard this private photo and its edits? Choose Save PNG first to keep the result. Clipboard copies are temporary.",
            ),
            Some(WaitForExport) => ("waiting", "Wait for export to finish."),
            Some(PendingGesture) => ("waiting", "Finish the edit first."),
            Some(WaitForSave) => ("saving", "Saving to Library… Wait for the save to finish."),
            Some(SaveFailed(reason)) => ("failed", reason),
        }
    }

    pub fn can_leave(&self, discard: bool) -> Result<(), &'static str> {
        if self.closed {
            return Err("Window closed.");
        }
        match self.status() {
            ("empty" | "safe", _) => Ok(()),
            ("private" | "failed", _) if discard => Ok(()),
            (_, reason) => Err(reason),
        }
    }
}

impl Workspace {
    pub fn saved(&mut self, done: weedout_application::SaveCompletion) {
        if let Some(session) = &mut self.active {
            session.complete_save(done)
        }
    }

    pub fn retry(&mut self) {
        if let Some(session) = &mut self.active {
            session.retry_save()
        }
    }

    pub fn reopen(
        &mut self,
        photo_id: u32,
        library: &Library,
        id: &str,
        discard: bool,
    ) -> Result<Vec<u8>, &'static str> {
        let prepared = self.begin_replace(discard)?.reopen(photo_id, library, id)?;
        self.install(prepared)
    }
}

impl Replacement {
    pub fn reopen(
        self,
        photo_id: u32,
        library: &Library,
        id: &str,
    ) -> Result<Prepared, &'static str> {
        let session = library.reopen(id).map_err(
            |_| "Couldn’t reopen this project. Check Library storage and the project file.",
        )?;
        let photo = session.photo();
        let (w, h) = preview_size(photo.width(), photo.height(), 1536);
        let mut png = Cursor::new(Vec::new());
        let rgb = image::imageops::thumbnail(photo, w, h);
        let preview = if let Some(alpha) = session.source_alpha() {
            let alpha = image::imageops::thumbnail(alpha, w, h);
            DynamicImage::ImageRgba8(image::RgbaImage::from_fn(w, h, |x, y| {
                let [r, g, b] = rgb[(x, y)].0;
                image::Rgba([r, g, b, alpha[(x, y)][0]])
            }))
        } else {
            DynamicImage::ImageRgb8(rgb)
        };
        preview
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|_| INVALID)?;
        Ok(Prepared {
            prior: self,
            photo_id,
            session,
            png: png.into_inner(),
        })
    }
}

impl Workspace {
    pub fn result_preview(&self, photo_id: u32) -> Result<Preview, &'static str> {
        let session = self
            .active()
            .filter(|_| self.photo_id == photo_id)
            .ok_or(INVALID)?;
        Ok(Preview(session.snapshot()))
    }
}

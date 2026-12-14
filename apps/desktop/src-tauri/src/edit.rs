use super::{Preview, Workspace};

const CHANGED: &str = "Photo changed. Try again.";
const INVALID: &str = "Couldn’t apply this edit. Try again.";

#[derive(serde::Serialize)]
pub struct EditState {
    pub width: u32,
    pub height: u32,
    pub run: Option<String>,
    pub corrected: bool,
    pub model: Option<&'static str>,
    pub segmenter: Option<weedout_application::SegmenterId>,
    pub device: Option<String>,
    pub undo: bool,
    pub redo: bool,
    pub reset: bool,
    pub settings: [i32; 3],
    pub edge: &'static str,
}

impl Workspace {
    /// Interleaved committed opacity and source ceiling, at most 1.125 MiB.
    pub fn brush_patch(
        &self,
        photo_id: u32,
        [x, y, w, h]: [u32; 4],
    ) -> Result<Vec<u8>, &'static str> {
        let session = self
            .active()
            .filter(|_| self.photo_id == photo_id)
            .ok_or(CHANGED)?;
        let mask = session.mask().ok_or(INVALID)?;
        if !(1..=768).contains(&w)
            || !(1..=768).contains(&h)
            || w > mask.width().saturating_sub(x)
            || h > mask.height().saturating_sub(y)
            || (w, h) == mask.dimensions()
        {
            return Err(INVALID);
        }
        let source = session.source_alpha();
        let mut bytes = Vec::with_capacity((w * h * 2) as usize);
        for row in y..y + h {
            let start = row as usize * mask.width() as usize + x as usize;
            for i in start..start + w as usize {
                bytes.extend_from_slice(&[mask.as_raw()[i], source.map_or(255, |s| s.as_raw()[i])]);
            }
        }
        Ok(bytes)
    }

    pub fn edit_state(&self, photo_id: u32) -> Result<EditState, &'static str> {
        let session = self
            .active()
            .filter(|_| self.photo_id == photo_id)
            .ok_or(CHANGED)?;
        let mask = session.mask().ok_or(INVALID)?;
        let (settings, edge) = session.adjustments();
        Ok(EditState {
            width: mask.width(),
            height: mask.height(),
            run: session.last_run().map(|run| {
                let mut parts = vec![format!("{} ms total", run.elapsed.as_millis())];
                for stage in &run.stages {
                    let mut text = stage.name.to_owned();
                    if let Some(device) = stage.device {
                        let label = super::stage_device(stage.name, device);
                        text.push_str(&format!(" · {label}"));
                    }
                    if stage.cached {
                        text.push_str(" · cached");
                    } else {
                        text.push_str(&format!(" · {} ms", stage.elapsed.as_millis()));
                    }
                    parts.push(text);
                }
                parts.join(" · ")
            }),
            corrected: session.has_corrections(),
            model: session.last_model().map(|id| id.label()),
            segmenter: session.last_model(),
            device: session.last_device().map(super::label),
            undo: session.can_undo(),
            redo: session.can_redo(),
            reset: session.can_reset_mask(),
            settings,
            edge,
        })
    }

    pub fn edit(
        &mut self,
        photo_id: u32,
        action: &str,
        [diameter, hardness]: [u16; 2],
        points: &[[f32; 2]],
    ) -> Result<Preview, &'static str> {
        self.edit_state(photo_id)?;
        let session = self.active.as_mut().ok_or(CHANGED)?;
        match action {
            "erase" | "restore" => {
                let Some(([x, y], rest)) = points.split_first() else {
                    return Err(INVALID);
                };
                if !(1..=500).contains(&diameter)
                    || hardness > 100
                    || !points.iter().flatten().all(|v| v.is_finite())
                {
                    return Err(INVALID);
                }
                session.begin(
                    *x,
                    *y,
                    f32::from(diameter) / 2.,
                    f32::from(hardness) / 100.,
                    action == "restore",
                );
                for &[x, y] in rest {
                    session.paint(x, y);
                }
                session.finish();
            }
            "undo" if session.undo() => (),
            "redo" if session.redo() => (),
            "reset" if session.reset_mask() => (),
            _ => return Err(INVALID),
        }
        Self::preview(session).map_err(|_| INVALID)
    }
}

use weedout_application::{Edge, Refined, Refinement};
impl Workspace {
    pub fn cancel_adjustment(&mut self, id: u32) -> Result<Preview, &'static str> {
        self.edit_state(id)?;
        let session = self.active.as_mut().ok_or(CHANGED)?;
        session.cancel();
        Self::preview(session).map_err(|_| INVALID)
    }

    pub fn adjust(
        &mut self,
        id: u32,
        [s, e, f]: [i32; 3],
        commit: bool,
    ) -> Result<Preview, &'static str> {
        self.edit_state(id)?;
        let session = self.active.as_mut().ok_or(CHANGED)?;
        session.preview_adjust(s, e, f);
        let preview = Self::preview(session).map_err(|_| INVALID);
        if preview.is_err() {
            session.cancel();
        } else if commit {
            session.finish();
        }
        preview
    }

    pub fn refine(&mut self, id: u32, edge: Edge) -> Result<Refinement, &'static str> {
        self.edit_state(id)?;
        self.active
            .as_mut()
            .and_then(|s| s.start_refinement(edge))
            .ok_or(INVALID)
    }

    pub fn finish_refinement(&mut self, done: Refined) -> Result<Preview, &'static str> {
        let session = self.active.as_mut().ok_or(CHANGED)?;
        session.complete_refinement(done)?;
        Self::preview(session).map_err(|_| INVALID)
    }
}

//! Refinements share cached pixels across gestures.
mod edges;
use image::{GrayImage, RgbImage, RgbaImage};
use std::collections::VecDeque;
use std::sync::{Arc, OnceLock};

type Settings = (i32, i32, i32);
type Point = (f32, f32);

#[derive(Clone)]
struct Edge {
    closed_form: bool,
    matte: Option<Arc<GrayImage>>,
    foreground: OnceLock<RgbImage>,
}

#[derive(Clone)]
enum Edit {
    Refine(Option<Arc<Edge>>),
    Adjust(Settings),
    Brush(Stroke),
    Reset,
    Reprocess(Arc<GrayImage>, Option<Arc<Edge>>),
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Edits {
    #[serde(default)]
    clean: bool,
    #[serde(default)]
    default_clean: bool,
    #[serde(default)]
    closed_form: bool,
    #[serde(default)]
    matte: Option<Vec<u8>>,
    settings: Settings,
    strokes: Vec<Stroke>,
}

impl Edits {
    /// Store full-size alpha separately from the serialized paths and settings.
    pub fn take_matte(&mut self) -> Option<Vec<u8>> {
        self.matte.take()
    }

    pub fn with_matte(mut self, matte: Vec<u8>) -> Self {
        self.matte = Some(matte);
        self
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Stroke {
    radius: f32,
    hardness: f32,
    restore: bool,
    points: Vec<Point>,
    #[serde(skip)]
    changed: bool,
}

#[derive(Clone)]
pub struct Document {
    automatic: Arc<GrayImage>,
    initial_edge: Option<Arc<Edge>>,
    mask: Arc<GrayImage>,
    history: Vec<Edit>,
    cursor: usize,
    baseline: usize,
    pending: Option<Settings>,
    stroke: Option<Stroke>,
    scratch: Scratch,
}

/// Immutable pixels for a worker. Foreground cleanup can run after releasing the editor.
pub struct Snapshot {
    source: Option<Arc<GrayImage>>,
    photo: Arc<RgbImage>,
    mask: Arc<GrayImage>,
    segmentation: Arc<GrayImage>,
    edge: Option<Arc<Edge>>,
}

impl Snapshot {
    pub fn pixels(&self) -> (&RgbImage, &GrayImage) {
        let rgb = self.edge.as_ref().map_or(self.photo.as_ref(), |edge| {
            edge.foreground(&self.photo, &self.segmentation, self.source.as_deref())
        });
        (rgb, &self.mask)
    }
}

/// Computed on the processing worker, before taking the editor lock.
pub struct Cleanup(Option<Arc<Edge>>);

impl Cleanup {
    pub fn snapshot(
        &self,
        photo: Arc<RgbImage>,
        mask: &GrayImage,
        source: Option<Arc<GrayImage>>,
    ) -> Snapshot {
        let segmentation = Arc::new(mask.clone());
        let mut mask = self
            .0
            .as_ref()
            .and_then(|edge| edge.matte.clone())
            .unwrap_or_else(|| segmentation.clone());
        if let Some(alpha) = &source {
            for (a, &limit) in Arc::make_mut(&mut mask).iter_mut().zip(alpha.iter()) {
                *a = (*a).min(limit);
            }
        }
        Snapshot {
            photo,
            mask,
            segmentation,
            source,
            edge: self.0.clone(),
        }
    }

    fn empty() -> Self {
        Self(Some(Arc::new(Edge {
            closed_form: false,
            matte: None,
            foreground: OnceLock::new(),
        })))
    }

    pub fn standard() -> Self {
        Self(None)
    }

    pub fn prepare(photo: &RgbImage, mask: &GrayImage, source: Option<&GrayImage>) -> Self {
        Self::with_matte(photo, mask, source, None, false)
    }

    pub fn with_matte(
        photo: &RgbImage,
        mask: &GrayImage,
        source: Option<&GrayImage>,
        matte: Option<GrayImage>,
        closed_form: bool,
    ) -> Self {
        let edge = Arc::new(Edge {
            closed_form,
            matte: matte.map(Arc::new),
            foreground: OnceLock::new(),
        });
        edge.foreground(photo, mask, source);
        Self(Some(edge))
    }
}

impl Edge {
    fn foreground(
        &self,
        photo: &RgbImage,
        segmentation: &GrayImage,
        source: Option<&GrayImage>,
    ) -> &RgbImage {
        self.foreground.get_or_init(|| {
            let mut result =
                edges::decontaminate(photo, self.matte.as_deref().unwrap_or(segmentation));
            if let Some(source) = source {
                for ((pixel, original), &opacity) in
                    result.pixels_mut().zip(photo.pixels()).zip(source.iter())
                {
                    if opacity == 0 {
                        *pixel = *original;
                    }
                }
            }
            result
        })
    }
}

impl Document {
    pub fn snapshot(&self, photo: Arc<RgbImage>) -> Snapshot {
        Snapshot {
            source: self.scratch.source.clone(),
            photo,
            mask: self.mask.clone(),
            segmentation: self.active_segmentation().clone(),
            edge: self.edge().cloned(),
        }
    }

    /// Alpha is one byte per pixel, in row-major order.
    pub fn from_alpha(width: u32, height: u32, alpha: Vec<u8>) -> Option<Self> {
        if alpha.is_empty() || u64::from(width) * u64::from(height) != alpha.len() as u64 {
            return None;
        }
        let mask = GrayImage::from_raw(width, height, alpha)?;
        Some(Self::new(mask))
    }

    /// The source bounds opacity even after filters or a full-strength restore.
    pub fn with_source_alpha(mut self, alpha: Option<Arc<GrayImage>>) -> Option<Self> {
        if let Some(source) = alpha {
            if source.dimensions() != self.mask.dimensions() {
                return None;
            }
            self.scratch.source = Some(source);
            self.replay();
        }
        Some(self)
    }

    /// Preserve RGB even under completely transparent pixels.
    pub fn render(&self, foreground: &RgbImage) -> Option<RgbaImage> {
        let mask = &self.mask;
        if foreground.dimensions() != mask.dimensions() {
            return None;
        }
        let foreground = self.foreground(foreground);
        if foreground.dimensions() != mask.dimensions() {
            return None;
        }
        // ImageBuffer can contain extra bytes beyond the last pixel.
        let pixels = mask.pixels().len();
        let mut output = Vec::new();
        output.try_reserve_exact(pixels.checked_mul(4)?).ok()?;
        let (colors, tail) = foreground.as_raw()[..pixels.checked_mul(3)?].as_chunks::<12>();
        let (masks, rest) = mask.as_raw()[..pixels].as_chunks::<4>();
        for (s, a) in colors.iter().zip(masks) {
            output.extend_from_slice(&[
                s[0], s[1], s[2], a[0], s[3], s[4], s[5], a[1], s[6], s[7], s[8], a[2], s[9],
                s[10], s[11], a[3],
            ]);
        }
        for (c, &a) in tail.chunks_exact(3).zip(rest) {
            output.extend_from_slice(&[c[0], c[1], c[2], a]);
        }
        RgbaImage::from_raw(mask.width(), mask.height(), output)
    }

    /// Zero denotes the original mask. Each replacement adds one history entry.
    pub fn segmentation_index(&self) -> usize {
        self.history[..self.cursor]
            .iter()
            .filter(|e| matches!(e, Edit::Reprocess(..)))
            .count()
    }

    pub fn segmentation(&self) -> &GrayImage {
        self.active_segmentation()
    }

    fn active_segmentation(&self) -> &Arc<GrayImage> {
        self.history[..self.cursor]
            .iter()
            .rev()
            .find_map(|edit| match edit {
                Edit::Reprocess(mask, _) => Some(mask),
                _ => None,
            })
            .unwrap_or(&self.automatic)
    }

    pub fn reprocess(&mut self, mask: GrayImage) -> bool {
        if mask.dimensions() != self.mask.dimensions() {
            return false;
        }
        self.finish();
        self.release_foregrounds();
        self.commit(Edit::Reprocess(Arc::new(mask), None));
        // Reserve a segmentation and two solver mattes per group. Always keep
        // the preceding cutout so even a maximum-size replacement is undoable.
        let groups = (192 * 1024 * 1024 / self.mask.len() / 3).clamp(2, 32);
        if self.segmentation_index() >= groups {
            let first = self
                .history
                .iter()
                .position(|e| matches!(e, Edit::Reprocess(..)))
                .unwrap();
            let Edit::Reprocess(mask, edge) = self.history.drain(..=first).last().unwrap() else {
                unreachable!()
            };
            self.automatic = mask;
            self.initial_edge = edge;
            self.cursor -= first + 1;
            self.baseline = 0;
        }
        self.replay();
        true
    }

    // Keep RGB caches only in the active segmentation. Snapshots may still
    // own the old cache, so detach it without invalidating an in-flight export.
    fn release_foregrounds(&mut self) {
        let mut cold = std::collections::HashMap::new();
        let mut release = |edge: &mut Option<Arc<Edge>>| {
            if let Some(e) = edge
                && e.foreground.get().is_some()
            {
                *e = cold
                    .entry(Arc::as_ptr(e))
                    .or_insert_with(|| {
                        Arc::new(Edge {
                            closed_form: e.closed_form,
                            matte: e.matte.clone(),
                            foreground: OnceLock::new(),
                        })
                    })
                    .clone();
            }
        };
        release(&mut self.initial_edge);
        for edit in &mut self.history {
            match edit {
                Edit::Refine(edge) | Edit::Reprocess(_, edge) => release(edge),
                _ => {}
            }
        }
    }

    // Reset clears corrections. Only reprocessing invalidates the refined result.
    fn refinements(&self) -> impl Iterator<Item = &Edit> {
        self.history[..self.cursor]
            .iter()
            .rev()
            .take_while(|edit| !matches!(edit, Edit::Reprocess(..)))
    }

    fn edge(&self) -> Option<&Arc<Edge>> {
        for edit in self.refinements() {
            if let Edit::Refine(edge) = edit {
                return edge.as_ref();
            }
        }
        self.default_edge()
    }

    fn default_edge(&self) -> Option<&Arc<Edge>> {
        for edit in self.history[..self.cursor].iter().rev() {
            if let Edit::Reprocess(_, edge) = edit {
                return edge.as_ref();
            }
        }
        self.initial_edge.as_ref()
    }

    /// Attach cleanup to a fresh segmentation without adding an undo step.
    pub fn default_cleanup(&mut self, cleanup: Cleanup) {
        let edge = cleanup.0;
        let refined = edge.as_ref().is_some_and(|e| e.matte.is_some());
        match self.history[..self.cursor].last_mut() {
            Some(Edit::Reprocess(_, base)) => *base = edge,
            None => self.initial_edge = edge,
            _ => return,
        }
        if refined {
            self.replay();
        }
    }

    pub fn foreground_cached(&self) -> bool {
        self.edge()
            .is_some_and(|edge| edge.foreground.get().is_some())
    }

    /// Index in the processing history, independent of brush and slider gestures.
    pub fn run_index(&self) -> usize {
        self.history[..self.cursor]
            .iter()
            .filter(|edit| matches!(edit, Edit::Reprocess(..) | Edit::Refine(_)))
            .count()
    }

    pub fn edge_changed(&self) -> bool {
        self.refinement() != Self::edge_name(self.default_edge())
    }

    pub fn refinement(&self) -> &'static str {
        Self::edge_name(self.edge())
    }

    fn edge_name(edge: Option<&Arc<Edge>>) -> &'static str {
        match edge {
            Some(edge) if edge.closed_form => "alpha",
            Some(edge) if edge.matte.is_some() => "matte",
            Some(_) => "clean",
            None => "standard",
        }
    }

    /// The source photo is immutable for the lifetime of the document.
    pub fn foreground<'a>(&'a self, photo: &'a RgbImage) -> &'a RgbImage {
        let Some(edge) = self.edge() else {
            return photo;
        };
        edge.foreground(photo, self.segmentation(), self.scratch.source.as_deref())
    }

    pub fn refine(&mut self, clean: bool, alpha: Option<Vec<u8>>) -> Option<()> {
        self.apply_refinement(clean, alpha, false)
    }

    pub fn refine_alpha(&mut self, alpha: Vec<u8>) -> Option<()> {
        self.apply_refinement(true, Some(alpha), true)
    }

    fn apply_refinement(
        &mut self,
        clean: bool,
        alpha: Option<Vec<u8>>,
        closed_form: bool,
    ) -> Option<()> {
        let matte = match alpha {
            Some(bytes) if clean && bytes.len() == self.mask.len() => Some(Arc::new(
                GrayImage::from_raw(self.mask.width(), self.mask.height(), bytes)?,
            )),
            Some(_) => return None,
            None => None,
        };
        self.finish();
        // Switching modes repeatedly must not retain a full RGB copy per click.
        let edge = clean.then(|| {
            self.refinements()
                .find_map(|edit| match edit {
                    Edit::Refine(Some(edge))
                        if edge.closed_form == closed_form && edge.matte == matte =>
                    {
                        Some(edge.clone())
                    }
                    _ => None,
                })
                .or_else(|| {
                    self.default_edge()
                        .filter(|edge| edge.closed_form == closed_form && edge.matte == matte)
                        .cloned()
                })
                .unwrap_or_else(|| {
                    Arc::new(Edge {
                        closed_form,
                        matte,
                        foreground: OnceLock::new(),
                    })
                })
        });
        self.commit(Edit::Refine(edge));
        self.replay();
        Some(())
    }

    pub fn mask(&self) -> &GrayImage {
        &self.mask
    }

    fn new(mask: GrayImage) -> Self {
        let scratch = Scratch::new(&mask);
        Self {
            automatic: Arc::new(mask.clone()),
            initial_edge: None,
            mask: Arc::new(mask),
            history: Vec::new(),
            cursor: 0,
            baseline: 0,
            pending: None,
            stroke: None,
            scratch,
        }
    }

    /// Snapshot completed edits only, even while previewing a gesture.
    pub fn edits(&self) -> Edits {
        Edits {
            clean: self.edge().is_some(),
            default_clean: self.default_edge().is_some(),
            closed_form: self.edge().is_some_and(|edge| edge.closed_form),
            matte: self
                .edge()
                .and_then(|e| e.matte.as_deref())
                .map(|m| m.as_raw().clone()),
            settings: self.committed_settings(),
            strokes: self.history[self.start()..self.cursor]
                .iter()
                .filter_map(|edit| match edit {
                    Edit::Brush(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
        }
    }

    pub fn reopen(width: u32, height: u32, alpha: Vec<u8>, edits: Edits) -> Option<Self> {
        let (s, e, f) = edits.settings;
        if !(-100..=100).contains(&s)
            || !(-20..=20).contains(&e)
            || !(0..=30).contains(&f)
            || edits.strokes.iter().any(|stroke| {
                stroke.points.is_empty()
                    || !(0.5..=250.).contains(&stroke.radius)
                    || !(0.0..=1.).contains(&stroke.hardness)
            })
        {
            return None;
        }
        let mut doc = Self::from_alpha(width, height, alpha)?;
        if edits.default_clean {
            doc.default_cleanup(Cleanup::empty());
        }
        if edits.closed_form {
            if !edits.clean {
                return None;
            }
            doc.refine_alpha(edits.matte?)?;
        } else if edits.clean != edits.default_clean || edits.matte.is_some() {
            doc.refine(edits.clean, edits.matte)?;
        }
        if edits.settings != (0, 0, 0) {
            doc.commit(Edit::Adjust(edits.settings));
        }
        for stroke in edits.strokes {
            doc.commit(Edit::Brush(stroke));
        }
        doc.baseline = doc.cursor;
        doc.replay();
        Some(doc)
    }

    pub fn begin(&mut self, x: f32, y: f32, radius: f32, hardness: f32, restore: bool) {
        self.finish();
        self.scratch.saved.fill(false);
        self.stroke = Some(Stroke {
            radius: radius.clamp(0.5, 250.0),
            hardness: hardness.clamp(0.0, 1.0),
            restore,
            points: Vec::new(),
            changed: false,
        });
        self.paint(x, y);
    }

    pub fn stroke_in_progress(&self) -> bool {
        self.stroke.is_some()
    }

    pub fn paint(&mut self, x: f32, y: f32) {
        let Some(stroke) = self.stroke.as_mut() else {
            return;
        };
        let point = if stroke.radius == 0.5 {
            (x.floor() + 0.5, y.floor() + 0.5)
        } else {
            (x, y)
        };
        if stroke.points.last() == Some(&point) {
            return;
        }
        let previous = stroke.points.last().copied().unwrap_or(point);
        stroke.changed |=
            self.scratch
                .segment(Arc::make_mut(&mut self.mask), stroke, previous, point);
        stroke.points.push(point);
    }

    pub fn finish(&mut self) {
        if let Some(stroke) = self.stroke.take().filter(|s| s.changed) {
            self.commit(Edit::Brush(stroke));
        }
        if let Some(settings) = self.pending.take() {
            if settings != self.settings() {
                self.commit(Edit::Adjust(settings));
            }
        }
    }

    fn commit(&mut self, edit: Edit) {
        self.history.truncate(self.cursor);
        self.history.push(edit);
        self.cursor += 1;
    }

    pub fn settings(&self) -> Settings {
        self.pending.unwrap_or_else(|| self.committed_settings())
    }

    fn committed_settings(&self) -> Settings {
        for edit in self.history[..self.cursor].iter().rev() {
            match edit {
                Edit::Adjust(s) => return *s,
                Edit::Reset | Edit::Reprocess(..) => break,
                Edit::Brush(_) | Edit::Refine(_) => {}
            }
        }
        (0, 0, 0)
    }

    /// While dragging a slider, preview each value and call finish once on release.
    pub fn preview_adjust(&mut self, sensitivity: i32, expansion: i32, feather: i32) {
        if self.stroke.is_some() {
            self.finish();
        }
        let settings = (
            sensitivity.clamp(-100, 100),
            expansion.clamp(-20, 20),
            feather.clamp(0, 30),
        );
        if settings != self.settings() {
            self.pending = Some(settings);
            self.replay();
        }
    }

    pub fn adjust(&mut self, sensitivity: i32, expansion: i32, feather: i32) {
        self.preview_adjust(sensitivity, expansion, feather);
        self.finish();
    }

    /// Replacing a cutout also discards undone strokes and undoable resets.
    pub fn has_history(&self) -> bool {
        self.can_undo() || !self.history.is_empty()
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > self.baseline
            || self.pending.is_some()
            || self.stroke.as_ref().is_some_and(|s| s.changed)
    }

    pub fn can_redo(&self) -> bool {
        self.cursor < self.history.len() && self.pending.is_none() && self.stroke.is_none()
    }

    pub fn undo(&mut self) {
        self.finish();
        if self.cursor > self.baseline {
            if matches!(self.history[self.cursor - 1], Edit::Reprocess(..)) {
                self.release_foregrounds();
            }
            self.cursor -= 1;
            self.replay();
        }
    }

    pub fn redo(&mut self) {
        self.finish();
        if self.can_redo() {
            if matches!(self.history[self.cursor], Edit::Reprocess(..)) {
                self.release_foregrounds();
            }
            self.cursor += 1;
            self.replay();
        }
    }

    pub fn can_reset(&self) -> bool {
        self.pending.is_none()
            && self.stroke.is_none()
            && (self.settings() != (0, 0, 0)
                || self.history[self.start()..self.cursor]
                    .iter()
                    .any(|e| matches!(e, Edit::Brush(_))))
    }

    pub fn reset(&mut self) {
        if self.can_reset() {
            self.commit(Edit::Reset);
            self.replay();
        }
    }

    fn start(&self) -> usize {
        self.history[..self.cursor]
            .iter()
            .rposition(|edit| matches!(edit, Edit::Reset | Edit::Reprocess(..)))
            .map_or(0, |i| i + 1)
    }

    fn replay(&mut self) {
        let settings = self.settings();
        let edge = self.edge().cloned();
        let automatic = self.active_segmentation().clone();
        let base = edge
            .as_ref()
            .and_then(|e| e.matte.as_deref())
            .unwrap_or(&automatic);
        self.scratch
            .adjust(base, Arc::make_mut(&mut self.mask), settings);
        // A global slider change never overrides a hand-painted correction.
        for edit in &self.history[self.start()..self.cursor] {
            if let Edit::Brush(stroke) = edit {
                self.scratch.saved.fill(false);
                let mut previous = stroke.points[0];
                for &point in &stroke.points {
                    self.scratch
                        .segment(Arc::make_mut(&mut self.mask), stroke, previous, point);
                    previous = point;
                }
            }
        }
    }
}

const TILE: usize = 64;

// Share one temporary mask between global filters and per-stroke opacity snapshots.
#[derive(Clone)]
struct Scratch {
    source: Option<Arc<GrayImage>>,
    pixels: Vec<u8>,
    saved: Vec<bool>,
}

impl Scratch {
    fn new(mask: &GrayImage) -> Self {
        let columns = (mask.width() as usize).div_ceil(TILE);
        let rows = (mask.height() as usize).div_ceil(TILE);
        Self {
            source: None,
            pixels: vec![0; mask.len()],
            saved: vec![false; columns * rows],
        }
    }

    fn adjust(
        &mut self,
        automatic: &GrayImage,
        mask: &mut GrayImage,
        (sensitivity, expansion, feather): Settings,
    ) {
        let (w, h) = (mask.width() as usize, mask.height() as usize);
        if sensitivity == 0 {
            let pixels = mask.pixels().len();
            mask.copy_from_slice(&automatic.as_raw()[..pixels]);
        } else {
            let gain = 2f64.powf(sensitivity as f64 / 25.0);
            let lut: [u8; 256] = std::array::from_fn(|i| {
                let x = i as f64;
                (255.0 * x * gain / (255.0 - x + x * gain)).round_ties_even() as u8
            });
            for (out, &input) in mask.iter_mut().zip(automatic.iter()) {
                *out = lut[input as usize];
            }
        }
        if expansion != 0 {
            filter(mask, &mut self.pixels, w, expansion, false);
            filter(&self.pixels, mask, h, expansion, false);
        }
        if feather > 0 {
            filter(mask, &mut self.pixels, w, feather, true);
            filter(&self.pixels, mask, h, feather, true);
        }
        if let Some(source) = &self.source {
            for (a, &limit) in mask.iter_mut().zip(source.iter()) {
                *a = (*a).min(limit);
            }
        }
    }

    fn segment(&mut self, mask: &mut GrayImage, stroke: &Stroke, a: Point, b: Point) -> bool {
        let (w, h) = (mask.width() as usize, mask.height() as usize);
        let r = stroke.radius;
        let left = (a.0.min(b.0) - r).floor() as usize;
        let top = (a.1.min(b.1) - r).floor() as usize;
        let right = w.min((a.0.max(b.0) + r).ceil() as usize);
        let bottom = h.min((a.1.max(b.1) + r).ceil() as usize);
        if left >= right || top >= bottom {
            return false;
        }

        // Overlapping dabs always use the original opacity of the stroke.
        let pixels: &mut [u8] = mask;
        for ty in top / TILE..bottom.div_ceil(TILE) {
            for tx in left / TILE..right.div_ceil(TILE) {
                let tile = ty * w.div_ceil(TILE) + tx;
                if self.saved[tile] {
                    continue;
                }
                self.saved[tile] = true;
                for y in ty * TILE..h.min((ty + 1) * TILE) {
                    let range = y * w + tx * TILE..y * w + w.min((tx + 1) * TILE);
                    self.pixels[range.clone()].copy_from_slice(&pixels[range]);
                }
            }
        }

        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx * dx + dy * dy;
        let falloff = r * (1.0 - stroke.hardness);
        let mut changed = false;
        for y in top..bottom {
            for x in left..right {
                let (u, v) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let t = if length == 0.0 {
                    0.0
                } else {
                    ((u * dx + v * dy) / length).clamp(0.0, 1.0)
                };
                let distance = ((u - t * dx).powi(2) + (v - t * dy).powi(2)).sqrt();
                if distance > r {
                    continue;
                }
                let coverage = if falloff == 0.0 {
                    1.0
                } else {
                    ((r - distance) / falloff).min(1.0)
                };
                let i = y * w + x;
                let start = self.pixels[i] as f32;
                let target = if stroke.restore {
                    self.source
                        .as_ref()
                        .map_or(255., |source| source.as_raw()[i] as f32)
                } else {
                    0.0
                };
                let value = (start + (target - start) * coverage).round() as u8;
                let previous = pixels[i];
                pixels[i] = if stroke.restore {
                    value.max(previous)
                } else {
                    value.min(previous)
                };
                changed |= pixels[i] != previous;
            }
        }
        changed
    }
}

// Write transposed rows, so the same sliding window handles both axes in linear time.
fn filter(input: &[u8], output: &mut [u8], width: usize, amount: i32, blur: bool) {
    let height = input.len() / width;
    let radius = amount.unsigned_abs() as usize;
    let mut extrema = VecDeque::<usize>::with_capacity(2 * radius + 1);
    for (y, row) in input.chunks_exact(width).enumerate() {
        extrema.clear();
        let (mut start, mut end, mut sum) = (0, 0, 0u32);
        for x in 0..width {
            if start < x.saturating_sub(radius) {
                if blur {
                    sum -= row[start] as u32;
                } else if extrema.front() == Some(&start) {
                    extrema.pop_front();
                }
                start += 1;
            }
            while end < width.min(x + radius + 1) {
                if blur {
                    sum += row[end] as u32;
                } else {
                    while let Some(&i) = extrema.back() {
                        if (amount > 0 && row[i] > row[end]) || (amount < 0 && row[i] < row[end]) {
                            break;
                        }
                        extrema.pop_back();
                    }
                    extrema.push_back(end);
                }
                end += 1;
            }
            output[x * height + y] = if blur {
                (sum as f64 / (end - start) as f64).round_ties_even() as u8
            } else {
                row[extrema[0]]
            };
        }
    }
}

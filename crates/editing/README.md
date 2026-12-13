# Mask editing

Run `cargo test --locked -p weedout-editing` from the workspace root. With
dependencies cached, add `--offline`. The tests use synthetic masks and RGB
pixels. They need no desktop, model weights or acceleration runtime.

Pass the original dimensions and one row-major byte per pixel to
`Document::from_alpha`. Brush coordinates and radius are in source pixels.
Call `begin` with restore set to false for erase or true for restore, then
`paint` for each additional point and `finish` on release. For sliders, use
`preview_adjust(sensitivity, expansion, feather)` and finish once per drag.
Adjustments always run before brush corrections.

`mask()` and `render(&rgb)` include live feedback. Rendering returns a new
full-size straight RGBA image and preserves hidden RGB. A size mismatch
returns `None`. To resume work, keep the original alpha and dimensions
alongside `edits()`, which includes only completed gestures. Pass them to
`Document::reopen` to replay corrections with a fresh undo history.

Model changes keep the most recent 2–32 segmentations, including their
refinements and gestures. The limit reserves three single-channel images per
segmentation (base, Alpha Matting and ViTMatte) against a 192 MiB budget.
At least one previous result remains undoable even when those two groups
exceed the budget. This estimate excludes strokes, working images and any
additional distinct solver results. Leaving a segmentation releases its
recomputable RGB caches. Undo and redo regenerate colors from retained masks.

The integration tests use literal alpha values from the reference editor's
clipped-window, soft brush and sensitivity cases. They check the rendered
bytes directly, before PNG encoding.

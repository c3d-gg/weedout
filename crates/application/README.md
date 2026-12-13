# Document sessions

Run `cargo test --locked -p weedout-application` from the workspace root.
No window, inference, Library or installed model is required.

- Pass an oriented RGB image to `Session::open`. Keep the active session if
  decoding fails. Process `photo()` and call `apply_mask` only for a successful
  result belonging to this photo. Use `open_image` to retain source transparency.
  Running again adds one undoable replacement, including on reopened projects.
  Undo restores the previous segmentation, edge settings and brush corrections.
- Use source pixel coordinates for `begin` and `paint`, or call `preview_adjust`
  while dragging an edge control. Read `mask()` for live feedback. Only
  `finish` commits the gesture. Call `cancel` on interruption. Undo and redo
  require an idle gesture. Each changed commit, undo or redo advances the revision.
- Use `export_png` with a new destination. For asynchronous work, snapshot
  with `start_export`, move the job to a worker for `write`, then always return
  its completion to `complete_export` on the originating session. Surface the
  returned error and let the user retry. The default write never
  replaces a file. Use `replace` only after confirming the selected path.
  Apply `on_background` to the job for a solid color. To copy, hold the
  job while reading `pixels()`, then drop it without marking a PNG saved.
  Processing and export exclude each other. Hold the export through the Save dialog.
- Recheck `close_decision` after each completion or gesture. Wait for an
  outstanding export, resolve a pending gesture, and ask before discarding
  unexported private work. Only a successful export of the current revision
  allows closing private work without a warning.

## Library

Use `Library::new(directory)` with an existing Weedout directory. Pass the
display filename and oriented image to `import` for an autosaved
session. Use `entries` for project IDs, names and revisions and `reopen(id)`
to load a saved session. The versioned project contains the RGB pixels,
source transparency, automatic alpha, optional matte, adjustment settings,
finished brush paths and the segmentation model and device when known.
It replays edits as a new undo baseline without invoking processing.

After import and each commit, call `start_save`. Move the job out of the
workspace lock for `write`, return its completion to `complete_save`, then
call `start_save` again until idle. The latest committed document is the
queue. A preview never replaces that document. A failed write pauses the
queue until `retry_save`. Show the reason before allowing explicit discard.
Wait for unfinished saves and exports before closing or replacing the photo.
Writers lock a stable `.weedout.lock` sibling while checking and publishing a
revision. On conflict, export the in-memory edits before reopening the project.

A gesture holds a working copy of the editing document, including mask buffers
and history, until finish or cancel. Export snapshots allocate full-size RGBA.
Keep these operations off the window thread.

## Background removal

Keep one `Processor::catalog(lite_path, general_path, portrait_path, cuda_dir)` on a worker.
Use `preload_model(id, mode)` or let the first request load the weights.
Pass `SegmenterId::Lite`, `SegmenterId::General` or `SegmenterId::Portrait` to the processing job with
`job.with_model(id)` after `Session::start_processing(mode)`. Lite is the default.
A switch evicts both device sessions. File size or timestamp changes trigger
fresh verification. A removed file can still serve its warm session.
`last_model()` and `last_device()` follow the displayed segmentation through
undo, redo and reopen. A save captures both with the committed mask. Projects
without provenance and externally supplied masks return `None` for both.
Saved CPU fallbacks retain the device category. Diagnostic text stays in memory.
`job.run(&mut processor, report)` reports model preparation and segmentation.
CPU only reports `Device::Cpu`. Automatic attempts `Device::Cuda` and retries
on `Device::CpuFallback(reason)` if needed. Show the reason during
processing and retain it via `Session::last_device()` after completion.

Check `session.accepts(&progress)` on the active document before showing an
event. Return the completion to that document with `complete_processing`.
Silently discard `ProcessingError::Obsolete`. Only a current, successful
result replaces the mask. Display other errors using their safe messages.
The job shares the immutable original photo and holds no session lock.

Run `cargo test --locked -p weedout-application` without models or a window.
The offline tests substitute CPU inference and exercise the real missing-file
path. See the processing crate for real-model checks.

## Edge edits

Model processing applies Decontaminate to each new segmentation as its
baseline. An externally supplied mask starts in Standard. The baseline is
saved with the edits so reopening an untouched cutout keeps it uncorrected.
Use `last_run()` for elapsed time and device details of the displayed run.
Undo and redo restore this information. Reopened projects have no run timing.

Use `start_refinement` on the session and run the job with a reusable
`Matting` worker. Return it through `complete_refinement`. An obsolete or
failed completion leaves the document and undo history untouched.
Use `foreground()` for the cutout and `photo()` for original comparisons.

For offline replay, store the original RGB alongside both parts of
`committed_edits()`. The segmentation stays unchanged. The serialized edits
include the selected cleanup mode, optional full-size matte, slider values
and brush strokes. A pending preview never enters this snapshot.
`Document::reopen` reconstructs foreground colors locally on first use.

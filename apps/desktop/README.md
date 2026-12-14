# Desktop interaction checks

From the workspace root, run `pnpm --filter @weedout/desktop test:ui`.
This builds the production frontend and uses installed Edge headlessly
with a temporary loopback Vite preview. To use installed Chrome instead,
set `UI_BROWSER=chrome`. No extra browser download is required.

The test exercises keyboard focus, dismissal, pointer and keyboard comparison,
button states and reduced motion at 100%, 125%, 150% and 200% device scale.
At 125% and 200%, the suite also exercises Library, model setup, processing
and export with simulated desktop commands, including failure and retry.
Clipboard writes are simulated to preserve the system clipboard and force
the denied and pending states. Check real clipboard access and physical
monitor changes separately in the packaged desktop app.

Use Ctrl+O on Home to open a photo or in the editor to **Replace** it.
Replacement uses the current import preference and asks before discarding
unsaved work. Press Escape to go Home and **Resume edit** to return.
In the editor, Ctrl+Z undoes an edit,
Ctrl+Y redoes it and Ctrl+S saves a PNG. Escape dismisses a dialog, cancels
a tag draft or returns from the editor to Home. Tab moves between controls.

## Review fixes · #39 · Windows, 2026-12-14

- The full Edge suite with simulated Tauri commands passed. Closing setup
  during a download now leaves Home on the installed recommendation or a
  successful selection. Journeys cover keeping a working model, changing the
  choice mid-transfer, reopening Manage models before completion, and blocking
  overlapping single and batch requests in either direction.
- With NVIDIA selected, both agreement links and **Accept both and download**
  appear on the initial action and on retry. A failed NVIDIA transfer retried
  without repeating a successful Portrait download. A refinement failure
  opened the correct model even when its message omitted the model name.
- The offline WebView2 Home, Models and Library journeys passed in a separate
  test build with simulated hardware advice and GPU detection disabled.
  Temporary profiles used synthetic images, missing weights and a damaged
  model. The Home journey waits for Settings to close before opening a file.
  No shared clipboard, personal Library, real transfer or GPU run was used.
- `pnpm check` passed with opt-in tests skipped and zero Svelte
  diagnostics. Rust formatting and the clean source inventory passed.

## Integrated workflow review · #51 · Windows, 2026-12-14

- **Passed** `pnpm check` (opt-in tests skipped,
  zero Svelte errors or warnings) and `cargo fmt --all -- --check`.
- **Passed** the Edge desktop suite with simulated Tauri commands. Setup covered
  all five downloads, skip and replay, changing totals, cancellation, partial
  failure and retry, active model stability and removal. A delayed update check
  completed between Undo and Redo without replacing the edit.
- **Passed** all 12 model and edge selections with simulated processing. The
  private journey checked CPU fallback, keyboard comparison, mask erase and
  undo, a solid #2266cc PNG request during mask inspection, absence from recents,
  explicit save, filename filtering and reopen.
- **Passed** the offline WebView2 Library journey below and `node tests/models.mjs`
  from the desktop directory with no download flags. Temporary profiles used
  synthetic projects, missing weights and a damaged model. Checks covered
  failed repair, confirmed removal, storage reconnect, save retry and a
  corrected private mask saved and reopened after restart. WebView2 checked
  Save PNG availability. The Rust retention test wrote transparent and solid
  PNGs and checked their pixels.
- **Visual review** compared Home and editor screenshots at 1200 × 760 and
  512 × 384 CSS pixels at both 125% and 200% against the combined concept.
  The desktop import area and five overlapping recents sit left of Processing.
  Compact views scroll to export and Processing below the canvas. Expanded
  brush controls, wrapped fallback text, thin rounded scroll thumbs and
  keyboard focus remained visible when scrolled into view. The suite also
  checked long descriptions, focus return, transitions and reduced motion.
  Source and build inspection found no prototype switcher, demo reset,
  sample products or hard-coded device examples in the production UI.
- **Regressions fixed** after reproducing lost focus on Save to Library and
  a left-aligned compact Processing panel. Thumbnail tests now wait for a
  source before decoding lazy images.
- **Skipped** real downloads and updates, real-weight inference and reference
  comparisons, GPU execution, physical input and display changes, native file
  dialogs, system clipboard and Linux checks. The #37 real-model matrix
  remains opt-in.

## Ubuntu native input

From the source root on a disposable Ubuntu machine, run
`bash apps/desktop/tests/linux-input.sh /absolute/path/to/extracted-folder`
with a trusted portable build. In addition to the Ubuntu package test
prerequisites, provide Bubblewrap with user namespaces enabled, JWM,
xdotool, xprop, setxkbmap, Russian and US XKB layouts and GTK 3
introspection. The script creates a private
network namespace, Xvfb display, D-Bus session and temporary home.
Run the shell wrapper only. It drives a synthetic GTK source, Ctrl+V,
the file picker, invalid inputs, Library saves and private close choices.
It needs no model. It does not cover Wayland or clipboard export.

Each launch has its own Linux child subreaper. After closing the window,
the journey waits up to ten seconds for Weedout and its adopted descendants.
A timeout, nonzero exit or signal fails the journey. The supervisor logs and
ignores SIGKILL for a process named exactly `bwrap` only when Weedout exits
with status zero. All other helper failures still count.

The supervisor must observe a WebKit web process exit. A missing exit means
coverage is incomplete. The original parent may have reaped the helper
before the supervisor could adopt it. Network helper exits are checked when
observed. Check both shutdowns. A single clean run cannot rule out an
intermittent crash. Repeat the shell command with the same build.

## Windows header and placement

Drag the empty header or the Weedout wordmark to move the window.
Double-click there to maximize or restore. The Close button follows the
same protections as Alt+F4. Ubuntu keeps its native window controls.

Windows remembers the normal bounds and maximized state in
`%LOCALAPPDATA%\gg.c3d.weedout\window-v1.json`. Bounds use logical pixels rebased to the monitor origin.
Windows translates the saved workspace rectangle before Weedout fits
the outer frame to the current work area. A missing display falls back to the
primary display. A damaged file falls back to the default size.
Setting `WEEDOUT_LIBRARY_DIR` disables the default placement file.
Set `WEEDOUT_WINDOW_DIR` to a temporary folder to test restarts in isolation.

Finish `pnpm check` before building the smoke executable. Cargo tests can
replace it with a build that expects the development server.
After `pnpm smoke`, run `pnpm --filter @weedout/desktop exec node tests/window.mjs`
to exercise the Windows controls, keyboard activation, normal and maximized
restarts, closing while minimized, damaged settings and a missing display.
The test compares physical bounds across restarts on each attached display
and after moving a window during discard confirmation. For native coverage
of different scaling or left and top taskbars, run it with those layouts.
Check physical dragging and edge resizing separately.

## Retention and recovery

New profiles start in private mode. Changing **Save imports to Library** in
**Settings → General** also updates Home and persists across restarts.
Home can resume the current private
photo in memory. Closing or replacing it prompts before discarding unexported
work. The Library setting applies to the next import, including drops and pastes.
The active photo keeps its own retention choice.

By default, saved projects live in `%LOCALAPPDATA%\gg.c3d.weedout\library-v1`.
For isolated runs, set `WEEDOUT_LIBRARY_DIR` to a dedicated temporary folder.
Wait for **Saved to Library** before closing. If a write fails, reconnect the
storage or resolve the reported problem and choose **Retry save**. Exporting
a PNG preserves the rendered result but leaves a failed project save pending.

Home shows up to five recently saved or updated Library projects. Hover or focus
a thumbnail to see its name, then activate it to reopen the project. Private
imports stay out of this stack. Open **Library** or **View library** to
search filenames, combine favorite and tag filters, or
edit comma-separated tags. Clear the tag field and save to remove all tags.
**Remove** asks before deleting a saved edit and leaves the original file
alone. If the edit is open, it stays in memory as a private photo.
Return Home and choose **Resume edit** to continue working.

In **Library storage**, type the full path of an existing parent folder or
choose **Browse…** on Windows. Cancelling the picker preserves the typed
path. Confirm with **Use folder** to switch.
Weedout creates or reopens its own marked **Weedout Library** subfolder.
Switching changes the browser and future imports. Existing projects stay
in place and an open edit still saves to its original location. Choose
**Use default** to return. Reconnect an unavailable drive before retrying.
Keep the folder together, including the marker and per-project label files.

For the offline Windows journey, build the frontend and run
`cargo test --locked -p weedout --features custom-protocol --test retention desktop_library_journey -- --ignored`.
It launches WebView2 with synthetic projects, missing weights and isolated
profiles. It checks a failed startup preload, retrying a saved Portrait cutout
under a General preference, unknown model information, and saved pixels after
a disconnect and retry.

## Photo inspection

Drag the photo to pan and use the wheel to zoom at the pointer. With the
canvas focused, use arrows to pan, + or - to zoom, and 0 to fit. Zoom is
relative to fit. **Cutout** shows the full result. Choose **Compare** and
drag the divider or tab to it and use the arrow keys. Home shows the cutout
and End shows the original. **Mask** shows opacity in grayscale. Switching
views keeps the zoom, pan and divider position without changing the edit.

The UI suite checks the editor with a simulated binary import at 320 × 240
and runs a generated pair of previews through the same viewport in Vite.
It checks pixels at four display scales, resizing, a simulated scale change,
pointer capture loss and comparison limits. No model or photo is needed.

## Correcting a cutout

Choose Erase or Restore to work on the whole cutout. Set Diameter to
1–500 source pixels and Hardness to 0–100%. The defaults are 64 px and 80%.
Hardness sets the fraction of the radius painted at full strength. The rest
fades linearly to the edge. A 1 px brush snaps to the source pixel under
the pointer. Each stroke keeps its settings through undo, redo and reopen.
The ring follows zoom, and the arrow keys still pan while
the canvas has focus. Choose Pan to drag without painting. Undo and Redo step through completed changes.

On reduced previews, pressing the brush requests one patch of current and
source opacity around the starting point (up to 768 × 768 source pixels,
1.125 MiB). Partial coverage waits for that reply and replays movement
locally. Beyond the patch, or if the read fails, partial coverage uses
sampled preview opacity and may differ from the committed edge. Pointer
moves never request pixels. The patch expires with the gesture.

Releasing the pointer sends one
batch of source coordinates to Rust, which replaces the preview with the
committed mask rendered at preview size. An interrupted drag is discarded.
The UI suite checks this at four display scales. The WebView2 inference
test below also exercises erase, undo, redo and restore on a CPU cutout.

## Edges

After removing a background, open **Edges**. Sensitivity adjusts partial
opacity. Expansion grows or shrinks the mask in source pixels. Feather
softens the boundary. Release a slider to commit one undoable edit.
Brush corrections remain above these controls.

**Reset Mask** clears brush corrections and returns all three sliders to zero.
It keeps the current cutout and edge treatment without running the model again.
Choose **Undo** to recover all corrections in one step, or **Redo** to reset again.

**Clean edges** (Decontaminate) is the initial default. It removes background color from the foreground on CPU using the
cached segmentation. **Standard** restores the original colors and base
mask. Neither option needs a model. **Soft edges** (Alpha Matting) uses the original segmentation
and photo to refine translucent edges on CPU, then cleans foreground colors.
It needs no download and stops at one million uncertain pixels or 1,500 solver
iterations. If it fails, try **Clean edges**. **Fine detail** (ViTMatte) estimates a new alpha
from the source photo and cached segmentation before CPU cleanup. A failed
attempt keeps the last cutout. The editor shows the original dimensions, elapsed processing time and
device for each stage, including any CPU fallback reason. Cached segmentation
retains the device of the original run. Switching edges replays the sliders
and brush strokes even after the segmenter has been removed. Reopening a saved
cutout does not invent timing or device information.

### Fine detail availability

Weedout cannot download or repair ViTMatte while rights for the ONNX
conversion remain unresolved. Choose **Standard**, **Clean edges** or
**Soft edges** to remove backgrounds without it. **Models → ViTMatte**
checks an existing `vitmatte.onnx` offline. Weedout verifies its size and
SHA-256 before inference. Removing it disables Fine detail until you
restore a verified copy. `WEEDOUT_WEIGHTS` overrides only Lite.

- **Implementation.** Hust Vision Lab publishes [ViTMatte code under MIT](https://github.com/hustvl/ViTMatte/blob/main/LICENSE).
- **Checkpoint.** The [Small Distinctions-646 card](https://huggingface.co/hustvl/vitmatte-small-distinctions-646/blob/6a0e75d7214b01f4d1163ede0f15b23afbbd480b/README.md)
  lists Apache-2.0. That card revision does not establish which checkpoint
  bytes the exporter used.
- **Conversion.** [rembg PR 846](https://github.com/danielgatis/rembg/pull/846)
  describes a fixed 1024 × 1024 input. GitHub reports [release asset 517615076](https://api.github.com/repos/danielgatis/rembg/releases/assets/517615076)
  as `vitmatte-small-distinctions-646.onnx`, 114,423,212 bytes, SHA-256
  `d232841ac9d9657df3e62f6c92ed425ee25df18d337245cd8b903fc1ba183631`.
  The PR does not establish the exact checkpoint revision and hash,
  exporter script and version, dependencies, remaining settings or changes.
  Before enabling acquisition, verify those inputs and the resulting digest,
  review permission for this export and provide applicable licenses,
  attributions, modification notices and any required NOTICE text.
- **Dataset.** The [Distinctions-646 authors](https://github.com/yuhaoliu7456/CVPR2020-HAttMatting)
  describe public access and requests for academic or noncommercial use.
  Dataset access terms alone establish neither a ban on inference nor
  clearance for commercial use of these weights.

Weedout does not package or mirror the weights.

### Testing edge modes

On Windows, run the embedded build with
`pnpm --filter @weedout/desktop exec node tests/models.mjs --offline-switch`
from the workspace root. Set WEEDOUT_WEIGHTS to Lite and WEEDOUT_MATTE to
ViTMatte. The journey removes its temporary Lite copy before changing edges.
It checks missing-model recovery, optional ViTMatte retry and CPU fallback.
For a synthetic four-mode PNG comparison, set ORT_DYLIB_PATH and WEEDOUT_MATTE
and run `cargo test --locked -p weedout-application --test refine all_edges -- --ignored`.

For the separate real CPU test, set ORT_DYLIB_PATH and WEEDOUT_MODEL_DIR
to the trusted runtime and directory containing both installed weights.
Set WEEDOUT_FIXTURES to a directory with fine.png and translucent.png.
Run `cargo test --locked -p weedout-application --test refine real_edges -- --ignored`.
For the Windows inference test below, set WEEDOUT_MATTE to the verified
file to exercise installation status and retry with a temporary copy.

## Home and import

Run `pnpm smoke` at the workspace root to build the embedded debug app,
then `pnpm --filter @weedout/desktop exec node tests/home.mjs` on Windows.
The test launches that app with an isolated profile and temporary debugging
port. It drives WebView2 with generated images, intercepts the file chooser,
simulates cancellation, dispatches file drags and synthetic paste events,
and checks keyboard resume and preview dimensions. Check the Windows picker,
Explorer drag and real clipboard formats separately on a test desktop.

Home uses WebView2's file input and native HTML drag events. Tauri's path
drop handler is disabled so Windows delivers files to the webview. Paste
requires an image exposed as a file by the clipboard event. The frontend
passes encoded bytes through raw IPC. Rust decodes and orients the photo on
a worker, creates a PNG preview up to 1536 pixels per side, then replaces
the active RGB session. The preview retains source transparency. The input
limit is 64 MiB encoded and 256 MiB decoded. Home and Resume share the same
preview URL and Rust session.

## Switching models

On Home, **Processing** sets the model and edge treatment for new photos.
Choose General for objects and scenes, Portrait for people, or Light (General Lite)
for lower memory use. GPU tries acceleration with automatic CPU fallback.
CPU only skips acceleration. **Manage models** opens Settings for downloads.

In the editor, **Next model** runs the selected segmenter immediately and remembers it for
new photos and startup preload. The Models tab changes the default for
new photos independently. **Showing** identifies the current cutout and device.
A reopened project starts **Next model** at the saved segmenter and shows
the saved edge treatment. Reopening leaves the new-photo preference alone.
Projects without model information show **Model unknown**. In that case the
new-photo preference supplies only the next request. Editing and PNG export
use the saved masks without loading weights. A new segmentation includes the selected edge treatment in the staged preview.
ViTMatte loads only for Fine detail.

If a preference no longer identifies a segmenter, Home names the replacement.
If the selected weights are missing, open **Models** for setup or select
another model. A failed preload does not prevent opening a saved project.

Changing models, Run again and Retry ask before replacing corrections or an
edge treatment. Cancel keeps the selection and history. Undo restores the old
result, including its corrections. A failed switch leaves the displayed cutout
available for editing and export. Open Models from the editor to inspect the
failed model, install or repair it, then retry. Export waits for the selected run and its preview.
The editor decodes the staged PNG before accepting the replacement and
scheduling autosave. If the commit reply is lost, it checks which result
Rust accepted before enabling edits or export. History keeps the most recent
2–32 segmentations depending on [image size](../../crates/editing/README.md).
Saved projects retain known CPU fallback causes as codes. Older projects
without a reason and unrecognized diagnostics show the reason as unavailable.

On Windows, run `node tests/models.mjs --offline-switch` from the desktop
directory with an embedded build, WEEDOUT_WEIGHTS pointing to Lite and
ORT_DYLIB_PATH set. This copies Lite into a temporary profile and tests
missing Portrait and General, cancellation, reprocessing and undo on synthetic pixels.

## Offline processing

Before launch, set `ORT_DYLIB_PATH` to the absolute path of a trusted
[ONNX Runtime 1.26 CPU library](../../crates/processing/README.md).
Choose **Manage models** or press Ctrl+M from Home or the editor to open
**Settings → Models**. Browse installed and
available segmenters or optional ViTMatte refinement. Choose Portrait
(972,666,916 bytes) for people and headshots. **Use for new photos**
sets the default for future opens and startup preload. Browsing, downloading
and changing this default leave the current photo and its edits alone.

We recommend General (972,666,916 bytes) with at least 16 GiB of physical
memory (rounded to the nearest GiB) and either eight available CPU threads
or an eligible NVIDIA GPU and driver in Automatic. CPU only ignores GPU
eligibility. With less or unknown memory, or neither compute option, we
suggest Lite (224,005,088 bytes). These are advisory thresholds. Eligibility
doesn't establish CUDA execution. Check the device reported during processing.

Open **Manage models** from Processing. **Verify** and **Rescan** check files
offline. Installed storage counts managed weights and extracted NVIDIA files,
including damaged files. Downloads use archive or model sizes. Shared and
external files are excluded. Confirm removal after reviewing the space estimate.
If files are busy, finish processing or restart with preloading off and retry.
Removing the default model switches new photos to another verified model when
available. Saved edits still open, edit and export without any weights.

**Repair** replaces damaged segmentation weights
only after verification. Reopen Models to see progress or a transfer failure.
Rescan clears the previous transfer error and checks the current installation.
If the catalog fails to load at startup, preload is skipped and the saved
choice is preserved for validation when the catalog becomes available.
NVIDIA setup is optional and requires accepting both agreements.
Review the segmentation model source, usage notices and SHA-256, then
choose **Download** to fetch that file from the displayed rembg release.
Cancel stops the transfer. Retry starts from scratch. Only a complete file
with the expected SHA-256 replaces the model in
`%LOCALAPPDATA%\gg.c3d.weedout\models`. After setup, choose Retry on an
open photo or Remove background on a new one, even offline.

For isolated storage set `WEEDOUT_MODEL_DIR` before launch. An explicit
`WEEDOUT_WEIGHTS` file overrides Lite and disables Lite downloads only. Restart
after changing environment variables. Weedout never searches other installs.

### Storage after an update

On Windows the default data folder is `%LOCALAPPDATA%\gg.c3d.weedout`.
Models use stable filenames under `models`. NVIDIA packages are extracted
under `cuda12-v1`. A verified replacement takes the same path, so app upgrades
do not create per-release copies of model weights. Use Settings → Models to
review installed sizes and confirm removal of components you no longer need.

Normal completion, cancellation and failed verification dispose of temporary
files. After a crash, startup checks the two default folders in the background,
including on the first run after updating. It removes only Weedout staging
files at least 24 hours old that it can exclusively open and lock. It skips
links, active transfers, older unmarked temp files, installed components and
the Library. Any model, weights, CUDA or Library path override disables this
automatic check. Cleanup failures do not block editing.

After building the embedded app, run
`pnpm --filter @weedout/desktop exec node tests/models.mjs` for a fresh
offline status check, failed repair and confirmed removal. The test sends Ctrl+M to the isolated
WebView before any click. It waits for the first render because WebView2
occasionally reported focus but delivered no keydown immediately after the
Models button appeared. This checks WebView input. Physical keyboard routing
through Windows still needs a manual check.

With `WEEDOUT_GENERAL` pointing at the pinned ONNX
and `ORT_DYLIB_PATH` set, append `--offline-general` to run CPU inference
with an isolated copy of General as the only model. Use `WEEDOUT_PORTRAIT` and
`--offline-portrait` for the corresponding Portrait-only check. Append `--download` to exercise cancellation, retry,
verification and CPU inference after restart with WebView DNS blocked and
an unreachable HTTPS proxy. The test removes its temporary model directory.

Open the lower-left **Settings** gear from Home or the editor. In **General**,
choose Automatic or CPU only and optionally preload the model at startup.
Preloading uses extra memory to speed up the first cutout. **Updates** shows
the installed version and the last check result for that version. Use **Check now** to check
GitHub Releases for a newer stable portable package for this platform.
Startup checks and automatic downloads are independent opt-ins, both off by
default. With both enabled, a startup check saves newer archives to Downloads.
The app verifies the size and SHA-256 digest reported by GitHub, reuses a
matching archive and never overwrites a different file. This checks integrity
against GitHub, not a separate publisher signature. Close Weedout and extract
the entire verified package into a fresh folder to install the new version.
The editor never installs an update or restarts itself. Escape returns
to the previous screen with the active edit intact. The WebView saves preferences
locally. The device selector beside Remove background updates the same choice.
Automatic tries CUDA on Windows x64 and explains any CPU fallback. CPU only
skips CUDA. The app reports preparation and inference and reuses loaded sessions.
See [NVIDIA setup and hardware checks](../../crates/acceleration/README.md).
Home stays available during inference. A new photo can queue behind a running
cutout, and replacing the photo discards the previous job's result.
A failed retry leaves the previous cutout visible. The original and cutout
use separate PNG blob URLs at the same preview size. Full-size RGB and
alpha stay in Rust.

After `pnpm smoke`, run
`pnpm --filter @weedout/desktop exec node tests/home.mjs --inference`
from the workspace root with both variables set. This Windows test starts
with a missing model, copies the weights into its isolated test profile,
retries, switches photos mid-run and checks the new transparent preview.
Without the flag it stops after checking missing-model feedback and retry.

## Windows and Linux export

After processing, choose Transparent or Solid color and select **Save PNG**
or **Copy image**. Both use the committed source-size cutout, independent of
the viewport and comparison divider. Copy replaces the system clipboard.
On Linux, Weedout offers `image/png` through GTK. Paste before closing the app.
Clipboard copies are temporary. Copy leaves the private discard prompt in place. Only a successful PNG write covers
the exported revision. Neither operation saves a project.

Save uses a native picker. Existing PNGs require a separate confirmation
with No or Cancel selected by default. Cancel or retry without losing edits. During
export, wait for the result before closing or returning Home.

On Linux, run `cargo test --locked -p weedout --test destination --test clipboard_png`
to check Zenity decisions and clipboard PNGs with simulated desktop services.
Run native dialog automation in an interactive Windows session with
`cargo test --locked -p weedout --test save -- --ignored`. It selects
a temporary PNG and exercises cancellation and both overwrite decisions.
The opt-in clipboard test (`cargo test --locked -p weedout --test clipboard -- --ignored`)
requires permission to create a separate window station and desktop.
It aborts if isolation fails. Never run clipboard writes on a personal
clipboard as a fallback. The desktop UI suite simulates export IPC.

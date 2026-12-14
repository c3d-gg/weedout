# Offline editing workflow

**Performance acceptance remains open.** The Windows startup and idle RAM
exceptions covered v0.1.0 only. No exception is assumed for v0.1.1.

## v0.1.1 stabilization · 14 December 2026

For [#15](https://github.com/c3d-gg/weedout/issues/15), rehashed and
extracted the [published and candidate Windows ZIPs](AUDIT.md) into separate
empty directories. Compared v0.1.0 (`457b91f`) and the #22 build
(`87f10a5`) with GPUI `6f0e3fa` on one Windows 11 x64 host, Ryzen 7 5700X,
RTX 5070 Ti, driver 621.47. Scope is Lite, Standard edges, transparent PNG.
See [reproduction](#repeating-the-comparison) for the exact runtime and model
hashes. Rechecked Lite and all 33 CUDA files. Both extracted copies of
`onnxruntime.dll` matched the CPU digest in the reproduction table. Both copies of
`onnxruntime_providers_shared.dll` had SHA-256
`679ca9a81354d15e150f885a3ce1b52e08e05d2f7e8d8cb5fab32be1f1f9eecb`
(cross-package agreement only). Both CPU probes used the absolute path to
the candidate's main DLL via `ORT_DYLIB_PATH`, without a per-process hash
check. CUDA runs cleared that override with `MATCH_VERIFY=1`. Used
fresh app profiles, disabled preload and retention, blocked external WebView
DNS and background networking and set a closed loopback HTTPS proxy.
No downloads or clipboard input. This tests cached offline use without a
host-wide network block.

GPUI provides the engine baseline (including engine process peaks) and a
desktop Home and idle baseline only. Desktop cutout, Save, interaction and
peak memory were measured on the two Weedout packages only. There is no
GPUI desktop comparison for those measures.

### Timing boundaries

* **Engine.** `git diff 457b91f 87f10a5 -- crates Cargo.toml Cargo.lock`
  shows only the desktop package version in the lockfile. Use one common
  engine series built from `87f10a5` for these identical inputs. These
  measurements do not time either packaged executable. Build both release
  probes from kit `b8a0f04` in separate empty targets, Rust 1.100.1 MSVC.
  In the candidate driver select Lite with `run_with_edge` set to Standard,
  check the adopted edge and device, and use `Export::encode_png`. Run
  `paired/run.py 1 6 cuda cpu` with `MATCH_VERIFY=1`, a shared scratch CUDA
  cache and candidate first on odd rounds. Check five device reports per
  process. Time GPUI `Sessions::process` against `start_processing` through
  `run_with_edge(Standard)` and `complete_processing`. Time GPUI render
  through `export_png` against `start_export` through PNG encoding to an
  empty memory cursor. Exclude prime, decode, previews and disk. Keep the
  post-large brush exercise. Report change between medians and median
  within-pair change. Either over +5% is a miss.
* **Engine peaks.** In `paired/run.py` open a fresh Windows PDH query before
  each spawn. Until exit, sum psutil RSS over the root and recursive children.
  Separately sum `GPU Process Memory(*)\Dedicated Usage` large integer values
  whose instance PID (second underscore-separated field) belongs to that
  tree. Skip vanished processes and sleep 100 ms between collections. Keep
  independent maxima per process run, divide bytes by 2²⁰ and take medians
  by device and build. Dedicated usage measures residency.
* **Desktop.** Use the [desktop procedure](#desktop-procedure), selecting
  Standard before Remove background. Start immediately before Playwright's
  Remove background click and stop when Cutout ready is visible. Verify
  Showing … CUDA separately afterward. Time the Save PNG click the same
  way through visible `PNG saved.`, including the process-owned dialog and
  disk. Count PNGs and brush patches separately. Measure response
  body reads after headers and blob URL creation to image load. Neither
  captures the full command. Sample tree working sets and dedicated GPU
  residency by PID about every 100 ms plus collection overhead. Shared pages
  may count repeatedly and short peaks may be missed.
* **Home proxies.** Start both clocks immediately before spawn. In a
  disposable GPUI copy apply the kit's idle instrumentation. Redirect
  settings, Library, models and CUDA to scratch, seed tour-seen and preload
  off and use the same Lite and CUDA files. After hardware discovery,
  require a nonmodal render with empty, enabled import. Signal via file
  after two nested frame callbacks. Stop on marker detection (1 ms polling).
  The packages include CDP attachment, Playwright waiting for visible
  Select image and two animation callbacks. Stop before querying scale and
  viewport. The driver does not check discovery or enabled import at this
  endpoint. Neither proxy measures first presentation.
* **Idle.** Anchor GPUI to marker detection, sampling working sets at 28,
  29 and 30 s. Report the last sample and read dedicated GPU once afterward.
  For packages write a ready file after the viewport queries and wait 31 s.
  Use the first monitor sample ≥30 s after that file's modification time
  and query private working sets then. Both anchors follow readiness.

### Shared engine results

**Warm inference and export remain open.** The original six pairs per device
include compiler activity and uneven load. Neither pooled statistic exceeded
+5%, but only 0/6 CPU and 1/6 CUDA pairs qualified as quiet. The separate
follow-up below found a quiet CUDA miss.

All 96 original full-size outputs matched expected dimensions, source RGB
including hidden colors and device-specific alpha. No fallback. Repeated
PNGs within each build and device were byte-identical. The table includes
all original pairs, GPUI → Weedout in ms followed by the two changes above.

| Device and case | Warm ms | Change % | Export ms | Change % |
| --- | ---: | ---: | ---: | ---: |
| CPU small | 6341.45 → 6447.78 | +1.68 / +2.15 | 0.3042 → 0.2439 | −19.84 / −15.75 |
| CPU large | 6337.51 → 6514.87 | +2.80 / +1.57 | 43.2794 → 35.0152 | −19.09 / −15.07 |
| CPU fine | 6211.35 → 6317.41 | +1.71 / +0.69 | 4.2106 → 2.8681 | −31.89 / −31.56 |
| CPU translucent | 6521.41 → 6256.59 | −4.06 / −1.34 | 2.3680 → 1.6053 | −32.21 / −30.15 |
| CUDA small | 280.65 → 278.57 | −0.74 / +0.31 | 0.2107 → 0.1484 | −29.58 / −22.01 |
| CUDA large | 317.44 → 308.71 | −2.75 / −1.04 | 36.9976 → 23.8755 | −35.47 / −26.71 |
| CUDA fine | 283.47 → 275.85 | −2.69 / −3.12 | 3.0894 → 2.0158 | −34.75 / −36.87 |
| CUDA translucent | 279.74 → 273.49 | −2.23 / −0.19 | 1.7597 → 1.2363 | −29.75 / −30.89 |

Median prime took 10.86 → 11.36 s CPU and 7.44 → 7.68 s CUDA. CUDA pair 1
took 17.25 → 23.57 s while the shared cache was still growing. Median peak
tree RSS was 6104 → 6203 MiB CPU and 1382 → 1383 MiB CUDA. Median dedicated
GPU peaks were zero CPU and 6564 → 6132 MiB CUDA.

#### Load and pair selection

Before each spawn require host CPU ≤20% over 0.5 s, no observed compiler,
GPU utilization ≤20% and GPU usage <6000 MiB. During each process check
for rustc, link, cl, lld-link, clang and rust-lld at each peak sample.
Hits count samples with any such process, without locating it within a
timed operation. Zero hits cannot exclude activity between samples.

| Original probes | Pre-spawn CPU | Host CPU over process | Estimated outside CPU | Compiler hits by pair (GPUI / Weedout) |
| --- | --- | --- | --- | --- |
| CPU | 6.1–18.9% | 53.4–73.9% | 16.30–39.92% | 2 (4 / 6), 3 (7 / 4), 4 (6 / 0) |
| CUDA | 12.1–19.7% | 14.4–35.4% | 7.70–29.11% | 3 (3 / 0) |

Estimate outside CPU from spawn through exit detection by subtracting
100 × last sampled root user and system seconds / elapsed seconds / logical
CPU count from host CPU percent. Sampling overhead and uncaptured final
ticks affect the estimate. Quiet requires zero compiler hits, both outside
estimates ≤15% and a difference ≤5 percentage points. Only CUDA 6 qualified
(12.59 → 7.70%). Its small warm time was 237.26 → 236.36 ms (−0.38%).
All eight checks were within target in this pair.

Restricting the original series to complete pairs without compiler hits
leaves CPU 1, 5, 6 and CUDA 1, 2, 4–6. These are still load-sensitive.
Changes below are between medians / median within pairs, in percent.

| Case | CPU warm | CPU export | CUDA warm | CUDA export |
| --- | ---: | ---: | ---: | ---: |
| Small | +1.50 / +4.37 | −8.63 / −4.44 | −0.75 / −0.38 | −25.72 / −16.18 |
| Large | −2.74 / −2.72 | −15.50 / −15.50 | −6.64 / −1.24 | −31.43 / −24.80 |
| Fine | −5.00 / −0.15 | −25.74 / −32.80 | −0.68 / −1.40 | −27.34 / −34.84 |
| Translucent | +0.25 / −0.13 | −33.14 / −29.00 | −4.23 / −0.21 | −28.41 / −30.99 |

Across all original pairs, nine of 48 warm comparisons exceeded +5%.
CPU large was 6528 → 7447 ms in pair 1 but 5938 → 5730 ms
in pair 6 under lower load. Only two single exports missed, both small
(CPU 6, 256 → 286.4 µs and CUDA 5, 162 → 182.3 µs).

#### Repeated export controls

Run the kit's `paired/controls.py 1`. It verifies each device's round 1
reference pixels and stages each set as relative `target/ref-cuda1` in a
separate working directory. Both exporters run on CPU in one process.
Device labels identify pixel origin. In both `candidate.rs` and `exports.rs`
replace the candidate pixel `write_to` with `job.encode_png(&mut bytes).unwrap()`.
In `exports.rs` replace compressed-byte equality with decoding both outputs
after timing and comparing each RGBA8 buffer, including dimensions, to
the original. Alternate which exporter starts. Use two warm-up pairs and
40 timed pairs per case per process, averaging the middle two times for p50.

All 1,920 timed pairs matched pixels. No compiler hits in 12 processes.
The outside CPU difference is zero within a process. Three of six processes
per set qualified. Small p50 changes compare medians across processes.

| Pixels | Outside CPU, all | Quiet process IDs (outside CPU %) | Small, all | Small, quiet |
| --- | --- | --- | ---: | ---: |
| CPU | 6.08–20.22% | 1, 3, 4 (6.08, 8.89, 14.80) | −26.54% | −26.14% |
| CUDA | 6.46–16.56% | 1, 2, 3 (6.46, 7.10, 8.38) | −24.70% | −25.12% |

No process showed a median slowdown over 5% on any case. Repeated exports
share process state and leave the single-export misses unexplained.
The separate [release workflow](#repeating-the-comparison)
also passed on both devices, including undo, redo and edited disk pixels.
Exclude its default cleanup from the Standard timing comparison.

#### Independent follow-up on the same probes

Keep these observations separate from rounds 1–6. Copy the warmed CUDA
cache, inputs and Lite to fresh scratch. Reuse the verified runtimes and
release probes. Retain the original admission checks with a tighter 0.5 s
CPU limit of 15% and require >10 GiB available RAM. Allow two failed
admissions per device. Plan CUDA then CPU, candidate first in pair 7 and
reference first in 8. Stop a device after a pair with compiler hits or
outside CPU >15% on either side. Apply the full quiet rule afterward.

All six processes entered on the first attempt with zero compiler hits
and five expected device reports each. **24 additional full-size exports**
matched dimensions, source RGB and device-specific alpha. Each matched
its original round 1 PNG bytes for the same device and build. All 12
single-export comparisons were faster on Weedout. Prime remains excluded.

| Pair | Outside CPU, GPUI → Weedout | Quiet | Warm misses, GPUI → Weedout ms |
| --- | --- | --- | --- |
| CUDA 7 | 8.60 → 12.37% | Yes | Small 238.8036 → 251.8783 (**+5.48%**) |
| CUDA 8 | 14.03 → 8.10% | No, 5.93 points apart | Translucent 243.2604 → 262.6214 (+7.96%) |
| CPU 7 | 14.56 → 15.94% | No, stopped before 8 | Small 5720.15 → 6022.56 (+5.29%), large 5669.74 → 5967.97 (+5.26%) |

Only 1/2 CUDA and 0/1 CPU pairs qualified. In quiet CUDA 7 the other warm
changes were −3.89% large, −3.96% fine and −3.06% translucent. Export
changes were −18.02%, −28.64%, −5.57% and −31.22% in fixture order.
The small warm miss conflicts with the original quiet observation.
Neither series establishes repeatability or a sustained regression.

### Packaged desktop results for v0.1.0 and #22

**Pixels passed. Idle RSS failed. Cold launch and physical 60 Hz remain
unverified.** Three rotating rounds in order GPUI / published / candidate,
candidate / GPUI / published, published / candidate / GPUI. Fresh processes
and WebView profiles, 960 × 640 client, scale 1. Each row lists observations
in round order. Memory is MiB. GPUI checked for rustc, cl and link before
spawn, at readiness and once per idle second. The package monitor checked
rustc and link about every 100 ms after spawn. Neither saw a hit. Neither
continuously monitored launch or enforced the earlier quiet-pair rules.

GPUI host CPU was 24.8 / 22.0 / 27.4% from spawn to marker only. Arithmetic
means of host CPU samples over the whole package monitor window were
12.6 / 11.6 / 11.5% published and 13.1 / 13.7 / 10.1% candidate. Both
include the app. The windows differ, so these figures cannot compare
launch load or substitute for engine outside CPU estimates.

| Build | Home ms | Idle RSS 30 s after marker | Idle private working set | Idle dedicated GPU |
| --- | --- | --- | --- | --- |
| GPUI | 598 / 512 / 445 | 67.1 / 67.2 / 67.2 | 17.7 / 17.8 / 17.9 | 26 / 26 / 26 |
| v0.1.0 | 780 / 652 / 673 | 370.8 / 370.7 / 373.8 | 86.1 / 86.7 / 89.0 | 42 / 42 / 42 |
| v0.1.1 | 762 / 709 / 674 | 375.1 / 372.5 / 370.0 | 88.9 / 86.7 / 86.0 | 42 / 42 / 41 |

Home differences between rounded medians were +161 ms published and
+197 ms candidate. Each round's proxy gap was <500 ms. A fresh process
and profile do not ensure cold OS caches.

The [earlier startup record](RELEASE.md#windows-startup) comes from the
private kit at `b8a0f04`, `weedout-reference/home-paint/README.md` and
`latency/README.md` under the same reference directory. The tile trial on
base `7b5dc6b` (candidate tree `f5b10346faa325f8d9b43f65a7dd68fe19446cf8`)
used no weights or debugger. It timed spawn to a file marker polled every
1 ms. GPUI signaled after discovery and two frame callbacks. Weedout
required the initial Library refresh, two animation callbacks and enabled
Open photo, then sent a Tauri command. Of 12 fresh pairs, 10 qualified
(both lead-ins <20% CPU, intervals <50%, no compiler/linker at endpoints).
The **median paired gap was +544 ms**, with 8/10 misses. Reuse gave +648 ms
and was outside the gate. The three attached rounds use a different build,
readiness test and summary statistic. They cannot resolve the earlier miss.

Added median RSS was 303.6 MiB published and 305.3 MiB candidate.
Both exceeded the <200 MiB limit in every round. The candidate
host itself used about 30 MiB. Six WebView children at idle accounted for the rest,
including approximately 111 MiB browser, 82 MiB GPU process and 73 MiB
renderer in round 2. The private working set difference was only 68.9 MiB.
The gate uses summed RSS.

#### #22 idle without remote debugging

Three more fresh launches of the same #22 ZIP used WebView2 159.0.4402.55
without a debugging flag or attachment. Use disposable Windows profiles
with Local and Roaming AppData, isolated app data and the same offline
settings. Poll every 100 ms for a visible window and renderer, wait 1 s,
then sample the tree after another 30 s. This proxy omits DOM and frame
checks. All clients were visible at 960 × 640 and exited normally. Host CPU
averaged 10.7%, 8.2% and 7.9% over the 30 s idle intervals, including the
app. No samples caught cl, rustc or link.

| Working set (MiB) | Run 1 | Run 2 | Run 3 | Median | vs earlier GPUI median |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tree RSS | 369.1 | 370.9 | 368.0 | 369.1 | +301.9 |
| Private | 82.8 | 85.2 | 82.4 | 82.8 | +65.0 |

Using the rounded GPUI baseline, RSS must be <267.2 MiB. The median was
101.9 MiB over that boundary. The 3.4 MiB drop from the attached median
is descriptive only. These launches were unpaired and used different
readiness checks. Independent median RSS by role was 108.0 MiB browser,
85.1 GPU, 69.0 renderer, 35.8 network, 30.0 host, 20.8 storage and 19.8
crash handler. Even subtracting renderer RSS leaves 300.2, 299.1 and
299.0 MiB. That arithmetic cannot predict how other processes would react.

The kit's `weedout-reference/idle/README.md` records a minimal WebView2
page at +272.45 MiB over GPUI in three loaded rounds on `7623824` and
[+274.80 MiB](RELEASE.md#windows-idle-memory) in one separate round on
`b912e50`. Both exceeded the limit without the editor. Repeat a matched
minimal-page control on the shipping runtime before estimating savings
from deferring page work. Preserve sandboxing and GPU rendering.

#### Editing and export

| Build | First cutout ms | Save ms | Peak RSS | Peak dedicated GPU |
| --- | --- | --- | --- | --- |
| v0.1.0 | 6949 / 6964 / 6950 | 1376 / 1369 / 1377 | 1802 / 1792 / 1798 | 6796 / 7034 / 7034 |
| v0.1.1 | 6963 / 7503 / 6940 | 1379 / 1374 / 1363 | 1785 / 1794 / 1783 | 5126 / 4998 / 5254 |

Maximum child counts were 6 / 7 / 8 published and 8 / 8 / 6 candidate.
These GPU peaks measure sampled residency. They cannot establish an
allocation reduction. The first cutout includes session creation through
visible Cutout ready with a warmed CUDA cache. CUDA was checked afterward.
The retained 7503 ms observation was 539 ms (+7.7%) slower than the
same-round published run. The medians were 6950 → 6963 ms (+0.2%).
The cause remains unknown. This timer includes more than warm inference.
During driver setup under compilation, outside the series, the first
attempt timed out at 90 s trying CUDA and a retry
took 133 s as the cache grew. The completed series does not bound first-use
cost. The harness stopped each app after saving, so it does not test exit.

All six private imports completed zoom, pan, comparison to 100% original,
erase, undo, a fixed center dab, undo, redo and native Save PNG. Checked
center alpha and one 4096 × 3072 RGBA8 image per run. All source RGB and
reference alpha bytes matched after the geometric erase. Decoded SHA-256
`4740be6124c3e37269e0fa5b9aae70274397e0c1eaba0362cc587c64427035bc`.
A pilot failed this check when the driver used a fractional CSS box center.
Use the bounding rectangle origin plus half the integer client dimensions
after Fit, matching the editor's viewport.

Each run loaded seven 1536 × 1152 PNGs (520,258 bytes total, import 51,475
and cutout 78,042) and read two 768 × 768 interleaved brush patches
(1,179,648 bytes each). No full-resolution buffer on these paths. Published
and candidate PNG body medians were both 0.4 ms (max 1.1 / 0.6), blob to
load both 1.4 ms (max 13.7 / 15.5). Patch reads took 2.90 / 3.25 ms median
(max 12.9 / 5.8). Counting only PNGs would omit most transferred bytes.

Ten seconds per gesture per run. Event timestamp to next animation callback
in ms, medians of per-run p50 / p95. Long intervals are pooled counts ≥25 ms.
Frame interval p50 / p95 was 16.7 / 16.8 ms throughout. The last two
columns count callback intervals. Each build recorded 900 wheel events
across its three runs, about 30 per second.

| Gesture | Published ms | Candidate ms | Published long / total | Candidate long / total |
| --- | ---: | ---: | ---: | ---: |
| Pan | 14.6 / 14.9 | 14.7 / 15.0 | 9 / 1796 | 9 / 1797 |
| Wheel | 32.6 / 32.9 | 32.6 / 32.9 | 0 / 1802 | 0 / 1803 |
| Divider | 14.4 / 14.7 | 14.4 / 14.7 | 0 / 1803 | 0 / 1803 |
| Erase | 10.3 / 10.9 | 10.6 / 11.1 | 0 / 1802 | 0 / 1801 |

Two more fresh candidate processes repeated ten seconds of alternating
Playwright wheel deltas ±30 on Home and at 125% in the editor. Each saw
597 events on Home but 299 in the editor. Median event timestamp to window
capture listener was 32.5 / 32.3 ms, then 0.0 / 0.2 ms to callback.
The delay largely preceded editor handling, even on Home without zoom.
The cadence difference remains unexplained. Neither synthetic input nor
callbacks establish physical presentation. GPUI interaction and Linux
performance were not measured.

### Rebuilt #24 archives and Windows idle

All four archives from #22 (`87f10a5`) and #24 (`6bfc892`) matched their
retained SHA-256 digests and sidecars. The table identifies the #24 rebuild.

| Archive | Bytes | SHA-256 |
| --- | ---: | --- |
| Windows x64 ZIP | 10,359,468 | `571deee94f971f1e98e916abe4ef0edfbc957efe921d5f1defb75018e0a40a4f` |
| Ubuntu amd64 tar.gz | 13,677,033 | `adb38fa89f2d27aa6bd43914d7b18c4953f83b78245af795bdc4b28fc499e0f2` |

Each platform kept the same 12 regular file paths. Only `DEPENDENCIES.txt`,
`PACKAGING.md` and `THIRD_PARTY.md` changed on Ubuntu. Windows also changed
24 bytes in `weedout.exe`, confined to four PE timestamps and the RSDS PDB
GUID. The Ubuntu executable and both ONNX Runtime libraries on each
platform matched by hash. This comparison excludes archive metadata.

**All three Windows launches failed the idle RSS gate.** The #22 procedure
without remote debugging was repeated with one fresh #24 extraction and
separate profiles. All three 960 × 640 clients exited normally. Host CPU
including the app averaged 16.0%, 17.8% and 13.3% over the respective 30 s
idle intervals. No sampled compiler hits and no quiet-load requirement.

| Working set (MiB) | Run 1 | Run 2 | Run 3 | Median | vs earlier GPUI median |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tree RSS | 368.7 | 369.8 | 369.1 | 369.1 | +301.9 |
| Private | 84.1 | 82.1 | 85.0 | 84.1 | +66.3 |

The comparison is unpaired. Earlier GPUI medians were 67.2 MiB RSS and
17.8 MiB private. The <200 MiB added RSS limit requires <267.2 MiB using
that rounded baseline. Median summed RSS exceeded the boundary by 101.9 MiB.
Shared pages can count repeatedly. Private working set is diagnostic only.

### Decisions and rechecks for #15

Keep #15 open. Only Windows idle was remeasured for #24. Earlier timings,
interaction and peak memory results apply only to the builds measured.
Ubuntu idle remains unmeasured.

* Repeat quiet, matched fresh-profile startup pairs with equivalent Home
  markers. Control and record cache state for a cold-launch claim. Resolve
  the earlier miss or obtain an explicit v0.1.1 startup exception.
* Reduce summed idle RSS and retest on a quiet host or seek a separate
  Windows idle exception. Continue reporting private working set alongside it.
* Repeat quiet CPU and CUDA warm inference and single exports on the final
  build. Investigate CUDA 7 small (+5.48%) and the other follow-up misses
  alongside the original nine warm and two small export misses. Recheck
  the 7503 ms desktop cutout separately. Record causes or explicit
  maintainer decisions before closing these findings.
* Verify real input and presented frames for 60 Hz or record a separate
  maintainer decision. Measure missing GPUI desktop cases before claiming
  relative performance for those paths.

## Earlier Windows measurements

Windows x64, 2026-12-13. Compared the engine from `64386f1` against the historical
GPUI engine at `6f0e3fa`. Ryzen 7 5700X, RTX 5070 Ti, driver 621.47,
Rust 1.100.1 MSVC, ONNX Runtime 1.26.0. This checks Lite with Standard edges
and full-size transparent PNGs. It makes no claims about other models, edge
modes, photographic quality, other systems or the final release.

### Repeating the comparison

Use disposable directories, locally cached dependencies and verified copies
of the model, CPU runtime and [33 acceleration files](crates/acceleration/src/cuda.json).
Use a fresh directory for each output. Never point setup or repair at installed
files. SHA-256 identities for this comparison are

| File | SHA-256 |
| --- | --- |
| Lite | `5600024376f572a557870a5eb0afb1e5961636bef4e1e22132025467d0f03333` |
| CPU DLL | `b2ba7ca16e0e4fe71ad5148744ab885a2f5809e52a0c3de4d9ba3853a03977f9` |
| GPU DLL | `c233af066f77141cb68a37bcc048b48c72b6f2927421593b9afd683ff59a18d9` |

Use the synthetic #2 corpus. The local comparison kit at `b8a0f04` contains
the Pillow 13 generator, RGB and device-specific alpha hashes, release drivers
and desktop automation. These stay outside the source export. With access
to that archive, extract the kit and reference sources into scratch, follow
its release build instructions with offline dependencies, and use the paired
runner with `MATCH_VERIFY=1` so both CUDA processes verify their runtime.
Use Python 3.12, psutil 7.2.2 and pywin32 312. Check each input RGB digest
and each output size, source RGB (even behind transparent pixels) and alpha
digest. Cross-device comparisons are invalid.

For a standalone repeat, supply four synthetic RGB PNGs and independent
transparent RGBA8 reference exports of the same names from the same device.
The original cases are small.png (256 × 192), large.png (4096 × 3072),
fine.png (1024 × 768) and translucent.png (800 × 600). They show a vase
on stripes, with fine stems and translucent fill in the last two variants.
Keep the center of large opaque. Different fixtures give different timings.
Set absolute paths for `WEEDOUT_INPUTS`, `WEEDOUT_REFERENCE` (the matching
export directory), `WEEDOUT_WEIGHTS` and `WEEDOUT_CUDA_DIR`. Set
`ORT_DYLIB_PATH` to the CPU DLL for CPU and unset it for CUDA. Set
`WEEDOUT_DEVICE` to `cpu` or `cuda`. Run from the checkout root.

```powershell
cargo test --release --offline --locked -p weedout-application --test workflow -- --ignored --nocapture
```

This opt-in regression test checks a full erase, undo, redo and file export
in addition to warm timings. Its warm timer includes default cleanup.
It then switches to Standard outside both timers, using cached segmentation.
It does extra verification between cases. Use
the paired drivers for the timing comparison. Each fresh process primes once
on small, then reuses the processor on the four cases in order. Reject fallback.
Time decoded input through mask adoption, excluding previews. Time full-size
render and PNG encoding into memory separately, excluding disk. Alternate
which build runs first. Compare medians per case against the 5% slowdown
limit. Keep prime, picker and disk times out of both comparisons.

### Desktop procedure

Build with `pnpm install --offline --frozen-lockfile`, `pnpm -r build` and
`cargo build --offline --release --locked -p weedout --features custom-protocol`.
Stage the executable beside the verified [portable CPU runtime](PACKAGING.md).
For each process create a new root with distinct `WEBVIEW2_USER_DATA_FOLDER`,
`WEEDOUT_LIBRARY_DIR`, `WEEDOUT_WINDOW_DIR`, `WEEDOUT_MODEL_DIR` and
`WEEDOUT_OUTPUT`. Use the scratch Lite and CUDA files above. Keep preload
and retention off. Disable WebView background networking, map external DNS
to failure and set HTTPS_PROXY to a closed loopback port. No host network
disconnect, downloads, clipboard or personal data are needed.

1. Attach Playwright to the new WebView2 via its ephemeral debugging port.
   Measure spawn to visible Select image plus two animation callbacks. This
   includes attachment, uses a fresh process and leaves OS caches uncontrolled.
2. Sample process and recursive child working sets and GPU Process Memory
   dedicated bytes by PID about every 100 ms. At 30 seconds after readiness,
   also sum Windows WorkingSetPrivateSize. Shared pages can count repeatedly
   in the total. Brief peaks can fall between samples.
3. Import large via Select image, remove the background on Automatic and
   require CUDA. Zoom to 125%. Exercise pan, alternating wheel zoom and divider
   drag for ten seconds each. Check the divider reaches 100% original.
4. Fit, select Erase, set Diameter to 40 source pixels and Hardness to 100%.
   Fit again and read the new canvas bounds before the ten-second erase.
   Verify center alpha after erase and undo.
   Replace the moving stroke with a radius-20 hard dab at (2048, 1536).
   Undo, redo and save to a new path through the app's own native dialog.
   Require one 4096 × 3072 RGBA8 PNG. Check all source RGB bytes and the
   reference alpha with only pixel centers within radius 20 set to zero.

### Paired engine results

Four pairs per device, candidate first on odd rounds. All 64 unedited outputs
matched the input RGB, the corresponding reference alpha and dimensions.
No fallback. Values are reference → Weedout in milliseconds. Percentages are
the change between medians followed by the median of within-pair changes.
Positive means slower. A miss on either measure warrants investigation.

| Device and case | Warm ms | Change | Export ms | Change |
| --- | ---: | ---: | ---: | ---: |
| CPU small | 8438 → 7290 | −13.6 / −9.6% | 0.389 → 0.283 | −27.3 / −19.0% |
| CPU large | 6715 → 7535 | +12.2 / +13.7% | 45.63 → 45.88 | +0.6 / +6.8% |
| CPU fine | 6392 → 7358 | +15.1 / +22.5% | 4.332 → 4.264 | −1.6 / +3.8% |
| CPU translucent | 6640 → 8412 | +26.7 / +35.3% | 2.332 → 2.120 | −9.1 / −0.8% |
| CUDA small | 264.18 → 271.65 | +2.8 / +3.2% | 0.162 → 0.225 | +38.9 / +24.0% |
| CUDA large | 303.46 → 305.45 | +0.7 / +0.7% | 39.82 → 38.94 | −2.2 / −5.8% |
| CUDA fine | 265.49 → 264.42 | −0.4 / −0.6% | 2.872 → 3.277 | +14.1 / +2.1% |
| CUDA translucent | 271.56 → 276.84 | +1.9 / +3.6% | 1.747 → 1.676 | −4.0 / +2.0% |

Use paired/run.py with arguments `2 5 cuda` then `1 4 cpu`, PRE_CPU=35,
then paired/stats.py on the concatenated records. CUDA pair 1 was discarded
because archive timestamps allowed Cargo to reuse older objects. Force
recompilation of changed crates or use separate clean targets. Pairs 2 and 3
had additional GPU work during reference startup. No pair qualified as quiet
(no observed compiler, estimated outside CPU ≤15% on both sides and ≤5
percentage points apart). Outside CPU subtracts the probe's sampled share
from total host utilization. This approximation can miss the process tail.

CPU large missed in all four pairs. Even the compiler-free CPU pair had
56% and 63% outside load. Its fine case took 8.51 → 18.72 s and its large
export 49.4 → 192.6 ms. The fastest candidate fine run took 6.21 s.
CUDA small export missed in all four pairs despite a median gap of only
63 µs. These runs cannot isolate a product regression. Keep the targets open.

The in-process control (paired/controls.py 1) alternated both exporters on
each device's verified pixels, two warm-ups then 40 timed pairs per case in
each of six processes. All 1,920 timed pairs were byte-identical. Changes
between median process p50s in case order were +0.23%, −5.53%, +3.09%,
−0.71% for CPU outputs and −5.62%, +0.07%, +1.39%, −0.01% for CUDA outputs.
One CPU and three CUDA control processes qualified as quiet. No aggregate
control exceeded +5%. This does not clear the single-export misses.

Four additional CUDA pairs (`6 9 cuda`, same drivers) passed all 32 pixel
checks. Outside load was 27–42%, with no quiet pairs. Warm changes between
medians in case order were +0.1%, −1.9%, +3.2% and +7.4%. Translucent
missed in three pairs (279.49 → 300.09 ms). Export changes were −37.1%,
+1.9%, −14.1% and −23.9%. The small median hides a persistent paired
miss. The four small exports in µs were 758 → 1488, 812 → 284, 165 → 249
and 174 → 303. The median within-pair change was +62.5%. Recheck both
inference and single exports before attributing the differences to code.

### Quiet follow-up on `f31bf936`

On the same Windows host, rebuild `6f0e3fa` and `f31bf936` in separate empty
release targets. In the candidate driver select `.with_model(SegmenterId::Lite)`
before running each processing job. Use the same corpus and paired drivers
with `MATCH_VERIFY=1` and `PRE_CPU=15`. Before each pair require ten seconds
averaging ≤15% CPU, no sampled compiler, GPU utilization ≤20% and GPU memory
below 6000 MiB. Run `1 1 cuda` with separate empty CUDA caches, then
`1 4 cpu` and `2 4 cuda`, reusing the first candidate's scratch CUDA cache
for both builds. Exclude prime time as above.

All 64 outputs passed the pixel checks without fallback. All 32 same-device
PNG comparisons were byte-identical. Pair 1 on each device failed the quiet
criteria (outside CPU 15.34–19.90% for CPU and 25.93–28.49% for CUDA).
Pairs 2–4 qualified on both devices with zero compiler hits and outside CPU
of 12.89–14.76% for CPU and 6.92–12.51% for CUDA. The table uses only those
pairs and the same two measures of change as above.

| Device and case | Warm ms | Change | Export ms | Change |
| --- | ---: | ---: | ---: | ---: |
| CPU small | 5696.24 → 5618.14 | −1.37 / −0.44% | 0.3238 → 0.2324 | −28.23 / −1.82% |
| CPU large | 5713.83 → 5665.85 | −0.84 / −0.13% | 38.5732 → 36.3933 | −5.65 / −5.65% |
| CPU fine | 5623.72 → 5633.85 | +0.18 / −0.17% | 3.2340 → 4.3561 | +34.70 / +34.70% |
| CPU translucent | 5637.93 → 5594.61 | −0.77 / −0.41% | 2.2734 → 1.6301 | −28.30 / −3.48% |
| CUDA small | 237.67 → 243.18 | +2.32 / +2.32% | 0.1544 → 0.1706 | +10.49 / +10.46% |
| CUDA large | 274.49 → 267.25 | −2.64 / −2.49% | 27.9912 → 28.4137 | +1.51 / +1.51% |
| CUDA fine | 253.17 → 263.62 | +4.13 / +4.16% | 2.6087 → 3.2936 | +26.25 / +28.26% |
| CUDA translucent | 240.38 → 240.65 | +0.11 / +0.38% | 1.1947 → 1.1876 | −0.59 / −2.18% |

Both warm measures met the 5% limit in every case. Fine export missed in
two of three pairs on each device. CUDA small export missed in all three
despite a median gap of 16.2 µs. Time rendering and PNG encoding separately
to investigate. These results cover only Lite with Standard edges at
`f31bf936`. Later integration and physical presentation remain unverified.

### Desktop and regression build

The release executable from `500c230` (integration `9366b33` with this test
and documentation) had SHA-256
`49bd3166a5ff76518d80c57ee3a1dec213983c655d23b50483a5c375ad456494`.
The standalone test passed on CPU and CUDA against the same reference
exports. A negative control supplied an edited image as the unedited large
reference and failed the RGBA check as expected. On this revision the
standalone CPU warm times were 6097, 6129, 5605 and 5836 ms. They show how
much the absolute timings varied. Without a matched reference they do not
establish a change in relative performance.

Three fresh processes at display scale 1 reported CUDA and produced the
same decoded RGBA SHA-256 after redo and Save PNG,
`4740be6124c3e37269e0fa5b9aae70274397e0c1eaba0362cc587c64427035bc`.
All pixels passed the independent disk check. Cutout includes the first
session setup through the visible status. Save includes the dialog and disk.
Memory figures are MiB, with up to six WebView children per run.

| Run | Home ms | Cutout ms | Save ms | Idle total / private | Peak total | Dedicated GPU idle / peak | Compiler samples |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1826 | 9264 | 1363 | 354.5 / 83.4 | 1831.8 | 54.4 / 7074.5 | 430 |
| 2 | 498 | 7659 | 1369 | 354.0 / 83.9 | 1816.3 | 53.2 / 7083.4 | 0 |
| 3 | 483 | 8317 | 1890 | 356.5 / 86.3 | 1795.6 | 53.2 / 3887.3 | 319 |

Host CPU averaged 36%, 12% and 42%. Compiler counts cover whole runs
after monitor startup. They cannot locate compilation within the first
launch interval. Dedicated GPU usage is sampled residency, so retain the
observed low third peak without inferring a smaller allocation. Against
the historical GPUI idle medians of 69.13 total and 18.18 private, the
differences are +285.37 and +65.72 MiB. The summed working set exceeds
the <200 MiB allowance. These are unpaired observations. The 498 ms
median Home time is absolute and cannot assess the <500 ms **added** time
target. See the earlier [matched launch result](RELEASE.md#windows-startup)
and [idle exception](RELEASE.md#windows-idle-memory), both specific to the
first release.

Each run transferred seven 1536 × 1152 PNG previews totaling 520,303 bytes,
including 51,475 for import and 78,042 for the first cutout. Across the 21
responses, reading the response body took 0.5 ms median (0.3–1.2), blob URL
creation through image load 1.4 ms (0.8–10.7). These timings exclude native
command execution. No full-size pixel buffer crossed that preview path.

| Gesture | Event to callback p50 / p95 ms | Max ms | Frame intervals | Above 16.71 ms | At least 25 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pan | 14.3 / 14.8 | 23.2 | 1795 | 350 | 13 |
| Wheel zoom | 32.5 / 32.9 | 42.1 | 1801 | 403 | 5 |
| Divider | 14.4 / 14.7 | 16.9 | 1803 | 385 | 0 |
| Erase | 10.2 / 11.0 | 16.6 | 1802 | 369 | 0 |

Use medians of per-run percentiles, worst event delay and pooled counts.
Measure pointermove or wheel event timestamp to next animation callback.
Frame callback intervals had median 16.7 and p95 16.8 ms throughout.
Rounding near 16.7 ms affects the first threshold. Wheel events arrived
about 30 times per second even on the compiler-free run, with about two
frames of callback delay. The automated wheel cadence and callbacks cannot
establish physical input-to-display latency. Verify 60 Hz with real input
and presentation timestamps before claiming that target.

Only completed ten-second passes on the stated build count. An earlier
WebView closed during idle on the pre-brush build for unknown reasons.
The first brush attempt on this build targeted the old canvas center after
the controls reduced its height from 475 to 435 pixels. Re-reading bounds
after Fit corrected the driver. A short validation and all three full runs
then matched the same digest. The harness stops the app after save and
does not test normal shutdown.

After merging integration `f31bf93`, the release regression test explicitly
selected Lite and passed again on CPU and CUDA, including edit replay and
full-size PNG checks. The original paired timings and desktop series predate
that model-selection change. The quiet follow-up selected Lite explicitly.
Repeat both engine and desktop checks on the final release candidate.

### RGBA packing comparison

On the same Windows host, the direct Lite Standard comparison at `ad0322e`
passed on CPU (four quiet pairs). Across eight quiet CUDA pairs it missed
fine warm inference (+5.59 / +2.71%), small export (+9.19 / +5.36%) and
fine export (+22.23 / +17.80%). A separate four-pair CUDA recheck with the
same binaries passed those three totals. Keep these series separate.

For the four-pixel packing change on top of `ad0322e`, rebuild the original
direct Standard driver offline in release mode against the changed crates.
Use the same historical `6f0e3fa` probe and quiet criteria as above. Use
fresh profiles, verified scratch inputs and a shared copy of the warmed
CUDA cache. Run CUDA pairs 5–8, CPU 5–8, then CUDA 9–12, candidate first
on odd pairs. Prime once, then run small, large, fine and translucent in
order, retaining the brush after large. Measure segmentation through
`Session::apply_mask` and a single `start_export` through in-memory PNG
encoding. This bypasses default Clean processing and preview generation.
Neither engine had profiling instrumentation.

All 12 pairs qualified (outside CPU 4.62–11.28%, no sampled compiler).
All 96 exports matched dimensions, source RGB including hidden colors and
device-specific alpha without fallback. All 48 corresponding PNG pairs
were byte-identical. Times are historical → packed medians in ms. Changes
are between medians / median within pairs. Either above +5% misses.

| Device and case | Warm ms | Change | Export ms | Change |
| --- | ---: | ---: | ---: | ---: |
| CPU small | 5577.98 → 5578.49 | +0.01 / +0.23% | 0.3465 → 0.2071 | −40.25 / −39.25% |
| CPU large | 5600.93 → 5608.30 | +0.13 / +0.03% | 36.0615 → 35.8962 | −0.46 / −4.83% |
| CPU fine | 5531.43 → 5528.35 | −0.06 / +0.41% | 3.2504 → 3.8369 | +18.04 / +15.78% |
| CPU translucent | 5529.20 → 5554.35 | +0.45 / +0.46% | 2.3839 → 2.0480 | −14.09 / −14.37% |
| CUDA small | 238.51 → 238.62 | +0.05 / −1.26% | 0.1505 → 0.1438 | −4.42 / −7.23% |
| CUDA large | 272.04 → 266.00 | −2.22 / −2.31% | 27.1151 → 24.2581 | −10.54 / −10.83% |
| CUDA fine | 240.99 → 241.56 | +0.24 / +0.48% | 2.4002 → 2.0878 | −13.02 / −11.50% |
| CUDA translucent | 238.97 → 237.59 | −0.58 / −0.59% | 1.2317 → 1.0885 | −11.63 / −13.05% |

CPU fine export missed in every pair. Median render/setup rose from
1.218 to 1.274 ms and the remaining time from 2.041 to 2.586 ms. These
independent medians need not sum to the total. Investigate encoding and
scheduling after inference before attributing the gap to a particular
stage. Both CUDA blocks passed in aggregate. The export change cannot
explain variation in warm inference.

To isolate packing, link both `ad0322e` and changed application and editing
crates into one release driver. Alternate the two sessions on identical
verified pixels, with two warm-up pairs then 40 timed pairs per fixture,
three processes per device's pixel set. All 2,016 exports matched both
decoded RGBA and PNG bytes. Median export fell in all six processes for
each fixture, by 7.38–9.73% for small, 4.80–7.92% for large, 1.08–4.93%
for fine and 4.41–6.54% for translucent. These repeated exports share
process state and omit inference. They do not clear the single-export miss.

### Fast Paeth file export

At `fa7bec2` (including `3374712`), the file encoder uses PNG Fast with
fixed Paeth instead of choosing a filter for every row. It finishes the PNG
explicitly before file sync and persistence. A destination one byte short
reproduced a silent final-chunk failure with the image wrapper. The direct
writer reports it. Clipboard, previews and Library storage are unchanged.

Repeat the [packing comparison](#rgba-packing-comparison) in the same order
against `6f0e3fa`, including the prime and brush. In the direct Standard
driver replace the candidate's pixel `write_to` call with
`job.encode_png(&mut bytes)` on the same memory cursor. Use the same
`Export::encode_png` as file saving and the standalone workflow test.
Time one export after each inference. Disk, sync and verification remain
outside the timer. Exclude the exploratory CUDA block with the image
wrapper, which predates explicit finalization and overlapped compilation.

Keep all input, device, dimensions, RGB and alpha checks. Also compare
decoded RGBA bytes across builds and compressed bytes across repetitions
of each build on the same device. Historical PNG file digests apply only
to the builds measured. The parity matrix compares decoded pixels.

All 12 pairs qualified (4.33–12.60% outside CPU, no sampled compiler).
All 96 exports matched the device-specific reference pixels,
including RGB at zero alpha, without fallback. All 48 cross-build PNG
pairs differed in compression bytes. Every repeated export within a build
and device was byte-identical. The table pools CUDA pairs 5–12 and uses
CPU pairs 5–8. Times are reference → candidate medians in milliseconds.
Changes are between medians / median within pairs. Encoding is total
export minus render per observation, summarized independently.

| Device and case | Warm ms | Change | Export ms | Change | Encoding ms | File bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| CPU small | 5550.13 → 5619.13 | +1.24 / +1.44% | 0.2975 → 0.1993 | −33.03 / −33.35% | 0.214 → 0.130 | 5695 → 6037 |
| CPU large | 5608.60 → 5576.86 | −0.57 / −0.41% | 39.5849 → 29.0989 | −26.49 / −23.17% | 22.483 → 12.761 | 374714 → 378542 |
| CPU fine | 5567.28 → 5613.26 | +0.83 / +0.74% | 4.2586 → 2.9405 | −30.95 / −28.17% | 2.714 → 1.705 | 110033 → 111330 |
| CPU translucent | 5547.36 → 5587.53 | +0.72 / +1.11% | 1.6725 → 1.4664 | −12.32 / −17.70% | 0.936 → 0.755 | 26250 → 27700 |
| CUDA small | 246.02 → 237.05 | −3.65 / −4.20% | 0.1592 → 0.1145 | −28.08 / −28.20% | 0.124 → 0.085 | 5702 → 6044 |
| CUDA large | 271.89 → 267.86 | −1.48 / −1.85% | 27.1450 → 18.7918 | −30.77 / −29.14% | 16.626 → 9.497 | 374779 → 378588 |
| CUDA fine | 241.17 → 245.30 | +1.71 / +0.25% | 2.2728 → 1.8482 | −18.68 / −18.44% | 1.547 → 1.134 | 110042 → 111340 |
| CUDA translucent | 237.52 → 239.78 | +0.95 / −0.40% | 1.1699 → 0.8937 | −23.61 / −27.67% | 0.724 → 0.466 | 26283 → 27727 |

Both CUDA blocks also passed separately. Two small CUDA exports exceeded
+5% (162.4 → 391.7 and 146.9 → 171.4 µs). CPU fine improved in all four
pairs, although the reference median itself moved from 3.2504 to 4.2586 ms
since the packing comparison. This does not explain the earlier miss or
establish that all gains came from filtering.

The separate workflow initially failed the small RGBA check on both
devices because default Clean output was compared with Standard references.
After explicitly switching to Standard, both release runs passed all four
cases and the erase, undo, redo and disk checks. Those runs overlapped
compilation and contribute no timings to the paired results.

#### Encoding controls

In a separate release process, generate 1024 × 768 RGB with a circular
alpha ramp from opaque at radius 294 to transparent at 345 pixels.
Use flat color, a two-axis gradient, smooth multiscale noise resembling
sky, finer foliage texture and independent channel grain. Repeat over
solid RGB (17, 119, 243). Alternate Fast Adaptive and Fast Paeth on the
same rendered pixels, two warm-up pairs then ten timed pairs per case.
Measure encoding to memory only. Decode all 240 outputs and compare with
the input RGB and mask or independently composited opaque RGBA. Save each
case twice through the application and compare with the in-memory Paeth
bytes. All checks passed, including dimensions and repeated bytes.

| Synthetic input | Transparent median ms | Bytes | Solid median ms | Bytes |
| --- | ---: | ---: | ---: | ---: |
| Flat | 1.869 → 1.135 | 126709 → 126925 | 2.740 → 1.830 | 134672 → 135007 |
| Gradient | 3.148 → 1.907 | 320488 → 320488 | 2.022 → 1.458 | 213015 → 212324 |
| Sky | 7.119 → 6.114 | 1116182 → 1150078 | 3.720 → 3.082 | 524603 → 530246 |
| Foliage | 6.176 → 5.521 | 1702529 → 1745224 | 3.504 → 2.880 | 769229 → 785308 |
| Grain | 6.065 → 5.402 | 2242204 → 2335372 | 3.610 → 2.811 | 1001364 → 1043434 |

Keep Paeth for file export. The controls saved 10.6–39.4% encoding time
for −0.32% to +4.20% file size change. The largest relative increase in
the paired corpus was 6.01% (342 bytes). These synthetic results do not
bound file sizes on real photographs. They do not measure dialog or disk
latency, other models or edges, startup, memory or physical presentation.
No new exception was applied.

### Native history preview timing

Windows x64, 2026-12-13. Rebuild `df88a5f` and the combined thumbnail
change in release mode. Use the isolated desktop procedure above with
4096 × 3072 large.png, Lite on CUDA, CPU Cleanup, then cached Standard.
After zoom and Fit, erase once at the center with a hard diameter of 40.
Alternate Undo and Redo eight times each per launch. For half the pairs
poll center alpha each animation callback. For the rest wait for the first
callback after drawing the new preview. Check alpha and PNG hashes after
timing. These short diagnostics omit the idle and load admission checks.

In separate instrumented builds time the edit inside the workspace lock
and the encode stages outside it with a monotonic clock. Median ms over
16 actions per build, excluding the initial dab. Medians need not add up.

| Native stage | Baseline | Combined |
| --- | ---: | ---: |
| Workspace edit | 0.68 | 0.64 |
| Snapshot foreground access | <0.001 | <0.001 |
| RGB thumbnail, alpha thumbnail, RGBA packing | 79.50 + 25.20 + 3.73 | 4.04 together |
| PNG write | 2.31 | 3.11 |
| Entire preview encode | 109.16 | 7.06 |

Standard uses the original foreground. This does not time uncached edge
cleanup. The new path averages all four channels independently in parallel
rows using the same source rectangles and rounding. It retains no preview
between actions. The PNG writer is unchanged.

In uninstrumented packages, measure the first `edit_photo` fetch through
response headers separately from click timestamp through the callback.
The first baseline overlapped compilation (138.7 / 151.3 ms medians).
The next three launches gave these medians in order.

| Build | Fetch to headers ms | Click to callback ms | Body read ms |
| --- | ---: | ---: | ---: |
| Combined | 14.1 | 31.9 | 0.4 |
| Baseline | 105.9 | 118.0 | 0.4 |
| Combined | 14.3 | 32.0 | 0.4 |

All 96 previews matched the original 1536 × 1152 PNG bytes for their
action. All six full-size exports matched the reference RGB and edited
alpha, including hidden colors. Scaled canvas hashes varied even for
identical PNGs. The callbacks still span about two 60 Hz intervals and
do not measure physical presentation. Wheel timing, mixed DPI and the
release performance gates remain separate. No new exception was applied.

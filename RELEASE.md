# Publishing portable releases

Review the [distribution audit and outstanding decisions](AUDIT.md) before publishing.
Bump the desktop version in apps/desktop/src-tauri/Cargo.toml and refresh
Cargo.lock. Merge to main, then run **Actions → Portable releases** on main
with **Publish** selected. Alternatively push the matching stable vX.Y.Z tag.
An unchecked manual run only builds and tests. Ordinary main pushes run CI
without creating releases. The first release uses v0.1.0.

Windows and Ubuntu jobs build and smoke-test the installed packages. Only
the publish job can write releases. It checks the two archives and SHA-256
files before publishing the release together. Never upload the package
cache, models, NVIDIA components or test profiles. Keep the platform names
stable for the in-app downloader. Verify the GitHub latest release endpoint
reports both assets with digest and size, then test Settings → Updates.

## Historical source audit and first release

## Candidate scope

[SOURCE.txt](SOURCE.txt) is the exact proposed repository inventory. The
maintainer chose MIT for original Weedout code and confirmed rights to
publish their authored code reused from the earlier background remover.
This includes the adapted Rust image and model processing, mask editing,
verification, persistence, export behavior and regression cases. Preserve
the [processing credit](crates/processing/README.md#integration-and-provenance).
Third-party adaptations retain their own [notices](THIRD_PARTY.md).

- Root manifests, public registry lockfiles, contributor CI, scripts and
  documentation belong at the repository root. Only in-tree workspace
  packages provide local dependencies. No reference checkout or history.
- Desktop and UI sources include a geometric leaf mark, inline toucan
  illustration and hand-drawn controls. The two binary exceptions are
  the native leaf icon PNG and ICO. Their hashes are pinned by the
  [inventory check](scripts/source.mjs). Review changes visually and
  verify authorship before accepting new art. System font stacks use
  Segoe UI, Cascadia Mono and fallbacks. No font files are distributed.
- Tests contain generated pixels, dimensions, synthetic project names
  and numeric expected values. Real photos, reference exports, model
  weights, optional GPU files and platform runtimes stay outside source.
- The inventory review found no private keys, tokens, user directories,
  personal media, databases, installers, dependency caches, old GUI or
  worker code, updater configuration or out-of-tree dependency paths.
  The path check alone cannot detect secrets or establish ownership.

## Gates before the first commit

1. After **all parallel changes**, review every new path and the final
   contents, including workflows, lockfile sources, binary hashes and
   fixture provenance. Scan for credentials, absolute paths and personal
   data again. Resolve or remove any material with uncertain rights.
   Reconcile [third-party terms](THIRD_PARTY.md), including model
   provenance, runtime distribution and notices for each final artifact.
2. Export only reviewed paths into an empty directory without history,
   installed dependencies or ignored files. Run `node scripts/source.mjs`
   there before installation. Compare the staged file list with SOURCE.txt
   again before committing. Never copy an enclosing development checkout.
3. Repeat [clean setup and checks](CONTRIBUTING.md), UI and native journeys,
   real CPU and available CUDA tests, performance comparisons and platform
   [packaging rehearsals](PACKAGING.md). Record versions, unavailable hardware, failures
   and exceptions. Install on a clean test system, acquire verified weights,
   disconnect, edit, export, reopen and uninstall. Verify unrelated data
   stays intact. Withhold support claims for unverified targets.
4. Confirm a private security reporting route. Require maintainer acceptance
   of the complete candidate before creating the initial commit.

## Windows idle memory

See the [editing workflow measurements](PERFORMANCE.md) for the tested
revision, offline reproduction steps and remaining performance checks.

For the first release only, the maintainer accepted an exception on Windows
to the target of less than 200 MiB of additional idle memory. At 30 seconds
after readiness, Home measured +299.67 MiB in summed process-tree working
set and +65.80 MiB in private working set compared with the GPUI reference.
Even a minimal WebView2 page measured +274.80 MiB in summed working set
against the same reference. Summing across processes can count shared mappings
more than once, so the total does not measure additional physical RAM directly.

Recheck the final candidate on a quiet system and report both measures.
Apply the original idle target again for subsequent releases.

## Windows startup

The maintainer accepted a Windows startup exception for the first release
only. The goal remains <500 ms of added time to Home compared with GPUI.
Across 10 quiet pairs with fresh WebView2 profiles, the median paired gap
was +544 ms and 8/10 pairs missed the goal. With reused profiles, the
median gap was +648 ms. Only fresh profiles count toward the goal.

Beyond these two Windows exceptions, all performance targets, review
requirements and publication gates remain in force.

## Outstanding third-party checks

Record evidence and the maintainer's decision for each delivery path.
Keep unresolved assets out of the source export and all packages.

- Before offering [model downloads](THIRD_PARTY.md#model-downloads),
  compare Lite with the author's v1 export, trace ViTMatte to its input
  checkpoint and confirm permitted use and notices for both conversions.
  Do not infer commercial rights from the code licenses.
- For each package, record whether the [CPU runtime](THIRD_PARTY.md#cpu-runtime)
  is user-provided or bundled. If bundled, verify its origin and hashes,
  and verify the complete license and notices are readable offline after
  installation. Include the final frontend, Rust and native dependency
  notices and satisfy any source availability requirements.
- Before enabling [NVIDIA setup](THIRD_PARTY.md#optional-windows-x64-acceleration)
  publicly, verify the linked agreements match the pinned packages,
  review the acceptance flow and determine whether distribution
  terms apply to extraction. Resolve any applicable DLL coverage gaps
  or omit the affected feature. Verify install and repair preserve all
  nine notice files. Never ship a populated acceleration cache.

## Excluding unresolved downloads

Publication remains blocked pending review. Local test builds keep both
download paths enabled. To prepare an offline-only candidate, remove
`install_nvidia`, `cancel_nvidia`, `download_model` and `cancel_model` from
the Tauri handler list and remove their commands and UI actions, including
repair and retry. Replace setup prompts with local file instructions.
Keep local verification, CPU only, fallback reporting and support for
separately authorized weights and runtime files. Exclude the corresponding
download tests and acquisition steps from release journeys, update SOURCE.txt
for any removed files and repeat the complete review above.

Check the packaged app with empty caches and networking blocked. Startup,
settings, preload and processing must make no acquisition attempts. Verify
direct IPC calls to the removed commands fail. Repeat offline with approved
local files and verify CPU processing and export. Inspect package contents
for weights, wheels and GPU libraries before requesting release approval.

## After acceptance

Build from that exact commit in a fresh checkout. Require passing CI and
repeat installed-app checks for each shipped package. Compare contents to
the reviewed inventory, verify signatures where applicable and calculate
SHA-256 for every final artifact. Record prerequisites, limitations and
actual coverage in release notes. Repository visibility and release approval
are separate decisions. Only after authorization, tag the verified commit
and publish the tested artifacts, checksums and notices together.

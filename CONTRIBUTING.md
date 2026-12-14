# Contributing

Use a short, clean Windows x64 checkout and the [root setup](README.md#build-and-check).
Run `node scripts/source.mjs` **before** installing. It checks a pristine tree,
including hidden files, against [SOURCE.txt](SOURCE.txt). It deliberately rejects
build products, links and dependencies. In an existing development tree, review
`git status --short` and run the inventory check in a fresh export instead.
List new source files individually after reviewing contents, rights and need.
Remove deleted paths. Never regenerate the list from an unreviewed directory.

Run `pnpm install --frozen-lockfile` and `pnpm check` at the root. CI repeats
these on Windows with Node 24.19.0 and Rust 1.100.1. Run
`cargo fmt --all -- --check` with the rustfmt component before submitting.
Keep both lockfiles current. After the first install and
`cargo fetch --locked --target x86_64-pc-windows-msvc`, set
`$env:CARGO_NET_OFFLINE = 'true'` to check without fetching crates.
Default checks use generated inputs, require no account, model, ONNX Runtime,
GPU or interactive desktop, and leave hardware and native journeys opt-in.

## Keeping local tests small

Run checks in the same checkout when practical. Cargo reuses compiled dependencies
in `target`. Test builds skip incremental compiler state to save space, so editing
a crate can make its next test build slower. Development builds still use it.
For sequential checks across temporary worktrees, set `CARGO_TARGET_DIR` to one
absolute, reusable development cache path in the test shell. Use separate paths
for concurrent builds that launch binaries. Avoid a new temporary target per run.
The parity runner reuses a `parity-reference` cache and keeps evidence in Scratch.

Home, window and startup journeys dispose of their own WebView profiles on exit,
including failed assertions. A forced process termination can bypass cleanup.
Use existing verified model and runtime paths for read-only tests. Keep writable
fixtures isolated. Avoid blanket `cargo clean` here because `target/package`
can also contain portable builds, offline assets and manual test profiles.

## Where to change behavior

- Svelte in `apps/desktop` owns interaction and Canvas previews. Use public
  `@weedout/ui` controls and `@weedout/viewport` geometry. Follow the
  [import rules](README.md#module-boundaries).
- The Tauri host in `apps/desktop/src-tauri` handles native integration, IPC
  and workers. Keep full-size pixels in Rust and use bounded binary previews.
- [Application](crates/application/README.md) coordinates document identity,
  revisions, save and export completions, stale jobs, Library and close choices.
  [Editing](crates/editing/README.md) owns mask replay and foreground cleanup.
- [Processing](crates/processing/README.md) runs inference. Setup verifies
  downloads and [acceleration](crates/acceleration/README.md) manages optional
  runtime files. Preserve the last successful result and show the actual
  device and CPU fallback reason for each stage.

## Checking a change

Reproduce the behavior through a public interface first. Use synthetic inputs
and temporary storage. For example, run `cargo test --locked -p weedout-application`
for session changes or `pnpm boundaries` for imports. Then run the full check.
For UI changes run `pnpm --filter @weedout/desktop test:ui` with Edge installed.
See [desktop checks](apps/desktop/README.md) for Windows, recovery and real
inference tests. The [parity suite](PARITY.md) compares all 12 model and
edge combinations with the historical engine. Run only the named opt-in
tests with their prerequisites.
Never use a shared clipboard or personal Library for automation.

In a pull request describe the observed problem, the change, tests run and
coverage skipped. Include source, terms and required notices for additions.
Keep photos, absolute paths, model files and local logs out of submissions.
Use the [security process](SECURITY.md) for sensitive reports.

# Working on Weedout

Use [CONTEXT.md](CONTEXT.md) when changing what gets saved, how edits
are applied or what the editor reports about a processing run.

## Keep these behaviors intact

- Process photos locally. Start with private imports unless the user has
  opted into the Library. Keep **Save to Library**, **Save PNG** and
  **Copy image** distinct when deciding whether work can be discarded.
- Keep the last usable cutout on failure. Only commit a replacement after
  its preview decodes and the request still belongs to the active photo.
- Report the device each stage actually used. In Automatic mode, surface
  the reason for CPU fallback even when the cutout succeeds.

## Choose where to make the change

- Keep interactions and bounded previews in Svelte. Use the Tauri host
  for native integration and workers. Keep full-resolution pixels in Rust.
- For undo, autosave, export or asynchronous completions, follow the
  [session rules](crates/application/README.md). For brush strokes or
  mask replay, use the [editing module](crates/editing/README.md).
- For inference, see [processing](crates/processing/README.md). For
  optional GPU files, see [acceleration](crates/acceleration/README.md).
- Expose named items through the package or crate root. Test behavior
  through the same public interface callers use. See
  [development](docs/development.md) for setup and import conventions.

## Verify the change

1. For a bug, reproduce it through the affected interface and verify the
   fix with a focused test. Use synthetic images and isolated storage.
   Never automate against a personal Library, shared clipboard or clipboard
   history. Preserve `target/package` when cleaning build outputs.
2. For code changes, run `pnpm check` and `cargo fmt --all -- --check`.
   For UI, hardware or native changes, select the relevant additional
   checks in [testing](docs/testing.md). Report skipped checks and why.
3. Add, move or remove the corresponding entries in [SOURCE.txt](SOURCE.txt)
   as files change. Review each new file and its provenance before listing
   it. After staging the paths, run `node scripts/source.mjs --tracked`.
4. For packaging or publication changes, follow the
   [release procedure](docs/release/README.md) and verify affected archives.

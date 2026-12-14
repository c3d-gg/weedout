# Window controls and placement · #25

Checked 2026-12-14 on Windows x64 build 26300 with headless Edge
159.0.4402.55, Node 24.19.0, pnpm 11.20.0 and Cargo 1.100.1.
The results below cover source revision
`72fc5de8b84ed23f5a8b24d40a6098d920951def` based on `91fd402`.
The browser journeys used synthetic images, temporary profiles and simulated
Tauri commands. Rust used synthetic fixtures and temporary storage.

| #25 criterion | Passed | Blocked or unverified |
| --- | --- | --- |
| 1. Header and drag space | At `91fd402` a new assertion failed at 640 CSS px. Manage models extended from −5.5 to 44.5 px in the 40 px Home header. Compact labels now keep buttons inside the header. Home passed at 320, 480, 639, 640, 719, 720, 760, 761 and 960 px. Editor passed at 320, 421, 480, 760 and 960 px. Both retained at least 48 contiguous px of drag space. | Physical drag, edge resize and native double-click remain unverified. |
| 2. Controls and protected close | Right alignment, 36/46 px widths, red Close hover, accessible names, keyboard focus, Enter/Space maximize and restore, and simulated native resize passed. The accessibility journey covered close during open and keeping an edit after save failure. Rust covered private work, failed saves and export guards. | Native buttons, icon rendering and the complete caption-to-close handshake need a disposable Windows session. |
| 3. Placement | Rust verified negative secondary-display offsets at 150% scale and rejection of corrupt or overflowing offsets. | No native restart, minimized or maximized recovery, taskbar, missing monitor or mixed-DPI result. The arithmetic tests alone cannot establish window visibility. |
| 4. Platform checks | Simulated decorated windows displayed no custom Close button or drag region. The accessibility journey ran at simulated 125% and 200% scale. | No verified disposable Windows session or isolated Ubuntu window manager was available for this run. Native Windows and Ubuntu checks remain open. |

## Reproduction

After an offline frozen install, the following checks passed. The Rust command
ran offline with a worktree-local target, 10 passed and the opt-in WebView2
Library journey skipped.

```sh
pnpm --filter @weedout/desktop check
pnpm --filter @weedout/desktop build
pnpm --filter @weedout/desktop exec node tests/header.mjs
pnpm --filter @weedout/desktop exec node tests/access.mjs
cargo test --locked -p weedout --test retention --test window_frame
```

For the remaining coverage, use the [Windows restart journey](apps/desktop/README.md#windows-header-and-placement)
in a disposable session with the candidate executable. Record the display
layout and scales. Check Ubuntu decorations under a real window manager.
No package or physical display changes were made for these checks.

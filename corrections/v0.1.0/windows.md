# Weedout v0.1.0 · Windows x64 correction

14 December 2026 · Keep these materials with your existing copy of
`Weedout-0.1.0-windows-x64.zip` (original archive SHA-256
`01dea75a818afed00a2666e802a5f51451e526b47a3440c27a1ddb859576102a`).
You can read or save them without installing anything.

## Missing notices and source

- [Source downloads, MPL terms and Eigen patches](source.md)
- [rembg MIT notice](rembg.txt) for Daniel Gatis and the rembg contributors,
  whose work inspired segmentation and edge refinement
- [Frontend licenses](frontend.txt) for the nine JavaScript packages and Tailwind CSS
- All 261 Rust crate notices and versioned downloads across four files.
  The 236 shared entries are in [A–I](rust-a-i.txt), [J–S](rust-j-s.txt)
  and [T–Z](rust-t-z.txt). Also keep the [25 Windows x64 entries](rust-windows.txt)
  and [additional moxcms and pxfm headers](headers.txt).

Keep the existing Weedout, shadcn-svelte, PyMatting and ONNX Runtime notices
from the package. [SHA256SUMS](SHA256SUMS) covers both corrections and their
accompanying files. Use the raw files with LF line endings. From a copy of
this directory run `sha256sum -c SHA256SUMS` or compare individual files
with PowerShell `Get-FileHash -Algorithm SHA256 <file>`.

## Microsoft WebView2

Keep the [SDK license](webview2-license.txt) and [SDK notices](webview2-notice.txt)
with your copy. The Rust bindings have their own MIT notice. The WebView2 Runtime
is installed separately.

The MSVC build of webview2-com-sys 0.39.1 stages WebView2LoaderStatic.lib.
Its x64 library matches the one in [Microsoft.Web.WebView2 1.0.3800.47](https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/1.0.3800.47/microsoft.web.webview2.1.0.3800.47.nupkg)
(SHA-256 `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`).
The library SHA-256 is `89c6b872783b8f6c3cedbff618adb42082d455c615453ae10cfc753f1e8f25d8`.
The executable contains EmbeddedBrowserWebView.dll loader diagnostics and
has no WebView2Loader.dll import. The SDK notices include tools such as
ANTLR without implying they shipped.

## Native files

The ZIP contained weedout.exe (SHA-256
`11d98b74fddd55340032dc3d8e5a96d37bbdd88a4ee10ce9c532e8e7c42f0060`),
onnxruntime.dll and onnxruntime_providers_shared.dll. PE imports include
Windows system and Universal CRT APIs. The runtime DLLs also depend on
Visual C++ runtime libraries. The ZIP did not include those prerequisites.

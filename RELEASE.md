# Portable releases

Publication approved for v0.1.1

**v0.1.0 downloads retired.** Preserve the first commit, source tag and
[audit record](AUDIT.md#published-v010). Keep the original packages for
review only. Never rewrite history to
satisfy the original [#24](https://github.com/c3d-gg/weedout/issues/24) gates.

## First release evidence

1. **Partial before commit.** The [root review](https://github.com/c3d-gg/weedout/blob/800671595ef2d91e7cb12f21d568d0815aa48c45/RELEASE.md)
   records MIT, reuse rights and first-release-only Windows startup and
   idle memory exceptions. Complete acceptance, precommit inventory
   execution, clean installs, hardware coverage and third-party clearance
   remain unverified for that stage.
2. **Clean ancestry verified.** Single parentless root
   `800671595ef2d91e7cb12f21d568d0815aa48c45`, tree
   `9580151b78a8967c5f9f6feaf3c3f00f12522a78`. All 138 paths match
   its SOURCE.txt. No Actions runs were found for that SHA. Exact-root
   fresh rebuild, CI and installed smoke remain unverified.
3. **Publication verified.** The public MIT repository's lightweight
   [v0.1.0 tag](https://github.com/c3d-gg/weedout/tree/v0.1.0)
   points to `457b91f0ffccfd859ef5ac19083e9117c1521a2c`, 129 commits
   beyond root. All 181 paths match its inventory. [Windows CI](https://github.com/c3d-gg/weedout/actions/runs/49367300573)
   and [dispatched packaging](https://github.com/c3d-gg/weedout/actions/runs/49367289825)
   passed on the tag, including Windows 2025 and Ubuntu 24.04 package
   smoke. [Closure of #1](https://github.com/c3d-gg/weedout/issues/1#issuecomment-7710883968)
   and [download hashes](AUDIT.md#published-v010) confirm the result.
   Release notes linked prerequisites but omitted full limitations.
   No separate prior approval record for visibility and publication was
   found. The tagged guidance still called for review. Windows reporting
   current against live metadata verifies only the same-version case.

## v0.1.1 decisions

The maintainer authorized shipping v0.1.1 as-is with the limitations
disclosed in the [release notes](RELEASE-NOTES.md). Performance targets
remain unmet and third-party licensing review continues separately.

Keep the [six tickets](https://github.com/c3d-gg/weedout/issues/52)
open until verified or explicitly resolved by the maintainer.

- **#23 blocked.** Address missing published notices, confirm private
  reporting, clear dependency and runtime terms, model conversions and
  NVIDIA setup or remove unresolved delivery paths. See the [audit](AUDIT.md)
  and [third-party index](THIRD_PARTY.md).
- **#10 and #25 partial.** See [input](IMPORT-CHECKS.md) and
  [window](WINDOW-CHECKS.md) evidence. Repeat physical input, protected
  close and placement across real displays and scale changes.
- **#22 failed intermittently.** Investigate Linux shutdown and repeat
  on clean systems including Ubuntu 24.04 and Wayland. Trace accesses
  during upgrade and removal.
- **#15 unresolved.** Repeat [measurements](PERFORMANCE.md) on final
  inputs, investigate inference and export misses, verify interaction,
  memory and hardware coverage and obtain decisions on any misses.
  Neither Windows exception carries forward.
- **#24 partial.** Repeat inventory, contributor CI, installed acceptance,
  archive and updater checks on the exact revision proposed for release.
  See [candidate results](AUDIT.md). Rebuild when inputs change.

## Update rehearsal

On each x64 target use an empty disposable directory in `scratch` and
the absolute directory containing both candidate archives and sidecars
in `archives`. Independently compare lengths and hashes with the build
record. From the candidate checkout in Bash with cached dependencies run

```sh
git -c core.autocrlf=false archive 457b91f0ffccfd859ef5ac19083e9117c1521a2c | tar -x -C "$scratch"
cat scripts/update-fixture.rs >> "$scratch/apps/desktop/src-tauri/src/updates.rs"
(cd "$scratch" && WEEDOUT_ARCHIVES="$archives" cargo test --release --offline --locked -p weedout --bin weedout updates::)
```

The test derives synthetic metadata from sidecars and lengths and exercises
tagged selection and saving with local streams and temporary destinations.
Production reads GitHub asset digests. Run the [desktop tests](apps/desktop/tests/updates.mjs)
separately for opt-in, offline and private editing behavior with a simulated
Tauri bridge. Neither test exercises the shipped executable over HTTPS.
Use a disconnected disposable guest with guest-only fixture trust and
private Downloads for that check. Serve latest-release metadata and exact
asset paths, repeat with damaged bytes and existing files, check request
counts and private edits through completion, then destroy the guest.
Never redirect host traffic or use personal data.

## Publication procedure

Review paths, lockfiles, fixtures, binaries and notices. Run the
[inventory and contributor checks](CONTRIBUTING.md) before [packaging](PACKAGING.md).
Confirm the desktop Cargo version and lockfile agree. Use **Portable releases**
with **Publish** unchecked for a rehearsal. Ordinary main pushes run CI.
Record revision, OS, prerequisites, hashes, coverage and limitations.
Review [release notes](RELEASE-NOTES.md) against the exact candidate,
including versioned links, prerequisites, tested behavior and unresolved
limitations. Obtain explicit maintainer authorization before tagging or
publication. Only then replace the pending line above with the single line
`Publication approved for vX.Y.Z` using the reviewed version and record
the authorization. A maintainer must verify the final commit including
that line and set the repository variable `REVIEWED_RELEASE_SHA` to its
full commit SHA. Both publication paths require an exact match. A later
commit needs fresh review even if the version is unchanged. Clear the
variable after publication or withdrawal and reset the line to pending
when preparing the next candidate. Rehearsals need neither approval.

On approval use the reviewed main revision with **Publish** selected or
push its matching stable vX.Y.Z tag. Both jobs build and test packages.
Verify actual workflow outputs since rebuilds can change hashes. Only
the publish job writes releases. Publish the tested archives and checksums
with prerequisites and limitations. Never upload caches, profiles, models
or NVIDIA files. Re-download both, verify hashes against sidecars and
GitHub digests, check latest metadata names and sizes and repeat Settings
→ Updates from the prior version in isolated guests. Verify downloaded
bytes and preservation, then confirm the new build is current.

## Candidate scope

[SOURCE.txt](SOURCE.txt) is the exact repository inventory. The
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

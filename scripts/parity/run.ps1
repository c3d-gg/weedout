#requires -Version 7.4
# Use a fresh shell and scratch directory. Run from the Weedout workspace root.
param(
    [Parameter(Mandatory)][string]$History,
    [Parameter(Mandatory)][string]$Scratch,
    [Parameter(Mandatory)][ValidateSet('cpu','cuda')][string]$Device
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$dest = (New-Item -ItemType Directory -Path $Scratch).FullName
$rev = '6f0e3faa8f50397fe8acb52c6731038aceaa6255'
git -C $History archive --format=tar --output="$dest/source.tar" $rev processing setup Cargo.lock
tar -xf "$dest/source.tar" -C $dest
@"
[workspace]
members = ["processing", "setup"]
resolver = "3"
"@ | Set-Content "$dest/Cargo.toml"
New-Item -ItemType Directory "$dest/processing/examples" | Out-Null
Copy-Item "$PSScriptRoot/reference.rs" "$dest/processing/examples"
$env:WEEDOUT_REFERENCE = "$dest/reference"
$env:WEEDOUT_DEVICE = $Device
$env:BGREMV_CUDA = "$dest/missing"
if ($Device -eq 'cuda') {
    if (!$env:WEEDOUT_CUDA_DIR) { throw 'Supply a verified CUDA directory' }
    $env:BGREMV_CUDA = $env:WEEDOUT_CUDA_DIR
    $env:ORT_DYLIB_PATH = $null
} elseif (!$env:ORT_DYLIB_PATH) { throw 'Supply a trusted CPU runtime' }
# Prune the historical workspace lockfile to the two extracted crates, offline.
# Keep the compiler cache separate from each run's evidence directory.
$cache = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$referenceTarget = Join-Path $cache 'parity-reference'
cargo build --release --offline --target-dir $referenceTarget --manifest-path "$dest/Cargo.toml" -p bgremv-processing --example reference
cargo run --release --offline --locked --target-dir $referenceTarget --manifest-path "$dest/Cargo.toml" -p bgremv-processing --example reference |
    Tee-Object "$dest/reference.log"

$runs = if ($Device -eq 'cpu') { 'cpu','fallback' } else { 'cuda' }
foreach ($run in $runs) {
    $env:WEEDOUT_DEVICE = $run
    $env:WEEDOUT_OUTPUT = "$dest/$run"
    cargo test --release --offline --locked -p weedout-application --test parity -- --ignored --exact processing_matrix --nocapture |
        Tee-Object "$dest/$run.log"
}
if ($Device -eq 'cuda') {
    & "$PSScriptRoot/memory.ps1" "$dest/switches"
}
$env:WEEDOUT_MODEL_DIR = $env:WEEDOUT_CUDA_DIR = $env:ORT_DYLIB_PATH = "$dest/missing"
foreach ($run in $runs) {
    $env:WEEDOUT_DEVICE = $run
    $env:WEEDOUT_OUTPUT = "$dest/$run"
    cargo test --release --offline --locked -p weedout-application --test parity -- --ignored --exact saved_mattes_reopen_offline --nocapture |
        Tee-Object "$dest/$run-reopen.log"
}

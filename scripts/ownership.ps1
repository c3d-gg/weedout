param(
    [ValidateSet('Fresh','Check','Record')][string]$Mode,
    [string]$Root,
    [string]$Link
)
$ErrorActionPreference = 'Stop'
$manifest = Join-Path $Root 'ownership.json'
$app = Join-Path $Root 'app'
$paths = @('Uninstall.exe', 'Start', 'PAYLOAD_PLACEHOLDER')

# Refuse junctions, symlinks and unreadable paths before touching an installation.
function Find-Entry($Path) {
    try { $entry = Get-Item -Force -LiteralPath $Path }
    catch [System.Management.Automation.ItemNotFoundException] { return }
    if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw "Linked path: $Path" }
    return $entry
}

foreach ($dir in (Split-Path $Root), $Root, $app, (Split-Path $Link)) {
    $entry = Find-Entry $dir
    if ($entry -and !$entry.PSIsContainer) { throw "Expected directory: $dir" }
}
$record = Find-Entry $manifest
if ($Mode -eq 'Fresh' -and $record) { throw 'Existing ownership record' }
if ($Mode -eq 'Check') {
    if (!$record) { throw 'Missing ownership record' }
    $previous = Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json
    foreach ($required in 'Uninstall.exe', 'Start', 'app\weedout.exe') {
        if ($previous.$required -notmatch '^[0-9A-F]{2}(-[0-9A-F]{2}){31}$') {
            throw 'Invalid ownership record'
        }
    }
}
$hashes = @{}
foreach ($name in $paths) {
    $path = if ($name -eq 'Start') { $Link } else { Join-Path $Root $name }
    $entry = Find-Entry $path
    if (!$entry -and $Mode -ne 'Record') { continue }
    if (!$entry -or $entry.PSIsContainer -or $Mode -eq 'Fresh') { throw "Conflict: $path" }
    if ($name -eq 'Start') {
        $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($Link)
        if ($shortcut.TargetPath -ne (Join-Path $app 'weedout.exe') -or $shortcut.Arguments) {
            throw 'Unexpected Start shortcut'
        }
    }
    $stream = [IO.File]::OpenRead($path)
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hashes[$name] = [BitConverter]::ToString($sha.ComputeHash($stream)) }
    finally { $stream.Dispose(); $sha.Dispose() }
    if (!$hashes[$name] -or ($Mode -eq 'Check' -and $previous.$name -ne $hashes[$name])) {
        throw "Unowned file: $path"
    }
}
if ($Mode -eq 'Record') {
    $hashes | ConvertTo-Json | Set-Content -LiteralPath $manifest -Encoding ASCII
}

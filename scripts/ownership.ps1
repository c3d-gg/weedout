param(
    [ValidateSet('Fresh','Check','Install','Update')][string]$Mode,
    [string]$Root,
    [string]$Link,
    [string]$Stage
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
$fresh = $Mode -in 'Fresh', 'Install'
$record = Find-Entry $manifest
if ($fresh -and $record) { throw 'Existing ownership record' }
if (!$fresh) {
    if (!$record) { throw 'Missing ownership record' }
    $previous = Get-Content -LiteralPath $manifest -Raw | ConvertFrom-Json
    foreach ($required in 'Uninstall.exe', 'Start', 'app\weedout.exe') {
        if ($previous.$required -notmatch '^[0-9A-F]{2}(-[0-9A-F]{2}){31}$') {
            throw 'Invalid ownership record'
        }
    }
}
function Digest($path) {
    $stream = [IO.File]::OpenRead($path)
    $sha = [Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($sha.ComputeHash($stream)) }
    finally { $stream.Dispose(); $sha.Dispose() }
}

$owned = @{}
foreach ($name in $paths) {
    $path = if ($name -eq 'Start') { $Link } else { Join-Path $Root $name }
    $entry = Find-Entry $path
    if (!$entry) { continue }
    if ($entry.PSIsContainer -or $fresh) { throw "Conflict: $path" }
    if ($name -eq 'Start') {
        $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($Link)
        if ($shortcut.TargetPath -ne (Join-Path $app 'weedout.exe') -or $shortcut.Arguments) {
            throw 'Unexpected Start shortcut'
        }
    }
    if ($previous.$name -ne (Digest $path)) { throw "Unowned file: $path" }
    $owned[$name] = $true
}
if ($Mode -in 'Fresh','Check') { return }

# Keep names from reviewed releases here when dropping them from the payload.
# Never turn a key from ownership.json into a filesystem path.
$released = @(
    'LICENSE', 'LICENSE.shadcn-svelte.md', 'THIRD_PARTY.md', 'PACKAGING.md', 'UI-README.md',
    'PyMatting-LICENSE', 'DEPENDENCIES.txt', 'ORT-LICENSE', 'ORT-ThirdPartyNotices.txt',
    'onnxruntime.dll', 'onnxruntime_providers_shared.dll', 'PACKAGE_FORMAT'
)

# Stage beside each destination so even a redirected Start menu uses local renames.
$changes = @()
$hashes = @{}
try {
    [IO.Directory]::CreateDirectory($app) | Out-Null
    foreach ($dir in $Stage, (Join-Path $Stage 'app')) {
        if (!(Find-Entry $dir).PSIsContainer) { throw "Missing staging directory: $dir" }
    }
    if (!$fresh) {
        foreach ($file in $released) {
            $name = "app\$file"
            if ($name -in $paths -or !$previous.$name) { continue }
            $path = Join-Path $app $file
            $entry = Find-Entry $path
            if ($entry -and !$entry.PSIsContainer -and $previous.$name -eq (Digest $path)) {
                $backup = Join-Path $app ([Guid]::NewGuid().ToString() + '.bak')
                $changes += @{ Path = $path; Backup = $backup; Replace = $true }
            }
        }
    }
    $publish = @($paths | Where-Object { $_ -ne 'Start' }) + @('Start','ownership.json')
    foreach ($name in $publish) {
        $path = if ($name -eq 'Start') { $Link } else { Join-Path $Root $name }
        $extension = if ($name -eq 'Start') { '.lnk' } else { '.tmp' }
        $temp = Join-Path (Split-Path $path) ([Guid]::NewGuid().ToString() + $extension)
        $change = @{ Name = $name; Path = $path; Temp = $temp; Backup = "$temp.bak"; Replace = $owned[$name] }
        $changes += $change
        if ($name -in $paths -and $name -ne 'Start') {
            $source = Find-Entry (Join-Path $Stage $name)
            if (!$source -or $source.PSIsContainer) { throw "Missing staged file: $name" }
            [IO.File]::Copy($source.FullName, $temp)
            $hashes[$name] = Digest $temp
        }
    }
    foreach ($change in $changes) {
        if ($change.Name -eq 'Start') {
            # Resolve the shortcut against the new executable at its final path.
            $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($change.Temp)
            $shortcut.TargetPath = Join-Path $app 'weedout.exe'
            $shortcut.WorkingDirectory = $app
            $shortcut.Save()
            $hashes.Start = Digest $change.Temp
        } elseif ($change.Name -eq 'ownership.json') {
            $hashes | ConvertTo-Json | Set-Content -LiteralPath $change.Temp -Encoding ASCII
            $change.Replace = $record
        }
        if ($change.Replace) {
            [IO.File]::Move($change.Path, $change.Backup)
            $change.Saved = $true
        }
        if (!$change.Temp) { continue }
        [IO.File]::Move($change.Temp, $change.Path)
        $change.Published = $true
    }
} catch {
    [array]::Reverse($changes)
    foreach ($change in $changes) {
        try {
            if ($change.Published) { [IO.File]::Delete($change.Path) }
            if ($change.Saved) { [IO.File]::Move($change.Backup, $change.Path) }
        } catch { Write-Warning $_ }
    }
    Write-Warning $_
    # Distinguish a failed transaction from a preflight ownership conflict.
    exit 3
} finally {
    foreach ($change in $changes) {
        if ($change.Temp) { [IO.File]::Delete($change.Temp) }
    }
}
foreach ($change in $changes) {
    if ($change.Saved) { [IO.File]::Delete($change.Backup) }
}

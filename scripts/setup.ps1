# Exercise the real Setup prompts and registered uninstaller on a fresh hosted VM.
param([ValidateSet('Cancel','Install','Repair','Conflict','Remove')][string]$Action, [string]$Setup, [string]$Version)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Requires a disposable GitHub-hosted runner'
}
$root = Join-Path $env:LOCALAPPDATA 'Programs\Weedout'
$app = Join-Path $root 'app\weedout.exe'
$link = Join-Path ([Environment]::GetFolderPath('Programs')) 'Weedout.lnk'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\gg.c3d.weedout'
$uninstall = Join-Path $root 'Uninstall.exe'

function Assert-Removed {
    foreach ($path in $root, $link, $key) {
        if (Test-Path -LiteralPath $path) { throw "Unexpected registration or file: $path" }
    }
}

function Assert-Installed {
    $entry = Get-ItemProperty $key
    $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
    $expected = @{
        DisplayName = 'Weedout'
        DisplayVersion = $Version
        InstallLocation = $root
        DisplayIcon = $app
        UninstallString = '"' + $uninstall + '"'
        NoModify = 1
        NoRepair = 1
    }
    foreach ($field in $expected.Keys) {
        if ($entry.$field -ne $expected[$field]) {
            throw "Setup $Action registration $field was '$($entry.$field)', expected '$($expected[$field])'"
        }
    }
    if ($shortcut.TargetPath -ne $app) { throw "Unexpected shortcut target: $($shortcut.TargetPath)" }
    foreach ($path in $app, $uninstall) {
        if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing installed file: $path" }
    }
}

if ($Action -in 'Remove','Conflict','Repair') {
    Assert-Installed
} else {
    Assert-Removed
}
if ($Action -eq 'Remove') {
    & "$PSScriptRoot\setup-process.ps1" Remove $uninstall
    Assert-Removed
    return
}

if ($Action -eq 'Conflict') {
    $original = [IO.File]::ReadAllBytes($link)
    $replacement = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
    $replacement.TargetPath = $Setup
    $replacement.Save()
    $changed = [Convert]::ToBase64String([IO.File]::ReadAllBytes($link))
    & "$PSScriptRoot\setup-process.ps1" RejectRemoval $uninstall
    if (!(Test-Path $app) -or !(Test-Path $key) -or
        [Convert]::ToBase64String([IO.File]::ReadAllBytes($link)) -ne $changed) {
        throw 'Uninstall changed files despite shortcut conflict'
    }
}
& "$PSScriptRoot\setup-process.ps1" $Action $Setup
if ($Action -eq 'Conflict') {
    if ([Convert]::ToBase64String([IO.File]::ReadAllBytes($link)) -ne $changed) {
        throw 'Setup did not reject the replacement Start shortcut'
    }
    [IO.File]::WriteAllBytes($link, $original)
    Assert-Installed
    return
}
if ($Action -eq 'Cancel') {
    Assert-Removed
    return
}
Assert-Installed

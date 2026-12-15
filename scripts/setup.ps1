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
    if ($entry.DisplayName -ne 'Weedout' -or $entry.DisplayVersion -ne $Version -or
        $entry.InstallLocation -ne $root -or $entry.DisplayIcon -ne $app -or
        $entry.UninstallString -ne ('"' + $uninstall + '"') -or
        $entry.NoModify -ne 1 -or $entry.NoRepair -ne 1 -or
        $shortcut.TargetPath -ne $app -or !(Test-Path -LiteralPath $uninstall -PathType Leaf)) {
        throw 'Setup registration failed'
    }
}

if ($Action -eq 'Remove') {
    if ((Get-ItemProperty $key).UninstallString -ne ('"' + $uninstall + '"')) {
        throw 'Unexpected uninstall command'
    }
    Start-Process -FilePath $uninstall -ArgumentList '/S' -Wait
    Assert-Removed
    return
}

if ($Action -eq 'Conflict') {
    $original = [IO.File]::ReadAllBytes($link)
    $replacement = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
    $replacement.TargetPath = $Setup
    $replacement.Save()
    $changed = [Convert]::ToBase64String([IO.File]::ReadAllBytes($link))
    Start-Process -FilePath $uninstall -ArgumentList '/S' -Wait
    if (!(Test-Path $app) -or !(Test-Path $key) -or
        [Convert]::ToBase64String([IO.File]::ReadAllBytes($link)) -ne $changed) {
        throw 'Uninstall changed files despite shortcut conflict'
    }
} elseif ($Action -eq 'Repair') {
    Assert-Installed
} else {
    Assert-Removed
}
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$process = Start-Process -FilePath $Setup -PassThru
$filter = [Windows.Automation.PropertyCondition]::new(
    [Windows.Automation.AutomationElement]::ProcessIdProperty, $process.Id)
$deadline = [DateTime]::UtcNow.AddSeconds(60)
$confirmed = $false
while (!$process.WaitForExit(200)) {
    if ([DateTime]::UtcNow -gt $deadline) { throw 'Setup timed out' }
    $windows = [Windows.Automation.AutomationElement]::RootElement.FindAll(
        [Windows.Automation.TreeScope]::Children, $filter)
    foreach ($window in $windows) {
        $controls = $window.FindAll([Windows.Automation.TreeScope]::Descendants,
            [Windows.Automation.Condition]::TrueCondition)
        $names = $controls | ForEach-Object { $_.Current.Name }
        if (!$confirmed -and ($names -like '*Install or replace Weedout*')) {
            $label = if ($Action -eq 'Cancel') { 'Cancel' } else { 'OK' }
        } elseif ($Action -eq 'Conflict' -and ($names -like '*Cannot confirm ownership*')) {
            $label = 'OK'
        } elseif ($confirmed -and ($names -contains 'Close')) {
            $label = 'Close'
        } elseif ($names -contains 'Retry') {
            throw "Unexpected prerequisite or file conflict: $names"
        } else { continue }
        $button = $controls | Where-Object {
            $_.Current.Name -eq $label -and $_.Current.IsEnabled -and
            ($label -ne 'Close' -or $_.Current.AutomationId -eq '1') -and
            $_.Current.ControlType -eq [Windows.Automation.ControlType]::Button
        } | Select-Object -First 1
        if ($button) {
            $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
            $confirmed = $true
            break
        }
    }
}
if (!$confirmed) { throw 'Setup did not ask for confirmation' }
if ($Action -eq 'Conflict') {
    if ($process.ExitCode -eq 0 -or [Convert]::ToBase64String([IO.File]::ReadAllBytes($link)) -ne $changed) {
        throw 'Setup did not reject the replacement Start shortcut'
    }
    [IO.File]::WriteAllBytes($link, $original)
    return
}
if ($Action -eq 'Cancel') {
    Assert-Removed
    return
}
if ($process.ExitCode -ne 0) { throw "Setup $Action exited with $($process.ExitCode)" }
Assert-Installed

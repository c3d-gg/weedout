# Run in a dedicated Windows PowerShell process via pnpm smoke.
param([string]$Executable, [string]$ProfileRoot, [switch]$ReuseProfile)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient

$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { '.\target' }
if (!$Executable) { $Executable = Join-Path $targetDir 'debug\weedout.exe' }
if (!$ProfileRoot) { $ProfileRoot = $targetDir }

# Windows PowerShell 5.1 can follow nested junctions during recursive removal.
function Assert-ProfileTree([IO.DirectoryInfo]$Directory) {
    foreach ($entry in $Directory.EnumerateFileSystemInfos()) {
        if ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Unexpected link in smoke profile: $($entry.FullName)"
        }
        if ($entry -is [IO.DirectoryInfo]) { Assert-ProfileTree $entry }
    }
}

$parent = (Get-Item -LiteralPath $ProfileRoot).FullName
$name = "smoke-$([guid]::NewGuid())"
$profilePath = Join-Path $parent $name
if ($ReuseProfile) {
    if (!$env:WEEDOUT_LIBRARY_DIR -or !$env:WEEDOUT_MODEL_DIR -or !$env:WEBVIEW2_USER_DATA_FOLDER) {
        throw 'Missing isolated package profile'
    }
} else {
    $env:WEBVIEW2_USER_DATA_FOLDER = $profilePath
    $env:WEEDOUT_WINDOW_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "settings"
    $env:WEEDOUT_MODEL_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "models"
    $env:WEEDOUT_CUDA_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "cuda"
    $env:WEEDOUT_LIBRARY_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "library"
}
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--disable-gpu --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND" --force-renderer-accessibility'
$app = $null
if (!$ReuseProfile) { New-Item -ItemType Directory -Path $profilePath | Out-Null }
try {
    $app = Start-Process -FilePath $Executable -PassThru
    $deadline = [DateTime]::UtcNow.AddSeconds(20)
    do {
        Start-Sleep -Milliseconds 250
        $app.Refresh()
        if ($app.HasExited) { throw "Weedout exited during startup ($($app.ExitCode))" }
        if ($app.MainWindowTitle -ne 'Weedout') { continue }

        $window = [System.Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
        $elements = $window.FindAll(
            [System.Windows.Automation.TreeScope]::Descendants,
            [System.Windows.Automation.Condition]::TrueCondition
        )
        $names = $elements | ForEach-Object { $_.Current.Name }
        if (($names -contains 'Remove a background') -and ($names -contains 'Minimize') -and
            ($names -contains 'Maximize') -and ($names -contains 'Close')) {
            if ($ReuseProfile) {
                $recent = $elements | Where-Object {
                    $_.Current.Name -eq 'square.png' -and $_.Current.ControlType.ProgrammaticName -eq 'ControlType.Button'
                } | Select-Object -First 1
                $retain = $elements | Where-Object {
                    $_.Current.ControlType.ProgrammaticName -eq 'ControlType.CheckBox' -and $_.Current.Name -like '*Save new photos*'
                } | Select-Object -First 1
                if (!$recent -or !$retain) { continue }
                $toggle = $retain.GetCurrentPattern([Windows.Automation.TogglePattern]::Pattern)
                if ($env:WEEDOUT_SMOKE_REOPEN) {
                    if ($toggle.Current.ToggleState -ne 'On') { throw 'Library preference was lost' }
                    $recent.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
                    do {
                        Start-Sleep -Milliseconds 250
                        $names = $window.FindAll([Windows.Automation.TreeScope]::Descendants,
                            [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name }
                        if ([DateTime]::UtcNow -gt $deadline) { throw 'Saved cutout did not reopen' }
                    } until ($names -contains 'Save PNG')
                } else {
                    if ($toggle.Current.ToggleState -ne 'Off') { throw 'Expected private imports' }
                    $toggle.Toggle()
                    Start-Sleep -Milliseconds 500
                }
            }
            Write-Output 'Weedout rendered the launch screen.'
            return
        }
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'Weedout did not render Home and the window controls within 20 seconds.'
} catch {
    Write-Warning "Startup failed before cleanup: $_"
    throw
} finally {
    try {
        if ($app -and !$app.HasExited) {
            $null = $app.CloseMainWindow()
            if (!$app.WaitForExit(5000)) {
                $app.Kill()
                $app.WaitForExit()
                throw 'Weedout did not close normally.'
            }
        }
        if ($app -and $app.ExitCode -ne 0) { throw "Weedout exited with $($app.ExitCode)" }
    } finally {
        # WebView2 may release its cache handles shortly after the host exits.
        for ($attempt = 0; Test-Path -LiteralPath $profilePath; $attempt++) {
            $folder = Get-Item -LiteralPath $profilePath -Force
            if ($folder.FullName -ne (Join-Path $parent $name) -or
                ($folder.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                throw 'Unexpected smoke profile path.'
            }
            try {
                Assert-ProfileTree $folder
                Remove-Item -LiteralPath $folder.FullName -Force -Recurse
                break
            } catch {
                if ($attempt -ge 10) { throw }
                Start-Sleep -Milliseconds 250
            }
        }
    }
}

# Run in a dedicated Windows PowerShell process via pnpm smoke.
param([string]$Executable, [string]$ProfileRoot)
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
$env:WEBVIEW2_USER_DATA_FOLDER = $profilePath
$env:WEEDOUT_WINDOW_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "settings"
$env:WEEDOUT_MODEL_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "models"
$env:WEEDOUT_CUDA_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "cuda"
$env:WEEDOUT_LIBRARY_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "library"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--disable-gpu --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND" --force-renderer-accessibility'
$app = $null
New-Item -ItemType Directory -Path $profilePath | Out-Null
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

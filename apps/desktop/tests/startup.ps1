# Run in a dedicated Windows PowerShell process via pnpm smoke.
param([string]$Executable = '.\target\debug\weedout.exe', [string]$ProfileRoot = (Resolve-Path target))
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient

$env:WEBVIEW2_USER_DATA_FOLDER = Join-Path $ProfileRoot "smoke-$([guid]::NewGuid())"
$env:WEEDOUT_WINDOW_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "settings"
$env:WEEDOUT_MODEL_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "models"
$env:WEEDOUT_CUDA_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "cuda"
$env:WEEDOUT_LIBRARY_DIR = Join-Path $env:WEBVIEW2_USER_DATA_FOLDER "library"
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = '--disable-gpu --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND" --force-renderer-accessibility'
$app = Start-Process -FilePath $Executable -PassThru
try {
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
        if (($names -contains 'Local background removal') -and ($names -contains 'Minimize') -and
            ($names -contains 'Maximize') -and ($names -contains 'Close')) {
            Write-Output 'Weedout rendered the launch screen.'
            return
        }
    } while ([DateTime]::UtcNow -lt $deadline)
    throw 'Weedout did not render Home and the window controls within 20 seconds.'
} finally {
    if (!$app.HasExited) {
        $null = $app.CloseMainWindow()
        if (!$app.WaitForExit(5000)) {
            $app.Kill()
            throw 'Weedout did not close normally.'
        }
    }
}

# Windows x64, PowerShell 7. Run from the workspace root in a fresh shell.
param([Parameter(Mandatory)][string]$OutputDirectory)
$ErrorActionPreference = 'Stop'
$artifacts = cargo test --offline --locked --release -p weedout-application --test parity --no-run --message-format=json
if ($LASTEXITCODE) { throw 'Build failed' }
$exe = ($artifacts | ConvertFrom-Json | Where-Object { $_.target.name -eq 'parity' -and $_.executable }).executable
$dir = (New-Item -ItemType Directory -Path $OutputDirectory).FullName
$job = Start-Process -FilePath $exe -WindowStyle Hidden -PassThru -ArgumentList '--ignored','--exact','repeat_switches_and_undo','--nocapture' -RedirectStandardOutput "$dir/switch.log" -RedirectStandardError "$dir/error.log"
$watch = [Diagnostics.Stopwatch]::StartNew()
$samples = while (!$job.HasExited) {
    $job.Refresh()
    $ram = $job.WorkingSet64
    $peak = $job.PeakWorkingSet64
    $gpu = (Get-Counter '\GPU Process Memory(*)\Dedicated Usage' -ErrorAction SilentlyContinue).CounterSamples |
        Where-Object { $_.InstanceName -like "pid_$($job.Id)_*" -and $_.Status -in 0,1 } | Measure-Object CookedValue -Sum
    [pscustomobject]@{
        elapsedMs = $watch.ElapsedMilliseconds
        workingSet = $ram
        peakWorkingSet = $peak
        dedicated = $gpu.Sum
    }
}
$job.WaitForExit()
$samples | Export-Csv "$dir/memory.csv" -NoTypeInformation
Get-Content "$dir/switch.log","$dir/error.log"
if ($job.ExitCode) { throw 'Switch test failed' }
if (!($samples.dedicated | Where-Object { $_ -gt 0 })) { throw "No valid dedicated GPU samples" }
$samples | Measure-Object peakWorkingSet,dedicated -Maximum

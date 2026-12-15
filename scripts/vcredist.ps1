# Microsoft Visual C++ v14 x64 14.52.37025. Keep the download out of the payload.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$sha256 = '7ACA0477C32519E54D888102ECF02495C8C05F83D61858A73BF75958DDC29835'
$url = "https://download.visualstudio.microsoft.com/download/pr/c5d455ba-0384-409f-a5c4-c8faba4b0205/$sha256/VC_redist.x64.exe"
$file = Join-Path $PSScriptRoot 'VC_redist.x64.exe'
try {
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -TimeoutSec 120
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash -ne $sha256) {
        throw 'Unexpected Visual C++ installer checksum'
    }
    $process = Start-Process -FilePath $file -ArgumentList '/install /passive /norestart' -Wait -PassThru
    exit $process.ExitCode
} finally {
    Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue
}

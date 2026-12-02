# Downloads the standalone yt-dlp and ffmpeg builds into a bin/ folder next to downrust.exe,
# which is where downrust looks before PATH.
#   ./scripts/fetch-bins.ps1                      -> target/release/bin
#   ./scripts/fetch-bins.ps1 -Dest target/debug/bin
param([string]$Dest = "target/release/bin")

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
New-Item -ItemType Directory -Force $Dest | Out-Null

Write-Host "yt-dlp..."
Invoke-WebRequest "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" -OutFile (Join-Path $Dest "yt-dlp.exe")

Write-Host "ffmpeg..."
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("downrust-ffmpeg-" + [guid]::NewGuid())
New-Item -ItemType Directory $tmp | Out-Null
try {
    $zip = Join-Path $tmp "ffmpeg.zip"
    Invoke-WebRequest "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl-shared.zip" -OutFile $zip
    Expand-Archive $zip -DestinationPath $tmp
    Get-ChildItem $tmp -Recurse -Include ffmpeg.exe, ffprobe.exe, *.dll | Copy-Item -Destination $Dest -Force
} finally {
    Remove-Item -Recurse -Force $tmp
}

& (Join-Path $Dest "yt-dlp.exe") --version
& (Join-Path $Dest "ffmpeg.exe") -version | Select-Object -First 1

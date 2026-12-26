$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
if ($env:OS -ne 'Windows_NT' -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64' -or $env:PROCESSOR_ARCHITEW6432) {
    throw 'Use 64-bit PowerShell on Windows x64.'
}
$env:PYTHONUTF8 = '1'
$env:PYTHONNOUSERSITE = '1'
$env:PYTHONDONTWRITEBYTECODE = '1'
$env:PIP_DISABLE_PIP_VERSION_CHECK = '1'
$dependencies = Join-Path $root 'build\deps'
$env:NLTK_DATA = Join-Path $dependencies 'nltk_data'
$env:CARGO_TARGET_DIR = Join-Path $root 'build\test\.work\cargo'
$env:SRT_BUILD_TYPE = 'test'
$env:HF_HUB_DOWNLOAD_TIMEOUT = '120'
foreach ($key in 'PYTHONHOME','PYTHONPATH') {
    Remove-Item "Env:$key" -ErrorAction SilentlyContinue
}
$basePython = Join-Path $dependencies 'python\tools\python.exe'
$vie = Join-Path $dependencies 'vieneu\Scripts\python.exe'
$melo = Join-Path $dependencies 'melotts\Scripts\python.exe'

function Invoke-Checked([string]$program, [string[]]$arguments) {
    & $program @arguments
    if ($LASTEXITCODE -ne 0) { throw "$program failed with exit code $LASTEXITCODE" }
}

function Get-Archive([string]$name, [string]$url, [string]$hash) {
    $path = Join-Path $dependencies $name
    if (!(Test-Path -LiteralPath $path)) {
        Invoke-Checked curl.exe @('-fLSs', '--retry', '3', $url, '-o', "$path.download")
        if ((Get-FileHash -LiteralPath "$path.download").Hash -ne $hash) { throw "Invalid SHA256 for $url" }
        Move-Item -LiteralPath "$path.download" -Destination $path
    }
    if ((Get-FileHash -LiteralPath $path).Hash -ne $hash) { throw "Invalid SHA256 for $path" }
    return $path
}

function Check-Tools {
    foreach ($name in 'cargo.exe','node.exe','npm.cmd','curl.exe','tar.exe') {
        if (!(Get-Command $name -ErrorAction SilentlyContinue)) { throw "$name is required. See README.md." }
    }
    Invoke-Checked node.exe @('-e', "if(process.arch !== 'x64' || Number(process.versions.node.split('.')[0]) < 22 || (process.versions.node.startsWith('22.') && Number(process.versions.node.split('.')[1]) < 12)) throw Error('Node.js x64 >=22.12 required')")
    Invoke-Checked npm.cmd @('--version')
    if (!$env:SRT_TO_SPEECH_FFMPEG) {
        $env:SRT_TO_SPEECH_FFMPEG = (Get-Command ffmpeg.exe -ErrorAction SilentlyContinue).Source
    }
    if (!$env:SRT_TO_SPEECH_FFMPEG -or ![IO.Path]::IsPathRooted($env:SRT_TO_SPEECH_FFMPEG) -or
        [IO.Path]::GetFileName($env:SRT_TO_SPEECH_FFMPEG) -ne 'ffmpeg.exe' -or !(Test-Path -LiteralPath $env:SRT_TO_SPEECH_FFMPEG -PathType Leaf)) {
        throw 'Install FFmpeg or set SRT_TO_SPEECH_FFMPEG to the absolute path of ffmpeg.exe.'
    }
    $env:SRT_TO_SPEECH_FFMPEG = (Resolve-Path -LiteralPath $env:SRT_TO_SPEECH_FFMPEG).Path
    Invoke-Checked $env:SRT_TO_SPEECH_FFMPEG @('-hide_banner','-version')
}

. "$PSScriptRoot\common.ps1"
Check-Tools
$env:PATH = "$(Split-Path -Parent $env:SRT_TO_SPEECH_FFMPEG);$env:PATH"
Invoke-Checked $vie @('-m','unittest','discover','-s','tests','-v')
Invoke-Checked npm.cmd @('test')
Invoke-Checked npm.cmd @('run','ui')
Invoke-Checked cargo.exe @('test','--locked','--manifest-path','src-tauri/Cargo.toml')

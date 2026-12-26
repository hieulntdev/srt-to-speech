param(
    [ValidateSet('test','release')][string]$BuildType = 'test',
    [switch]$Launch
)
. "$PSScriptRoot\common.ps1"
Check-Tools
$BuildType = $BuildType.ToLowerInvariant()
if ($Launch -and $BuildType -ne 'test') { throw 'Launch is for test builds only.' }
if (!(Test-Path -LiteralPath $basePython) -or !(Test-Path -LiteralPath $vie) -or
    !(Test-Path -LiteralPath 'node_modules/.bin/tauri.cmd') -or
    ($BuildType -eq 'release' -and !(Test-Path -LiteralPath $melo))) {
    throw 'Run scripts/setup.ps1 first.'
}
$app = Get-Content -LiteralPath 'src-tauri/tauri.conf.json' -Raw -Encoding UTF8 | ConvertFrom-Json
$version = $app.version
if ($version -cnotmatch '^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(-(alpha|beta|rc)\.[1-9]\d*)?$') {
    throw "Invalid application version: $version"
}
$name = "SrtToSpeech-$BuildType-$version"
$output = Join-Path $root "build\$BuildType"
$work = Join-Path $output '.work'
$env:SRT_BUILD_TYPE = $BuildType
$env:CARGO_TARGET_DIR = Join-Path $work 'cargo'

foreach ($folder in (Join-Path $root 'build'), $output) {
    if ((Test-Path -LiteralPath $folder) -and (Get-Item -LiteralPath $folder -Force).Attributes.HasFlag([IO.FileAttributes]::ReparsePoint)) {
        throw "Unexpected link: $folder"
    }
}
if (Test-Path -LiteralPath $output) {
    Invoke-Checked $basePython @('-B','-c','import shutil,sys; shutil.rmtree(sys.argv[1])',$output)
}
New-Item -ItemType Directory -Path $work -Force | Out-Null
$config = @{
    mainBinaryName = $name
    build = @{ frontendDist = "../build/$BuildType/.work/ui" }
}
$arguments = @('run','tauri','--','build','--config',"build/$BuildType/.work/tauri.json")
if ($BuildType -eq 'test') {
    $arguments += @('--debug','--no-bundle')
    $profile = 'debug'
} else {
    $template = Get-Archive 'installer.nsi' 'https://raw.githubusercontent.com/tauri-apps/tauri/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi' 'E313B8AF98F5359F0008AEFF78138E3B29E905537D79A30F4C709EACCECF4C10'
    Invoke-Checked $vie @('scripts/package_windows.py')
    $config.bundle = Get-Content -LiteralPath "$work\bundle.json" -Raw -Encoding UTF8 | ConvertFrom-Json
    $profile = 'release'
}
$json = $config | ConvertTo-Json -Depth 10
[IO.File]::WriteAllText("$work\tauri.json", $json, [Text.UTF8Encoding]::new($false))
Invoke-Checked npm.cmd ($arguments + @('--','--locked'))
$compiled = Join-Path $env:CARGO_TARGET_DIR $profile
$exe = Get-Item -LiteralPath "$compiled\$name.exe"
if ($exe.Name -cne "$name.exe" -or $exe.Length -eq 0 -or $exe.VersionInfo.ProductVersion -cne $version) {
    throw "Unexpected binary metadata: $exe"
}
if ($BuildType -eq 'release') {
    $installer = Get-Item -LiteralPath "$compiled\bundle\nsis\$($app.productName)_${version}_x64-setup.exe"
    if (!$installer.Length -or $installer.VersionInfo.ProductVersion -cne $version) {
        throw "Unexpected installer metadata: $installer"
    }
    foreach ($folder in 'backend','runtime','tools','nltk_data') {
        Move-Item -LiteralPath "$compiled\$folder" -Destination $output
    }
    Move-Item -LiteralPath $installer.FullName -Destination $output
}
Move-Item -LiteralPath $exe.FullName -Destination $output
Invoke-Checked $basePython @('-B','-c','import shutil,sys; shutil.rmtree(sys.argv[1])',$work)
Get-ChildItem -LiteralPath $output -File | ForEach-Object {
    $hash = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
    Write-Host "$($_.FullName) ($($_.Length) bytes) SHA256 $hash"
}
if ($Launch) { Invoke-Checked "$output\$name.exe" @() }

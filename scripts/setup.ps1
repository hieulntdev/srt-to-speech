param([ValidateSet('all','vieneu','melotts')][string]$Engine = 'all')
. "$PSScriptRoot\common.ps1"
Check-Tools
New-Item -ItemType Directory -Path $dependencies -Force | Out-Null
$archive = Get-Archive python.zip 'https://api.nuget.org/v3-flatcontainer/python/3.12.10/python.3.12.10.nupkg' '0EB85C2DFCCCCF1B17352DE4C397F69194035B7D37149EACC16F1147D93DE3B8'
if (!(Test-Path -LiteralPath $basePython)) {
    Expand-Archive -LiteralPath $archive -DestinationPath (Join-Path $dependencies 'python')
}
function Initialize-Environment([string]$python, [string]$folder) {
    if (!(Test-Path -LiteralPath $python)) {
        if (Test-Path -LiteralPath $folder) { throw "Unexpected existing directory $folder. Move it aside before setup." }
        Invoke-Checked $basePython @('-m','venv',$folder)
    }
    Invoke-Checked $python @('-c', "import platform,sys; assert sys.version_info[:2]==(3,12) and platform.machine()=='AMD64', 'Expected CPython 3.12 x64'; print(sys.executable,sys.version)")
}

if ($Engine -ne 'melotts') {
    Initialize-Environment $vie (Join-Path $dependencies 'vieneu')
    Invoke-Checked $vie @('-m','pip','install','--only-binary=:all:','-r','requirements.txt')
    Invoke-Checked $vie @('-m','pip','install','--no-deps','vieneu==3.3.0')
    Invoke-Checked $vie @('scripts/check_runtime.py','vieneu')
}
if ($Engine -ne 'vieneu') {
    Initialize-Environment $melo (Join-Path $dependencies 'melotts')
    Invoke-Checked $melo @('-m','pip','install','-r','requirements-melotts.txt')
    Invoke-Checked $melo @('-m','pip','install','python-mecab-ko==1.3.7','python-mecab-ko-dic==2.1.1.post2')
    Invoke-Checked $melo @('-m','pip','install','--force-reinstall','--no-deps','mecab-python3==1.0.9')
    Invoke-Checked $melo @('scripts/patch_melotts_mecab.py')
    $melosrc = Get-Archive melo.zip 'https://codeload.github.com/myshell-ai/MeloTTS/zip/209145371cff8fc3bd60d7be902ea69cbdb7965a' '3EDF1B2AB60E777691AB2EC5FBA837E278F60761C296BC5D753DA5AB8AB5754E'
    Invoke-Checked $melo @('-m','pip','install','--no-deps',$melosrc)
    if (!(Test-Path -LiteralPath (Join-Path $dependencies 'melotts\Lib\site-packages\unidic\dicdir\dicrc'))) {
        Invoke-Checked $melo @('-m','unidic','download')
    }
    Invoke-Checked $melo @('-c', "import os,nltk; [nltk.download(name,raise_on_error=True,download_dir=os.environ['NLTK_DATA']) for name in ('averaged_perceptron_tagger','averaged_perceptron_tagger_eng','cmudict')]")
    Invoke-Checked $melo @('scripts/check_runtime.py','melotts')
}
Invoke-Checked npm.cmd @('ci','--no-audit','--no-fund')
Write-Host 'Ready. Run scripts/start.ps1.'

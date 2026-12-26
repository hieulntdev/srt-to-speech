"""Stage relocatable CPython distributions and configure the NSIS bundle."""

import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DEPS = ROOT / "build/deps"
BUILD = ROOT / "build/release/.work"


def copy_runtime(source: Path, target: Path) -> None:
    base = DEPS / "python/tools"
    for filename in ("python.exe", "LICENSE.txt", "python3.dll", "python312.dll",
                     "vcruntime140.dll", "vcruntime140_1.dll"):
        shutil.copy2(base / filename, target / filename)
    ignore = shutil.ignore_patterns("__pycache__", "*.pyc", "*.pdb", "*.lib", "*.h",
                                    "pip", "pip-*.dist-info", "ensurepip", "venv")
    for name in ("DLLs", "Lib"):
        shutil.copytree(base / name, target / name, ignore=ignore)
    shutil.copytree(source / "Lib/site-packages", target / "Lib/site-packages",
                    dirs_exist_ok=True, ignore=ignore)


def stage(resources: Path) -> None:
    backend = resources / "backend"
    shutil.copytree(ROOT / "srt_to_speech", backend / "srt_to_speech", ignore=shutil.ignore_patterns("__pycache__"))
    shutil.copy2(ROOT / "backend_entry.py", backend)
    shutil.copytree(DEPS / "nltk_data", resources / "nltk_data")
    tools = resources / "tools"
    tools.mkdir()
    ffmpeg = Path(os.environ["SRT_TO_SPEECH_FFMPEG"])
    shutil.copy2(ffmpeg, tools / "ffmpeg.exe")
    license_file = ffmpeg.parent.parent / "LICENSE"
    if not license_file.is_file():
        raise FileNotFoundError(f"Missing FFmpeg license: {license_file}")
    shutil.copy2(license_file, tools / "FFmpeg-LICENSE.txt")

    for name in ("vieneu", "melotts"):
        target = resources / "runtime" / name
        target.mkdir(parents=True)
        copy_runtime(DEPS / name, target)
        tests = target / "Lib/site-packages/tests"
        if tests.is_dir():
            shutil.rmtree(tests)
        env = dict(os.environ, NLTK_DATA=str(resources / "nltk_data"))
        subprocess.run([target / "python.exe", "-s", "-X", "utf8", "-c",
                        "from srt_to_speech.bootstrap import prepare_runtime; "
                        f"prepare_runtime('{name}'); import faster_whisper, soundfile, soxr; "
                        + ("from vieneu import Vieneu" if name == "vieneu"
                           else "import torchaudio, MeCab; from melo.api import TTS; "
                                "from g2pkk import G2p; assert MeCab.Tagger().parse('テスト'); assert G2p()('테스트')")],
                       cwd=backend, env=env, check=True)


def main() -> None:
    # Solid NSIS compression buffers the entire uncompressed payload, which
    # exceeds the 32-bit compiler's limit for the two Python distributions.
    template = (DEPS / "installer.nsi").read_text(encoding="utf-8")
    original = 'SetCompressor /SOLID "{{compression}}"'
    if template.count(original) != 1:
        raise ValueError("Unexpected NSIS compressor configuration")
    template = template.replace(original, 'SetCompressor "{{compression}}"\n  SetDatablockOptimize off')
    custom = BUILD / "installer-nonsolid.nsi"
    custom.write_text(template, encoding="utf-8")
    # Use a fresh resource tree to avoid stale wheels or generated files.
    resources = BUILD / "resources"
    stage(resources)
    mapping = {str(path): path.name for path in resources.iterdir()}
    config = BUILD / "bundle.json"
    bundle = {"resources": mapping, "windows": {"nsis": {"template": str(custom)}}}
    config.write_text(json.dumps(bundle), encoding="utf-8")


if __name__ == "__main__":
    main()

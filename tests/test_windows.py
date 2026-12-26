from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import wave
import zipfile

import psutil

from backend_entry import _extract_preview
from srt_to_speech.audio_validation import time_stretch
from srt_to_speech.pipeline import _json_event
from srt_to_speech.windows_paths import windows_path
from srt_to_speech.tts import hardware
from srt_to_speech.zsp import create_zsp, validate_zsp


class WindowsTests(unittest.TestCase):
    def test_cuda_unavailable_uses_onnx_cpu(self):
        from unittest.mock import patch
        with patch.object(hardware, "cuda_available", return_value=False):
            plan = hardware.resolve_runtime(backend="auto", device="cuda", precision="fp32")
        self.assertEqual((plan.backend, plan.device, plan.precision), ("onnx", "cpu", "fp32"))

    def test_long_path_keeps_normal_event_destination(self):
        from contextlib import redirect_stdout
        from io import StringIO
        import json

        with tempfile.TemporaryDirectory() as folder:
            normal = Path(folder) / ("a" * 120) / ("b" * 120) / "Dữ liệu.zsp"
            path = windows_path(str(normal))
            path.parent.mkdir(parents=True)
            path.write_bytes(b"test")
            self.assertEqual(path.read_bytes(), b"test")
            output = StringIO()
            with redirect_stdout(output):
                _json_event("packaged", {"destination": str(path)})
            self.assertEqual(json.loads(output.getvalue().split(" ", 1)[1])["destination"], str(normal))
            path.unlink()
            path.parent.rmdir()
            path.parent.parent.rmdir()

    def test_locked_archive_preserves_old_version_and_preview(self):
        with tempfile.TemporaryDirectory() as path:
            root = Path(path) / "Dữ liệu thử"
            cache = root / "audio_cache"
            cache.mkdir(parents=True)
            name = "Giọng đọc.wav"
            with wave.open(str(cache / name), "wb") as wav:
                wav.setparams((1, 2, 24000, 0, "NONE", ""))
                wav.writeframes(bytes(48000))
            (root / "project.json").write_text(
                '[{"index":1,"start":0,"end":1,"content":"Chào","speaker_name":"A",'
                '"audio_filename":"Giọng đọc.wav"}]', encoding="utf8"
            )
            archive = root / "Thử.zsp"
            create_zsp(root, archive)
            original = archive.read_bytes()
            with zipfile.ZipFile(archive):
                with self.assertRaises(PermissionError):
                    create_zsp(root, archive)
            self.assertEqual(original, archive.read_bytes())
            self.assertFalse((root / "Thử.zsp.tmp").exists())
            archive.chmod(0o444)
            try:
                with self.assertRaises(PermissionError):
                    create_zsp(root, archive)
                self.assertEqual(archive.read_bytes(), original)
            finally:
                archive.chmod(0o666)
            create_zsp(root, archive)
            validate_zsp(archive)
            _extract_preview(archive, name, root / "nghe thử")
            self.assertEqual((root / "nghe thử" / name).read_bytes(), (cache / name).read_bytes())

    def test_ffmpeg_unicode_paths(self):
        with tempfile.TemporaryDirectory() as folder:
            src = Path(folder) / "Bản gốc.wav"
            dst = Path(folder) / "Đã chỉnh.wav"
            with wave.open(str(src), "wb") as wav:
                wav.setparams((1, 2, 24000, 0, "NONE", ""))
                wav.writeframes(b"\x00\x01\x00\xff" * 12000)
            time_stretch(src, dst, 2.0)
            with wave.open(str(dst), "rb") as wav:
                self.assertEqual((wav.getframerate(), wav.getsampwidth(), wav.getnchannels()), (24000, 2, 1))
                self.assertLess(wav.getnframes(), 24000)

    def test_disconnect_stops_worker_and_child(self):
        code = """
from srt_to_speech.windows_job import watch_parent
import subprocess, sys, time
watch_parent()
import numpy
child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
print(child.pid, flush=True)
time.sleep(30)
"""
        with subprocess.Popen([sys.executable, "-c", code], stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE, cwd=Path(__file__).resolve().parents[1]) as worker:
            child = psutil.Process(int(worker.stdout.readline()))
            worker.stdin.close()
            worker.wait(timeout=10)
            child.wait(timeout=10)
            self.assertFalse(child.is_running())

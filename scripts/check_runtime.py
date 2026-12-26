"""Verify actual imports and native libraries, without loading inference models."""

from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from srt_to_speech import bootstrap


def check(engine: str) -> None:
    bootstrap.prepare_runtime(engine)
    import av
    import ctranslate2
    import faster_whisper
    import numpy
    import onnxruntime
    import soundfile
    import soxr

    assert "CPUExecutionProvider" in onnxruntime.get_available_providers()
    assert "MP3" in soundfile.available_formats()
    assert "int8" in ctranslate2.get_supported_compute_types("cpu")
    print(f"{engine}: NumPy {numpy.__version__}, PyAV {av.__version__}, ONNX {onnxruntime.__version__}")
    if engine == "vieneu":
        from vieneu import Vieneu
        import kaldi_native_fbank
        import sea_g2p
    else:
        import torch
        import torchaudio
        import MeCab
        import nltk
        from g2pkk import G2p
        from melo.api import TTS

        assert MeCab.Tagger().parse("テスト")
        assert G2p()("테스트")
        nltk.data.find("taggers/averaged_perceptron_tagger_eng")
        nltk.data.find("corpora/cmudict")
        print(f"Torch {torch.__version__}, TorchAudio {torchaudio.__version__}, CUDA {torch.cuda.is_available()}")


if __name__ == "__main__":
    check(sys.argv[1])

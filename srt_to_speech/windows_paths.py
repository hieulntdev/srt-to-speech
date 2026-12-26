"""Windows paths for worker file I/O and the public event stream."""

import os
from pathlib import Path


def windows_path(value: str) -> Path:
    # Leave room for the retry directory and the generated WAV suffixes.
    absolute = os.path.abspath(value)
    if len(absolute.encode("utf-16-le")) < 360 or absolute.startswith("\\\\?\\"):
        return Path(value)
    if absolute.startswith("\\\\"):
        return Path("\\\\?\\UNC\\" + absolute[2:])
    return Path("\\\\?\\" + absolute)


def display_path(path: str) -> str:
    if path.startswith("\\\\?\\UNC\\"):
        return "\\\\" + path[8:]
    return path.removeprefix("\\\\?\\")

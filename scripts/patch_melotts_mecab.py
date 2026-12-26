"""Make Japanese and Korean MeCab bindings coexist on Windows.

The two distributions use package directory names that differ only by case:
``MeCab`` and ``mecab``. The default Windows filesystem merges those directories.
Keep mecab-python3's public ``MeCab`` package, then point g2pkk and the Korean
wrapper directly at the Korean submodules that remain in that shared directory.
"""

from __future__ import annotations

from importlib.metadata import distribution
from pathlib import Path


def replace_once(path: Path, old: str, new: str) -> None:
    source = path.read_text(encoding="utf-8")
    if new in source:
        return
    if old not in source:
        raise RuntimeError(f"expected MeloTTS compatibility target not found in {path}")
    path.write_text(source.replace(old, new, 1), encoding="utf-8")


def main() -> None:
    g2pkk = Path(distribution("g2pkk").locate_file("g2pkk/g2pkk.py"))
    korean_mecab = Path(
        distribution("python-mecab-ko").locate_file("mecab/mecab.py")
    )

    # NTFS preserves the casing of the first directory created. CPython checks
    # the spelling even on a case-insensitive volume.
    package = korean_mecab.parent
    japanese = package.with_name("MeCab")
    if not any(item.name == "MeCab" for item in package.parent.iterdir()):
        package.rename(japanese)
    korean_mecab = japanese / "mecab.py"

    # g2pkk 0.1.2 otherwise tries to install eunjeon at runtime on Windows.
    source = g2pkk.read_text(encoding="utf8")
    start = source.index("    def check_mecab(self):")
    end = source.index("    def idioms(", start)
    if 'pip install eunjeon' in source[start:end]:
        source = source[:start] + """    def check_mecab(self):
        if not importlib.util.find_spec("MeCab.mecab"):
            raise ImportError("Missing python-mecab-ko")

    def get_mecab(self):
        from MeCab.mecab import MeCab
        return MeCab()

""" + source[end:]
        g2pkk.write_text(source, encoding="utf8")
    elif "from MeCab.mecab import MeCab" not in source[start:end]:
        raise RuntimeError("Unexpected g2pkk layout")

    replace_once(
        korean_mecab,
        "from mecab.types import Dictionary, Morpheme",
        "from MeCab.types import Dictionary, Morpheme",
    )
    replace_once(
        korean_mecab,
        "from mecab.utils import create_lattice, ensure_list, to_csv",
        "from MeCab.utils import create_lattice, ensure_list, to_csv",
    )
    print("MeCab compatibility patch: ready")


if __name__ == "__main__":
    main()

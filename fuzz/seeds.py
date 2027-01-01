"""Writes the cases of docs/spec/cases as a starting corpus for the fuzz targets.

python3 fuzz/seeds.py    (writes fuzz/corpus/, which is not committed)
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "docs" / "spec" / "tools"))

from mkmsg import build, wrap_rtf  # noqa: E402


def cases(pattern):
    for path in sorted((ROOT / "docs" / "spec" / "cases").glob(pattern)):
        yield from json.loads(path.read_text("utf-8"))


def write(target, name, data):
    directory = ROOT / "fuzz" / "corpus" / target
    directory.mkdir(parents=True, exist_ok=True)
    (directory / name).write_bytes(data)


def main():
    for case in cases("msg-*.json"):
        message = build(case["recipe"])
        write("message", case["id"], message)
        write("container", case["id"], message)
        for attachment in case["recipe"].get("attachments", []):
            for number, value in attachment.get("props", []):
                if number == "37010102" and isinstance(value, dict) and "text" in value:
                    write("mime", case["id"], value["text"].encode())
    for case in cases("rtf-*.json"):
        rtf = case["rtf"].encode("latin-1")
        write("rtf", case["id"], rtf)
        write("rtf", case["id"] + "-packed", wrap_rtf(rtf, "lzfu"))
    for path in (ROOT / "crates" / "pdf-pages" / "tests" / "data").iterdir():
        write("pdf", path.name, path.read_bytes())


if __name__ == "__main__":
    main()

"""Every stream of a message, in one archive."""

from __future__ import annotations

import zipfile
from pathlib import Path


def _member(path):
    """A name in the archive that leads nowhere else."""
    parts = [part.replace("/", "_").replace("\\", "_") for part in path]
    return "/".join(f"_{part}" if part in ("", ".", "..") else part for part in parts)


def save(message, path):
    folder = Path(path)
    folder.mkdir(parents=True, exist_ok=True)
    if (folder / "raw.zip").exists():
        raise FileExistsError(f'File "{folder / "raw.zip"}" already exists.')
    with zipfile.ZipFile(folder / "raw.zip", "x", zipfile.ZIP_DEFLATED) as archive:
        own = len(message._path)
        for stream in sorted(message.listDir(), key=str):
            is_text = tuple(stream)[-1].upper().endswith(("001F", "001E"))
            name = f"{_member(tuple(stream)[own:])}/contents.{'txt' if is_text else 'bin'}"
            archive.writestr(zipfile.ZipInfo(name), _content(message, stream), zipfile.ZIP_DEFLATED)


def _content(message, stream):
    return message.getStream(stream, prefix=False) or b""

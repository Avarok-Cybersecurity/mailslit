"""Writes what one of the two packages saves for every file of a directory, as JSON lines.

    python saved.py extract_msg|mailslit DIRECTORY OUTPUT

Every file is saved in each of the ways below, into an empty folder. A line holds the names of all
files that were written, and the hashes of their contents.
"""

import hashlib
import importlib
import json
import logging
import pathlib
import re
import sys
import tempfile
import warnings
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "docs" / "spec" / "tools"))

from readcfb import MAGIC, read_cfb

WAYS = {
    "text": {},
    "html": {"html": True},
    "prepared html": {"html": True, "preparedHtml": True},
    "rtf": {"rtf": True},
    "json": {"json": True},
    "any body": {"html": True, "allowFallback": True, "skipBodyNotFound": True},
    "messages as files": {"extractEmbedded": True, "skipBodyNotFound": True},
    "attachments": {"attachmentsOnly": True, "contentId": True, "skipHidden": True},
    "header": {"saveHeader": True, "skipEmbedded": True, "skipBodyNotFound": True},
    "raw": {"raw": True, "skipBodyNotFound": True},
}
RANDOM_IN_JSON = re.compile(rb"UnknownFilename [A-Z0-9]{5}")
RANDOM = re.compile(r"UnknownFilename [A-Z0-9]{5}")


def told(data):
    """A short form of a content, in which equal contents are equal."""
    if data[:8] == MAGIC:
        streams = {name: told(value or b"") for name, value in read_cfb(data).items()}
        return {"streams": streams}
    start = data[:400].decode("utf-8", "backslashreplace")
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest(), "start": start}


def contents(folder):
    found, own = {}, json.dumps(str(folder))[1:-1].encode()
    # By size, because some names are random.
    paths = sorted(pathlib.Path(folder).rglob("*"), key=lambda path: (path.stat().st_size, path))
    for path in paths:
        name = RANDOM.sub("UnknownFilename ?????", path.relative_to(folder).as_posix())
        while name in found:
            name += " (another)"
        if path.is_dir():
            continue
        if path.name == "raw.zip":
            with zipfile.ZipFile(path) as archive:
                # The original adds what a stream means to its name.
                found[name] = {
                    re.sub(r" - .*(?=/contents)", "", inner): told(archive.read(inner))
                    for inner in archive.namelist()
                }
            continue
        # JSON files name the attachments with their folder.
        found[name] = told(RANDOM_IN_JSON.sub(b"Unknown", path.read_bytes().replace(own, b"$")))
    return found


def save(package, path, options):
    with tempfile.TemporaryDirectory() as folder:
        try:
            with package.openMsg(str(path)) as item:
                item.save(customPath=folder, **options)
        except Exception as error:
            return {"error": type(error).__name__, "text": str(error).replace(folder, "$")[:200]}
        return contents(folder)


def exported(package, path):
    try:
        with package.openMsg(str(path)) as item:
            return {"file": told(item.exportBytes())}
    except Exception as error:
        return {"error": type(error).__name__, "text": str(error)[:200]}


def main(package, directory, output):
    warnings.simplefilter("ignore")
    logging.disable()
    package = importlib.import_module(package)
    with open(output, "w", encoding="utf-8") as lines:
        for path in sorted(pathlib.Path(directory).iterdir()):
            row = {way: save(package, path, options) for way, options in WAYS.items()}
            row["export"] = exported(package, path)
            lines.write(json.dumps({"file": path.name, **row}) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:])

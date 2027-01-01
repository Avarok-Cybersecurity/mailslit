#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Run the save, format, item and write cases against a package with the interface of extract-msg.

    TZ=Europe/Berlin python3 runcase.py MODULE cases/save-names.json ...    # compare, exit code 1 on a difference
    TZ=Europe/Berlin python3 runcase.py MODULE --record cases.json          # fill in "expect" in the file

Every case runs in a new empty directory. cases/README.md describes the format. Standard library only.
"""
import base64
import datetime
import enum
import hashlib
import importlib
import io
import json
import os
import pathlib
import re
import sys
import tempfile
import warnings
import zipfile

from mkmsg import build
from readcfb import MAGIC, read_cfb, read_entries

LIMIT = 4000


def content(data):
    """Archives as their members; short text as text, short binary as base64, else length and SHA-256."""
    if data[:2] == b"PK" and zipfile.is_zipfile(io.BytesIO(data)):
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            return {"zip": [[name_of(i.filename), content(archive.read(i))] for i in archive.infolist()]}
    if data[:8] == MAGIC:
        return {"cfb": {k: v if v is None else content(v) for k, v in sorted(read_cfb(data).items())}}
    if len(data) <= LIMIT:
        try:
            text = data.decode("utf-8").replace(os.getcwd(), "$CWD")
            if not re.search(r"[\0-\x08\x0b\x0c\x0e-\x1f]", text):
                return text
        except UnicodeDecodeError:
            pass
        if len(data) <= 300:
            return {"b64": base64.b64encode(data).decode()}
    return {"len": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def name_of(text):
    return re.sub(r"UnknownFilename [A-Z0-9]{5}", "UnknownFilename ?????", text)


def plain(value, cwd):
    """A JSON form of any value a call can return."""
    def sub(item):
        return plain(item, cwd)
    if isinstance(value, enum.Enum):
        if isinstance(value, enum.Flag):
            return {"flags": type(value).__name__, "value": int(value)}
        return {"enum": "%s.%s" % (type(value).__name__, value.name)}
    if value is None or isinstance(value, (bool, int, float)):
        return value
    if isinstance(value, str):
        return name_of(value.replace(cwd, "$CWD"))
    if isinstance(value, bytes):
        text = content(value)
        return {"bytes": text} if isinstance(text, str) else text
    if isinstance(value, datetime.timedelta):
        return {"timedelta": value.total_seconds()}
    if isinstance(value, datetime.datetime):
        kind = "datetime" if type(value) is datetime.datetime else type(value).__name__
        return {kind: value.isoformat()}
    if isinstance(value, pathlib.PurePath):
        return {"Path": sub(str(value))}
    if isinstance(value, dict):
        return {"dict": [[sub(k), sub(v)] for k, v in value.items()]}
    if hasattr(value, "__next__"):
        value = list(value)
    if isinstance(value, (list, tuple, set, frozenset)):
        return {type(value).__name__: [sub(v) for v in value]}
    if hasattr(value, "as_string"):  # a message of the email package; its boundaries are random
        text, known = value.as_string(), re.findall(r'boundary="([^"]+)"', value.as_string())
        for number, boundary in enumerate(known, 1):
            text = text.replace(boundary, "BOUNDARY%d" % number)
        return {"email": name_of(text)}
    if hasattr(value, "toBytes"):  # a structure
        names = [n for n in dir(value) if not n.startswith("_") and n != "toBytes" and not callable(getattr(type(value), n, None))]
        return {"object": type(value).__name__, **{n: attempt(lambda n=n: sub(getattr(value, n))) for n in names}}
    return {"object": type(value).__name__}


def attempt(action):
    try:
        return action()
    except Exception as error:
        text = re.sub(r"Errno \d+", "Errno ?", name_of(str(error).replace(os.getcwd(), "$CWD")))
        return {"error": type(error).__name__, "message": text}


def argument(value, opened):
    if isinstance(value, dict) and "Path" in value:
        return pathlib.Path(value["Path"])
    if isinstance(value, dict) and "ZipFile" in value:
        for item in opened:
            if getattr(item, "filename", None) == value["ZipFile"]:
                return item  # one object for all calls that name the same file
        opened.append(zipfile.ZipFile(value["ZipFile"], value.get("mode", "w")))
        return opened[-1]
    if isinstance(value, dict) and "BytesIO" in value:
        opened.append(io.BytesIO())
        return opened[-1]
    if isinstance(value, dict) and "b64" in value:
        return base64.b64decode(value["b64"])
    if isinstance(value, dict) and "Msg" in value:
        return importlib.import_module(sys.argv[1]).openMsg(build(value["Msg"]))
    return value


def target(message, path):
    for name, index in re.findall(r"(\w+)|\[(\d+)\]", path):
        message = getattr(message, name) if name else message[int(index)]
    return message


def tree(root):
    found = {}
    for folder, folders, files in os.walk(root):
        for name in sorted(files):
            path = pathlib.Path(folder, name)
            found[name_of(path.relative_to(root).as_posix())] = content(path.read_bytes())
        if not files and not folders and folder != str(root):
            found[name_of(pathlib.Path(folder).relative_to(root).as_posix()) + "/"] = None
    return dict(sorted(found.items()))


def run(package, case):
    """Do the calls of a case; returns {"returns": [...], "files": {...}}."""
    results, opened, home = [], [], os.getcwd()
    with tempfile.TemporaryDirectory() as top:
        root = pathlib.Path(os.path.realpath(top), "a", "b", "cwd")
        root.mkdir(parents=True)
        os.chdir(root)
        try:
            for name, text in case.get("before", {}).items():
                pathlib.Path(name).parent.mkdir(parents=True, exist_ok=True)
                pathlib.Path(name).write_text(text, encoding="utf-8")
            source = build(case["recipe"]) if "recipe" in case else None
            if "file" in case:
                folder = pathlib.Path(top, "in")
                folder.mkdir()
                (folder / case["file"]).write_bytes(source)
                source = str(folder / case["file"])
            options = dict(case.get("options", {}))
            if "errorBehavior" in options:
                options["errorBehavior"] = package.enums.ErrorBehavior(options["errorBehavior"])
            if "insecureFeatures" in options:
                options["insecureFeatures"] = package.enums.InsecureFeatures(options["insecureFeatures"])
            if source:
                message = package.openMsg(source, **options)
            else:
                message = package.OleWriter(**{k: argument(v, opened) for k, v in options.items()})
            for path, *arguments in case["calls"]:
                def action():
                    found = target(message, path)
                    if arguments:
                        named = {k: argument(v, opened) for k, v in arguments[0].items()}
                        found = found(*[argument(v, opened) for v in arguments[1:]], **named)
                    return plain(found, str(root))
                results.append(attempt(action))
            for item in opened:
                if isinstance(item, io.BytesIO):
                    results.append({"written": plain(item.getvalue(), str(root))})
                    if "entries" in case and item.getvalue()[:8] == MAGIC:
                        results[-1]["entries"] = read_entries(item.getvalue())
                item.close()
            outside = tree(pathlib.Path(root.parent.parent))
            files = {(n[6:] if n.startswith("b/cwd/") else "$CWD/../../" + n): v for n, v in outside.items()}
            return {"returns": results, "files": {k: v for k, v in files.items() if k}}
        finally:
            os.chdir(home)


def main(argv):
    record = "--record" in argv
    package = importlib.import_module(argv[1])
    warnings.simplefilter("ignore")
    wrong = total = 0
    for name in [a for a in argv[2:] if a != "--record"]:
        with open(name, encoding="utf-8") as source:
            cases = json.load(source)
        for case in cases:
            got = attempt(lambda: run(package, case))
            total += 1
            if record:
                case["expect"] = got
            elif json.loads(json.dumps(got)) != case["expect"]:
                wrong += 1
                print("DIFFERENT", case["id"], json.dumps(got)[:600])
        if record:
            with open(name, "w", encoding="utf-8") as sink:
                sink.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=False) for c in cases) + "\n]\n")
    if not record:
        print("%d cases, %d different" % (total, wrong))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))

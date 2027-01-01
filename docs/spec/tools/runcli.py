#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Run the command line cases against a program with the interface of `python -m extract_msg`.

    python3 runcli.py "PYTHON -m MODULE" cases/cli-options.json ...    # compare, exit code 1 on a difference
    python3 runcli.py "PYTHON -m MODULE" --record cases.json           # fill in "expect" in the file

Every case runs in a new empty directory, with HOME in a second one. cases/README.md describes the format.
"""
import json
import os
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile

from mkmsg import build
from runcase import attempt, tree


def tidy(text, root):
    """Neutral paths and times. A traceback is never kept: only its lines that are not indented are."""
    kept, inside = [], False
    for line in text.replace(str(root), "$CWD").split("\n"):
        if "Traceback (most recent call last)" in line:
            inside = True
            kept.append(line.split("Traceback (most recent call last)")[0] + "<traceback>")
        elif not (inside and line[:1].isspace() or line.lstrip().startswith('File "')):
            kept.append(line)
    text = re.sub(r"Errno \d+", "Errno ?", "\n".join(kept))
    text = re.sub(r"b'\\xd0[^\n\"]{200,}'", "<bytes of the file>", text)
    return re.sub(r"\d{4}-\d\d-\d\d \d\d:\d\d:\d\d,\d{3}", "<time>", text)


def run(command, case):
    with tempfile.TemporaryDirectory() as top:
        root = pathlib.Path(os.path.realpath(top), "cwd")
        home = pathlib.Path(os.path.realpath(top), "home")
        root.mkdir()
        home.mkdir()
        for name, recipe in case.get("files", {}).items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(build(recipe) if isinstance(recipe, dict) else recipe.encode())
        before = tree(root)
        stdin = (root / case["stdin"]).read_bytes() if "stdin" in case else b""
        env = {"PATH": os.defpath, "HOME": str(home), "TZ": "Europe/Berlin", "COLUMNS": "80", "PYTHONUTF8": "1", **case.get("env", {})}
        done = subprocess.run(shlex.split(command) + case["args"], cwd=root, env=env, input=stdin,
                              capture_output=True, timeout=120, check=False)
        files = {k: tidy(v, root) if isinstance(v, str) else v for k, v in tree(root).items() if before.get(k, 0) != v}
        other = {"~/" + k: tidy(v, root) if isinstance(v, str) else v for k, v in tree(home).items()}
        return {"exit": done.returncode, "stdout": tidy(done.stdout.decode("utf-8", "replace"), root),
                "stderr": tidy(done.stderr.decode("utf-8", "replace"), root), "files": {**files, **other}}


def main(argv):
    record = "--record" in argv
    wrong = total = 0
    for name in [a for a in argv[2:] if a != "--record"]:
        with open(name, encoding="utf-8") as source:
            cases = json.load(source)
        for case in cases:
            got = attempt(lambda: run(argv[1], case))
            total += 1
            if record:
                case["expect"] = got
            elif got != case["expect"]:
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

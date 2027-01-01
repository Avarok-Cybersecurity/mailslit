"""What saving, writing and the fields of items give, against what extract-msg 0.60.2 gave."""

import json
import os
import sys
import warnings

import pytest

import mailslit

from cases import ERRORS, load
from conftest import in_berlin
from differences import ACTIONS, COMMANDS

CASES: dict = {}
for kind in ("save", "format", "write", "items", "ole"):
    CASES.update(load(f"{kind}-*.json"))
COMMAND_CASES = load("cli-*.json")

#: Errors whose text comes from Python or the system, not from either package.
NOT_OURS = ("OSError", "TypeError", "FileNotFoundError", "NotADirectoryError", "AttributeError")

posix = pytest.mark.skipif(os.name == "nt", reason="the cases were recorded with Unix paths")


def settled(value):
    """Without the texts of errors that belong to neither package."""
    if isinstance(value, list):
        return [settled(one) for one in value]
    if not isinstance(value, dict):
        return value
    if "error" in value:
        name = value["error"].rpartition(".")[2]
        name = ERRORS.get(name, name)
        return {"error": name, "message": None if name in NOT_OURS else value["message"]}
    return {key: settled(one) for key, one in value.items()}


@in_berlin
@posix
@pytest.mark.parametrize("name", CASES)
def test_action(name, monkeypatch):
    from runcase import attempt, run

    monkeypatch.setattr(sys, "argv", ["runcase.py", "mailslit"])
    monkeypatch.setitem(sys.modules, "PIL.Image", None)  # The cases were recorded without Pillow.
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        got = attempt(lambda: run(mailslit, CASES[name]))
    got, want = settled(json.loads(json.dumps(got))), settled(CASES[name]["expect"])
    if name in ACTIONS:
        assert got != want, f"no longer different: {ACTIONS[name]}"
    else:
        assert got == want


def told(text):
    """What a program said: without records of the log, the modules of classes, and usage texts."""
    lines = [line for line in text.splitlines() if line and not line.startswith("<time>")]
    last = lines[-1].rpartition("error: ")[2] if lines else ""
    return last.replace("extract_msg.exceptions.", "mailslit.exceptions.")


@posix
@pytest.mark.parametrize("name", COMMAND_CASES)
def test_command(name):
    from runcli import run

    case = COMMAND_CASES[name]
    want, got = case["expect"], run(f"{sys.executable} -m mailslit", case)
    found = [side["exit"] for side in (got, want)], [side["files"] for side in (got, want)]
    said = [(told(side["stdout"]), told(side["stderr"])) for side in (got, want)]
    same = all(one == other for one, other in (*found, said))
    assert same == (name not in COMMANDS), (found, said)

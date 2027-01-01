"""Replays the cases of docs/spec/cases: what extract-msg 0.60.2 gave for the same input."""

import base64
import datetime
import enum
import json
import pathlib
import re
import sys

import mailslit

ROOT = pathlib.Path(__file__).resolve().parent.parent
CASES = ROOT / "docs" / "spec" / "cases"
sys.path.insert(0, str(ROOT / "docs" / "spec" / "tools"))

from mkmsg import build  # noqa: E402

ATTACHMENT = (
    "type", "name", "longFilename", "shortFilename", "displayName", "extension", "cid",
    "contentId", "mimetype", "hidden", "renderingPosition", "longPathname", "createdAt",
    "modifiedAt", "data",
)  # fmt: skip


def load(pattern):
    """Every case of the files that match, by its id."""
    found = {}
    for path in sorted(CASES.glob(pattern)):
        found.update((case["id"], case) for case in json.loads(path.read_text("utf-8")))
    return found


def plain(value):
    """A value in the notation of the cases."""
    if isinstance(value, enum.Enum):
        return value.value
    if isinstance(value, bytes):
        try:
            return {"bytes": value.decode("utf-8")}
        except UnicodeDecodeError:
            return {"b64": base64.b64encode(value).decode("ascii")}
    if isinstance(value, mailslit.null_date.NullDate):
        return {"NullDate": value.isoformat()}
    if isinstance(value, datetime.datetime):
        return {"datetime": value.isoformat()}
    if isinstance(value, (list, tuple)):
        return [plain(item) for item in value]
    return value


def unwrap(expected):
    """The cases name members of enumerations and modules of errors; neither is compared."""
    if isinstance(expected, dict) and "enum" in expected:
        return expected["value"]
    if isinstance(expected, dict) and "error" in expected:
        return {**expected, "error": expected["error"].rpartition(".")[2]}
    return expected


#: Errors of the packages below extract-msg, and the classes that stand for them here.
ERRORS = {
    "Exception": "DeencapMalformedData",
    "MalformedRtf": "DeencapMalformedData",
    "MalformedEncapsulatedRtf": "DeencapMalformedData",
    "OleFileError": "InvalidFileFormatError",
}


def same_error(want, got):
    """Whether both are errors of the same class. Their texts are not compared."""
    if not all(isinstance(side, dict) and "error" in side for side in (want, got)):
        return False
    name = unwrap(want)["error"]
    return got["error"] == ERRORS.get(name, name)


def attribute(item, name):
    """The value of an attribute, or the error of reading it."""
    try:
        if name == "getFilename()":
            return re.sub(r" [A-Z0-9]{5}\.bin$", " ?????.bin", item.getFilename() or "") or None
        if name == "class":
            return type(item).__name__
        return plain(getattr(item, name, None))
    except Exception as error:
        return {"error": type(error).__name__, "message": str(error)}


def compare(item, expected, where=""):
    """What differs: place, expected and found."""
    found = []
    for name, want in expected.items():
        if name == "attachments":
            got = attribute(item, name)
            if "error" in want or "error" in got:
                if not same_error(want, got):
                    found.append((where + name, want, got))
                continue
            attachments = item.attachments
            if len(attachments) != len(want):
                found.append((where + name, len(want), len(attachments)))
            for i, (one, inner) in enumerate(zip(attachments, want)):
                found += compare(one, inner, f"{where}{name}[{i}].")
        elif name == "recipients":
            for i, (one, inner) in enumerate(zip(item.recipients, want)):
                found += compare(one, inner, f"{where}{name}[{i}].")
            if len(item.recipients) != len(want):
                found.append((where + name, len(want), len(item.recipients)))
        elif name == "named" and isinstance(want, list):
            for key, guid, value in want:
                got = plain(item.getNamedProp(key, guid))
                if got != unwrap(value):
                    found.append((f"{where}named[{key}]", value, got))
        elif name == "data" and isinstance(want, dict) and "class" in want:
            found += compare(item.data, want, f"{where}data.")
        else:
            got = attribute(item, name)
            if got != unwrap(want) and not same_error(want, got):
                found.append((where + name, want, got))
    return found


def replay(case):
    """What differs between a case and this package."""
    options, want = case.get("options", {}), case["expect"]
    try:
        item = mailslit.openMsg(build(case["recipe"]), **options)
    except Exception as error:
        got = {"error": type(error).__name__, "message": str(error)}
        return [] if same_error(want, got) else [("open", want, got)]
    if "error" in want:
        return [("open", want, "opened")]
    # An attribute that a case does not name was None in the original.
    absent = {
        name: None
        for name in ("sender", "to", "cc", "bcc", "subject", "body", "htmlBody", "rtfBody", "date")
        if name not in want
    }
    return compare(item, {**want, **absent})

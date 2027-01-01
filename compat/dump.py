"""Writes what one of the two packages reads from every file of a directory, as JSON lines.

    python dump.py extract_msg|mailslit DIRECTORY OUTPUT

Both are used through the same public names. Nothing here prints a traceback.
"""

import datetime
import enum
import hashlib
import importlib
import json
import logging
import pathlib
import sys
import warnings

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import fields

MESSAGE = (
    "classType", "subject", "sender", "to", "cc", "bcc", "date", "receivedTime", "parsedDate",
    "messageId", "inReplyTo", "isRead", "isSent", "importance", "importanceString", "sensitivity",
    "priority", "stringEncoding", "areStringsUnicode", "headerText", "headerDict", "detectedBodies",
    "body", "htmlBody", "rtfBody", "compressedRtf", "signedBody", "signedHtmlBody", "prefix",
)  # fmt: skip
RECIPIENT = (
    "name", "email", "formatted", "type", "typeFlags", "account", "smtpAddress",
    "transmittableDisplayName", "searchKey", "instanceKey", "recordKey",
)  # fmt: skip
ATTACHMENT = (
    "type", "name", "longFilename", "shortFilename", "displayName", "extension", "cid",
    "contentId", "mimetype", "hidden", "renderingPosition", "longPathname", "createdAt",
    "modifiedAt", "data",
)  # fmt: skip


def plain(value):
    if isinstance(value, enum.Enum):
        return int(value)
    if isinstance(value, datetime.datetime):
        return value.isoformat()
    if isinstance(value, bytes):
        text = value.decode("utf-8", "backslashreplace")
        digest = hashlib.sha256(value).hexdigest()
        return {"bytes": len(value), "sha256": digest, "start": text[:2000]}
    if isinstance(value, dict):
        return {key: plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(item) for item in value]
    if value is None or isinstance(value, (bool, int, float, str)):
        return value
    return str(value)


def read(item, names):
    found = {"class": type(item).__name__}
    for name in names:
        try:
            value = getattr(item, name, None)
            inner = name == "data" and hasattr(value, "classType")
            found[name] = message(value) if inner else plain(value)
        except Exception as error:
            found[name] = {"error": type(error).__name__}
    return found


def properties(item):
    """Every fixed and named property, and the streams of the item."""
    found = {}
    for name, prop in item.props.items():
        found[name] = plain(getattr(prop, "value", None))
    try:
        for name, guid in item.named.keys():  # noqa: SIM118
            try:
                found[f"{name} {guid}"] = plain(item.getNamedProp(name, guid))
            except Exception as error:
                found[f"{name} {guid}"] = {"error": type(error).__name__}
    except Exception as error:
        found["named"] = {"error": type(error).__name__}
    return found


def part(item, names):
    return {**read(item, names), "fields": fields.values(item, plain)}


def message(item):
    found = read(item, MESSAGE)
    found["properties"] = properties(item)
    found["fields"] = fields.values(item, plain)
    try:
        found["streams"] = sorted(path.upper() for path in item.slistDir())
        found["recipients"] = [part(one, RECIPIENT) for one in getattr(item, "recipients", ())]
        found["attachments"] = [part(one, ATTACHMENT) for one in item.attachments]
    except Exception as error:
        found["parts"] = {"error": type(error).__name__}
    return found


def main(name, directory, output):
    sys.tracebacklimit = 0
    logging.disable(logging.CRITICAL)
    warnings.simplefilter("ignore")
    package = importlib.import_module(name)
    with open(output, "w", encoding="utf-8") as out:
        for path in sorted(pathlib.Path(directory).iterdir()):
            try:
                found = message(package.openMsg(str(path)))
            except Exception as error:
                found = {"error": type(error).__name__}
            out.write(json.dumps({"file": path.name, **found}, sort_keys=True) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:])

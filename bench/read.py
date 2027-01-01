"""Times one package on every mail of a list, in this process.

    python read.py extract_msg|mailslit|oxmsg full|basic DIRECTORY LIST REPEAT

Prints one JSON object: for every file the best time in microseconds and a digest of what was read,
so that the caller can tell whether two packages read the same.
"""

import hashlib
import importlib
import importlib.metadata
import json
import logging
import pathlib
import sys
import time
import warnings

DISTRIBUTION = {"extract_msg": "extract-msg", "mailslit": "mailslit", "oxmsg": "python-oxmsg"}


def content(attachment):
    """The bytes, or the subject of an attached message."""
    data = attachment.data
    return data if isinstance(data, bytes) else getattr(data, "subject", None)


def full(package, path):
    """What most programs take from a mail: people, subject, date, bodies, attachments."""
    with package.openMsg(path) as msg:
        found = [msg.subject, msg.sender, msg.to, msg.cc, str(msg.date), msg.messageId]
        found += [msg.body, msg.htmlBody]
        for attachment in msg.attachments:
            found += [attachment.longFilename, attachment.shortFilename, content(attachment)]
    return found


def basic(package, path):
    """What python-oxmsg offers too."""
    with package.openMsg(path) as msg:
        found = [msg.subject, msg.sender, msg.date, msg.body]
        found += [(a.longFilename, content(a)) for a in msg.attachments]
    return found


def oxmsg(package, path):
    msg = package.Message.load(path)
    found = [msg.subject, msg.sender, msg.sent_date, msg.body]
    return found + [(a.file_name, a.file_bytes) for a in msg.attachments]


def group(package, path):
    """What the file holds, which decides how long reading takes."""
    msg = package.openMsg(path)
    if isinstance(msg, package.msg_classes.MessageSignedBase):
        return "signed"
    if package.enums.BodyTypes.HTML in msg.detectedBodies:
        return "HTML"
    html = msg.rtfBody and msg.deencapsulateBody(msg.rtfBody, package.enums.DeencapType.HTML)
    return "RTF or text" if html is None else "HTML in RTF"


def main(name, mode, directory, names, repeat):
    sys.tracebacklimit = 0
    logging.disable(logging.CRITICAL)
    warnings.simplefilter("ignore")
    started = time.perf_counter()
    package = importlib.import_module(name)
    result = {
        "import_ms": (time.perf_counter() - started) * 1e3,
        "version": importlib.metadata.version(DISTRIBUTION[name]),
        "files": {},
    }
    read = oxmsg if name == "oxmsg" else {"full": full, "basic": basic}[mode]
    for file in pathlib.Path(names).read_text("utf-8").splitlines():
        path = str(pathlib.Path(directory, file))
        try:
            read(package, path)
            best = float("inf")
            for _ in range(int(repeat)):
                started = time.perf_counter()
                found = read(package, path)
                best = min(best, time.perf_counter() - started)
        except Exception as error:
            result["files"][file] = {"error": type(error).__name__}
            continue
        digest = hashlib.sha256(repr(found).encode("utf-8", "backslashreplace")).hexdigest()
        result["files"][file] = {"us": best * 1e6, "digest": digest}
        if name == "mailslit" and mode == "full":
            result["files"][file]["group"] = group(package, path)
    print(json.dumps(result))


if __name__ == "__main__":
    main(*sys.argv[1:])

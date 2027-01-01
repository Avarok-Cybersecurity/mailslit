"""Times one package on every mail of a list, in this process.

    python read.py extract_msg|mailslit|oxmsg full|basic|save|pdf DIRECTORY LIST REPEAT

Prints one JSON object: for every file the best time in microseconds and a digest of what was read,
so that the caller can tell whether two packages read the same.
"""

import hashlib
import importlib
import importlib.metadata
import json
import logging
import pathlib
import re
import shutil
import sys
import tempfile
import time
import warnings

DISTRIBUTION = {"extract_msg": "extract-msg", "mailslit": "mailslit", "oxmsg": "python-oxmsg"}


def content(attachment):
    """The bytes, or the subject of an attached message."""
    data = attachment.data
    return data if isinstance(data, bytes) else getattr(data, "subject", None)


def full(package, path, _):
    """What most programs take from a mail: people, subject, date, bodies, attachments."""
    with package.openMsg(path) as msg:
        found = [msg.subject, msg.sender, msg.to, msg.cc, str(msg.date), msg.messageId]
        found += [msg.body, msg.htmlBody]
        for attachment in msg.attachments:
            found += [attachment.longFilename, attachment.shortFilename, content(attachment)]
    return found


def basic(package, path, _):
    """What python-oxmsg offers too."""
    with package.openMsg(path) as msg:
        found = [msg.subject, msg.sender, msg.date, msg.body]
        found += [(a.longFilename, content(a)) for a in msg.attachments]
    return found


def oxmsg(package, path, _):
    msg = package.Message.load(path)
    found = [msg.subject, msg.sender, msg.sent_date, msg.body]
    return found + [(a.file_name, a.file_bytes) for a in msg.attachments]


def save(package, path, folder):
    """The HTML with the header block, or what there is instead, and all attachments as files."""
    with package.openMsg(path) as msg:
        msg.save(customPath=folder, html=True, allowFallback=True, skipBodyNotFound=True)
    return folder


def pdf(package, path, _):
    """The mail as PDF. The two draw differently, so that only the time is compared."""
    with package.openMsg(path) as msg:
        if not msg.htmlBody:
            raise ValueError("no HTML")
        if msg.getSavePdfBody(preparedHtml=True)[:5] != b"%PDF-":
            raise ValueError("no PDF")


def saved(folder):
    """Names and contents of the files in a folder. Files without a name get a random one."""
    for path in sorted(folder.rglob("*"), key=lambda path: (path.stat().st_size, path)):
        if path.is_file():
            name = path.relative_to(folder).as_posix()
            yield re.sub("UnknownFilename .{5}", "?", name), path.read_bytes()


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
    modes = {"full": full, "basic": basic, "save": save, "pdf": pdf}
    read = oxmsg if name == "oxmsg" else modes[mode]
    with tempfile.TemporaryDirectory() as folder:
        measure(package, read, pathlib.Path(folder), directory, names, int(repeat), result)
    print(json.dumps(result))


def measure(package, read, folder, directory, names, repeat, result):
    for file in pathlib.Path(names).read_text("utf-8").splitlines():
        path = str(pathlib.Path(directory, file))
        try:
            best = float("inf")
            for turn in range(repeat + 1):
                target = folder / str(turn)
                target.mkdir()
                started = time.perf_counter()
                found = read(package, path, target)
                taken = time.perf_counter() - started
                best = min(best, taken) if turn else best
                found = list(saved(target)) if found is target else found
                shutil.rmtree(target)
        except Exception as error:
            shutil.rmtree(target)
            result["files"][file] = {"error": type(error).__name__}
            continue
        digest = hashlib.sha256(repr(found).encode("utf-8", "backslashreplace")).hexdigest()
        result["files"][file] = {"us": best * 1e6, "digest": digest}
        if package.__name__ == "mailslit" and read is full:
            result["files"][file]["group"] = group(package, path)


if __name__ == "__main__":
    main(*sys.argv[1:])

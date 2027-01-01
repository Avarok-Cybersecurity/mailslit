"""Opens files, and finds the class for what is in them."""

from __future__ import annotations

import glob
import os

from . import _mailslit, msg_classes
from ._msg_file import MSGFile
from ._storage import Shared
from .exceptions import InvalidFileFormatError, UnrecognizedMSGTypeError, UnsupportedMSGTypeError

_MAGIC = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"
#: Anything shorter cannot be a compound file, so extract-msg takes it for a path.
_SHORTEST = 1536

_EXACT = {
    "IPM": MSGFile,
    "IPM.NOTE.SMIME": msg_classes.MessageSigned,
    "IPM.NOTE.SMIME.MULTIPARTSIGNED": msg_classes.MessageSigned,
}
#: By the beginning of the class, the longer ones first.
_BY_START = (
    ("IPM.OLE.CLASS.{00061055-0000-0000-C000-000000000046}", msg_classes.MeetingException),
    ("IPM.SCHEDULE.MEETING.NOTIFICATION.FORWARD", msg_classes.MeetingForwardNotification),
    ("IPM.SCHEDULE.MEETING.CANCELED", msg_classes.MeetingCancellation),
    ("IPM.SCHEDULE.MEETING.REQUEST", msg_classes.MeetingRequest),
    ("IPM.SCHEDULE.MEETING.RESP", msg_classes.MeetingResponse),
    ("IPM.SKYPETEAMS.MESSAGE", msg_classes.Message),
    ("IPM.APPOINTMENT", msg_classes.AppointmentMeeting),
    ("IPM.STICKYNOTE", msg_classes.StickyNote),
    ("IPM.TASKREQUEST", msg_classes.TaskRequest),
    ("IPM.ACTIVITY", msg_classes.Journal),
    ("IPM.DISTLIST", msg_classes.Contact),
    ("IPM.CONTACT", msg_classes.Contact),
    ("IPM.NOTE", msg_classes.Message),
    ("IPM.POST", msg_classes.Post),
    ("IPM.TASK", msg_classes.Task),
    ("REPORT", msg_classes.Message),
)
_UNSUPPORTED = (
    "IPM.CONFIGURATION", "IPM.DOCUMENT", "IPM.OLE.CLASS", "IPM.OUTLOOK.RECALL",
    "IPM.RECALL.REPORT", "IPM.REMOTE", "IPM.REPORT", "IPM.RESEND", "IPM.SCHEDULE.MEETING",
)  # fmt: skip


def item_class(name, strict):
    """The class for a message class."""
    wanted = name.rstrip(" \0").upper()
    if wanted in _EXACT:
        return _EXACT[wanted]
    for start, found in _BY_START:
        if wanted.startswith(start):
            return found
    if wanted.startswith(_UNSUPPORTED):
        raise UnsupportedMSGTypeError(
            f'MSG type "{name}" currently is not supported by the module. If you would like '
            "support, please make a feature request."
        )
    if strict:
        raise UnrecognizedMSGTypeError(
            f'Could not recognize MSG class type "{name}". As such, there is a high chance that '
            "support may be impossible, but you should contact the developers to find out more."
        )
    return MSGFile


def open_item(shared, number, path, kwargs, source, depth):
    """The item in a storage of an open file."""
    place = (shared, number, path, kwargs, source, depth)
    name = MSGFile._inside(*place).classType
    if not name:
        raise InvalidFileFormatError(
            "File was confirmed to be an olefile, but was not an MSG file."
        )
    found = item_class(name, kwargs.get("strict", True))
    item = found._inside(*place)
    item._start()
    return item


def _read(path):
    if isinstance(path, bytes):
        if path.startswith(_MAGIC) or len(path) >= _SHORTEST:
            return path
        path = os.fsdecode(path)
    elif hasattr(path, "read"):
        if path.seekable():
            path.seek(0)
        return path.read()
    with open(path, "rb") as file:
        return file.read()


def open_file(path):
    """The container at a path, in bytes, or in an open binary file."""
    if path is None or path == "" or path == b"":
        raise ValueError(":param path: must be set and must not be empty.")
    if not isinstance(path, (str, bytes, os.PathLike)) and not hasattr(path, "read"):
        raise TypeError(f"expected a path, bytes or a file, not {type(path).__name__}")
    return Shared(_mailslit.File(_read(path)))


def source_of(path):
    """What a message says it was opened from."""
    return os.fspath(path) if isinstance(path, os.PathLike) else path


def openMsg(path, **kwargs) -> MSGFile:
    """Opens a .msg file: a path, its bytes, or an open binary file."""
    return open_item(open_file(path), 0, (), kwargs, source_of(path), 0)


def openMsgBulk(path, **kwargs) -> list[MSGFile] | tuple[Exception, str]:
    """Opens every file that a pattern with wildcards matches, or tells which one failed."""
    found = []
    for name in glob.glob(str(path)):
        try:
            found.append(openMsg(name, **kwargs))
        except Exception as error:
            for message in found:
                message.close()
            return error, name
    return found

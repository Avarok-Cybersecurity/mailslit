"""Reads and saves Outlook .msg files: the API of extract-msg, on a core written in Rust.

>>> import mailslit
>>> with mailslit.openMsg("mail.msg") as msg:  # doctest: +SKIP
...     print(msg.sender, msg.subject, msg.date)
"""

import importlib as _importlib
import logging as _logging

from . import attachments, enums, exceptions, msg_classes, null_date, properties
from ._open import openMsg, openMsgBulk
from ._pdf import MissingFontWarning, PictureTooLargeWarning
from .attachments import Attachment, AttachmentBase, SignedAttachment
from .msg_classes import Message, MSGFile
from .msg_path import MSGPath
from .ole_writer import OleWriter
from .properties import Named, NamedProperties, PropertiesStore
from .recipient import Recipient

# A program decides what it shows of the records; without a decision nothing is printed.
_logging.getLogger(__name__).addHandler(_logging.NullHandler())

__version__ = "0.2.1"


def __getattr__(name):
    """The module ``utils`` needs much of the standard library, and few programs need it."""
    if name == "utils":
        return _importlib.import_module(f"{__name__}.utils")
    raise AttributeError(f"module {__name__!r} has no attribute {name!r}")


__all__ = [
    "Attachment", "AttachmentBase", "MSGFile", "MSGPath", "Message",
    "MissingFontWarning", "Named", "NamedProperties",
    "OleWriter", "PictureTooLargeWarning",
    "PropertiesStore", "Recipient", "SignedAttachment", "attachments", "enums", "exceptions",
    "msg_classes", "null_date", "openMsg", "openMsgBulk", "properties", "utils",
]  # fmt: skip

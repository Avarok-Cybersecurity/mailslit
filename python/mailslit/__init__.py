"""Reads Outlook .msg files: the reading API of extract-msg, on a core written in Rust.

>>> import mailslit
>>> with mailslit.openMsg("mail.msg") as msg:  # doctest: +SKIP
...     print(msg.sender, msg.subject, msg.date)
"""

import logging as _logging

from . import attachments, enums, exceptions, msg_classes, null_date, properties, utils
from ._open import openMsg, openMsgBulk
from ._pdf import MissingFontWarning
from .attachments import Attachment, AttachmentBase, SignedAttachment
from .msg_classes import Message, MSGFile
from .msg_path import MSGPath
from .ole_writer import OleWriter
from .properties import Named, NamedProperties, PropertiesStore
from .recipient import Recipient

# A program decides what it shows of the records; without a decision nothing is printed.
_logging.getLogger(__name__).addHandler(_logging.NullHandler())

__version__ = "0.2.0"

__all__ = [
    "Attachment", "AttachmentBase", "MSGFile", "MSGPath", "Message",
    "MissingFontWarning", "Named", "NamedProperties",
    "OleWriter",
    "PropertiesStore", "Recipient", "SignedAttachment", "attachments", "enums", "exceptions",
    "msg_classes", "null_date", "openMsg", "openMsgBulk", "properties", "utils",
]  # fmt: skip

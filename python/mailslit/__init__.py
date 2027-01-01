"""Reads Outlook .msg files: the reading API of extract-msg, on a core written in Rust.

>>> import mailslit
>>> with mailslit.openMsg("mail.msg") as msg:  # doctest: +SKIP
...     print(msg.sender, msg.subject, msg.date)
"""

from . import attachments, enums, exceptions, msg_classes, null_date, properties
from ._open import openMsg, openMsgBulk
from .attachments import Attachment, AttachmentBase, SignedAttachment
from .msg_classes import Message, MSGFile
from .msg_path import MSGPath
from .properties import Named, NamedProperties, PropertiesStore
from .recipient import Recipient

__version__ = "0.1.0"

__all__ = [
    "Attachment", "AttachmentBase", "MSGFile", "MSGPath", "Message", "Named", "NamedProperties",
    "PropertiesStore", "Recipient", "SignedAttachment", "attachments", "enums", "exceptions",
    "msg_classes", "null_date", "openMsg", "openMsgBulk", "properties",
]  # fmt: skip

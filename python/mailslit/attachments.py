"""What is attached to a message. Names are whatever the sender wrote: never use one as a path."""

from __future__ import annotations

import logging
import random
import string
from functools import cached_property
from typing import TYPE_CHECKING

from . import _save
from ._attachment_base import AttachmentBase
from .enums import AttachmentType, ErrorBehavior
from .exceptions import (
    FeatureNotImplemented,
    InvalidFileFormatError,
    StandardViolationError,
    UnrecognizedMSGTypeError,
)

if TYPE_CHECKING:
    from email.message import Message
    from typing import Any

_log = logging.getLogger(__name__)
_NO_DATA = {
    0: "extract-msg does not support attachments of type afNone.",
    2: "extract-msg does not support attachments of type afByReference. "
    "Contact the developer for support.",
}


class Attachment(AttachmentBase):
    """A file."""

    type = AttachmentType.DATA
    _is_file = True

    @cached_property
    def data(self) -> Any:
        return self._stream(0x3701, 0x0102)

    @cached_property
    def randomFilename(self) -> str:
        letters = random.choices(string.ascii_uppercase + string.digits, k=5)
        return f"UnknownFilename {''.join(letters)}.bin"

    def regenerateRandomName(self) -> str:
        self.__dict__.pop("randomFilename", None)
        return self.randomFilename

    def getFilename(self, **kwargs) -> str | None:
        return self._asked_name(kwargs) or self.randomFilename

    def _save_to(self, target, options):
        return _save.save_file(target, self, self.data, options)


class EmbeddedMsgAttachment(AttachmentBase):
    """A message."""

    type = AttachmentType.MSG

    def __init__(self, msg, number, path, data) -> None:
        super().__init__(msg, number, path)
        self._data = data

    @property
    def data(self) -> Any:
        return self._data

    @property
    def name(self) -> str | None:
        return f"{self.displayName}.msg" if self.displayName else super().name

    def getFilename(self, **kwargs) -> str | None:
        return kwargs.get("customFilename") or self.name

    def _save_to(self, target, options):
        return _save.save_embedded(target, self, options)


class WebAttachment(AttachmentBase):
    """A link to a file that was not sent."""

    type = AttachmentType.WEB
    _NO_NAME = "Cannot get the filename of a web attachment."
    _NOT_SAVED = "Web attachments cannot be saved."

    @property
    def data(self) -> Any:
        raise NotImplementedError("Cannot get the data of a web attachment.")

    @property
    def dataType(self) -> Any:
        return None


class BrokenAttachment(AttachmentBase):
    """An attachment that could not be read, and that an option told to tolerate."""

    type = AttachmentType.BROKEN
    _NO_NAME = _NOT_SAVED = "Broken attachments cannot be saved."


class UnsupportedAttachment(AttachmentBase):
    """An attachment of a kind that is not read, and that an option told to tolerate."""

    type = AttachmentType.UNSUPPORTED


def read(msg, number, name, behavior):
    """The attachment in a storage."""
    reader, path = msg._shared.reader, (*msg._path, name)
    base = AttachmentBase(msg, number, path)
    method = base._fixed(0x3705, default=None)
    data = reader.find(number, "__substg1.0_37010102")
    if data is not None and not reader.is_storage(data):
        return Attachment(msg, number, path)
    kind, tolerated = UnsupportedAttachment, ErrorBehavior.ATTACH_NOT_IMPLEMENTED
    try:
        inner = reader.find(number, "__substg1.0_3701000D")
        if inner is not None and reader.is_storage(inner):
            if method not in (None, 5):
                raise FeatureNotImplemented("Objects of other programs are not read.")
            return EmbeddedMsgAttachment(
                msg, number, path, msg._open_inner(inner, (*path, "__substg1.0_3701000D"))
            )
        if method == 7:
            return WebAttachment(msg, number, path)
        if method == 1:
            kind, tolerated = BrokenAttachment, ErrorBehavior.STANDARDS_VIOLATION
            raise StandardViolationError("Attachments of type data MUST have a data stream.")
        unknown = f"Could not determine attachment type ({method})!"
        raise NotImplementedError(_NO_DATA.get(method or 0, unknown))
    except (NotImplementedError, FeatureNotImplemented, UnrecognizedMSGTypeError):
        if not behavior & tolerated:
            raise
        _log.exception("Error processing attachment at %s", name)
    except InvalidFileFormatError:
        if kind is UnsupportedAttachment:
            kind, tolerated = BrokenAttachment, ErrorBehavior.ATTACH_BROKEN
        if not behavior & tolerated:
            raise
        _log.exception("Error processing attachment at %s", name)
    return kind(msg, number, path)


class SignedAttachment(_save.SavedAttachment):
    """A file inside a signed message."""

    type = AttachmentType.SIGNED
    cid = contentId = None
    hidden = False
    _is_file = True

    def __init__(self, msg, part) -> None:
        self.msg = msg
        self._part = part
        self.data = self.asBytes = part.content
        self.name = self.longFilename = self.shortFilename = part.name
        self.mimetype = part.type

    @property
    def emailMessage(self) -> Message:
        """The part as an object of Python's ``email`` package."""
        return self._part.message

    def __repr__(self) -> str:
        return f"<SignedAttachment {self.name!r}>"

    @property
    def dataType(self) -> Any:
        return type(self.data)

    def getFilename(self, **kwargs) -> str | None:
        return kwargs.get("customFilename") or self.name

    def _save_to(self, target, options):
        return _save.save_file(target, self, self.data, options)

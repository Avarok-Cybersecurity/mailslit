"""What is attached to a message. Names are whatever the sender wrote: never use one as a path."""

from __future__ import annotations

import logging
from functools import cached_property
from typing import TYPE_CHECKING

from .. import _save
from .._attachment_base import AttachmentBase
from ..enums import AttachmentType, ErrorBehavior, SaveType
from ..exceptions import (
    FeatureNotImplemented,
    InvalidFileFormatError,
    StandardViolationError,
    UnrecognizedMSGTypeError,
)
from .custom_att_handler import STORAGE, CustomAttachmentHandler, getHandler, registerHandler

if TYPE_CHECKING:
    from email.message import Message
    from typing import Any

__all__ = [
    "Attachment", "AttachmentBase", "BrokenAttachment", "CustomAttachment",
    "CustomAttachmentHandler", "EmbeddedMsgAttachment", "SignedAttachment",
    "UnsupportedAttachment", "WebAttachment", "registerHandler",
]  # fmt: skip

_log = logging.getLogger(__name__)
_NO_DATA = {
    0: "extract-msg does not support attachments of type afNone.",
    2: "extract-msg does not support attachments of type afByReference. "
    "Contact the developer for support.",
}


class _Named(AttachmentBase):
    """A file, which gets a name if the sender gave it none."""

    @cached_property
    def randomFilename(self) -> str:
        import random
        import string

        letters = random.choices(string.ascii_uppercase + string.digits, k=5)
        return f"UnknownFilename {''.join(letters)}.bin"

    def regenerateRandomName(self) -> str:
        self.__dict__.pop("randomFilename", None)
        return self.randomFilename

    def getFilename(self, **kwargs) -> str | None:
        return self._asked_name(kwargs) or self.randomFilename

    def _save_to(self, target, options):
        return _save.save_file(target, self, self.data, options)


class Attachment(_Named):
    """A file."""

    type = AttachmentType.DATA
    _is_file = True

    @cached_property
    def data(self) -> Any:
        return self._stream(0x3701, 0x0102)


class CustomAttachment(_Named):
    """An object of another program. ``customHandler`` knows what is in it."""

    type = AttachmentType.CUSTOM

    def __init__(self, msg, number, path) -> None:
        super().__init__(msg, number, path)
        self.customHandler: CustomAttachmentHandler = getHandler(self)

    @property
    def data(self) -> Any:
        return self.customHandler.data

    @property
    def _is_file(self) -> bool:  # type: ignore[override]
        return isinstance(self.data, bytes)

    def _asked_name(self, kwargs):
        return kwargs.get("customFilename") or self.customHandler.name or self.name

    def _save_to(self, target, options):
        return super()._save_to(target, options) if self._is_file else (SaveType.NONE, None)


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


def _custom(msg, number, path, behavior):
    try:
        return CustomAttachment(msg, number, path)
    except FeatureNotImplemented:
        raise
    except Exception:  # Handlers may be anybody's.
        if not behavior & ErrorBehavior.ATTACH_BROKEN:
            raise
        _log.exception("Error processing attachment at %s", path[-1])
        return BrokenAttachment(msg, number, path)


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
        inner = reader.find(number, STORAGE)
        if inner is not None and reader.is_storage(inner):
            is_message = reader.find(inner, "__properties_version1.0") is not None
            if method == 5 or (method is None and is_message):
                return EmbeddedMsgAttachment(
                    msg, number, path, msg._open_inner(inner, (*path, STORAGE))
                )
            return _custom(msg, number, path, behavior)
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

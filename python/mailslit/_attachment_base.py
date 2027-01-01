"""What all kinds of attachments have in common."""

from __future__ import annotations

from functools import cached_property
from typing import TYPE_CHECKING

from ._save import SavedAttachment
from ._storage import Storage
from .enums import AttachmentType
from .structures._bytes import guid

if TYPE_CHECKING:
    import datetime
    from typing import Any


class AttachmentBase(SavedAttachment, Storage):
    """What all kinds have in common."""

    type = AttachmentType.UNKNOWN
    _NO_NAME = "Unsupported attachments cannot be saved."

    _NOT_SAVED = "Unsupported attachments cannot be saved."
    #: Whether ``data`` is the content of a file.
    _is_file = False

    def __init__(self, msg, number, path) -> None:
        super().__init__(msg._shared, number, path, msg._decode, msg._string_type)
        self.msg = msg

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.name!r}>"

    @property
    def dir(self) -> str:
        return self._path[-1]

    @property
    def clsid(self) -> str:
        """The kind of program object that is attached; zeros for a file."""
        reader = self._shared.reader
        found = reader.find(self._number, "__substg1.0_3701000D")
        return guid(bytes(16) if found is None else reader.about(found)[0])[1:-1]

    @property
    def data(self) -> Any:
        return None

    @property
    def dataType(self) -> Any:
        return None if self.data is None else type(self.data)

    @cached_property
    def longFilename(self) -> str | None:
        return self._text(0x3707)

    @cached_property
    def shortFilename(self) -> str | None:
        return self._text(0x3704)

    @cached_property
    def displayName(self) -> str | None:
        return self._text(0x3001)

    @property
    def name(self) -> str | None:
        return self.longFilename or self.shortFilename

    @cached_property
    def extension(self) -> str | None:
        return self._text(0x3703)

    @cached_property
    def cid(self) -> str | None:
        return self._text(0x3712)

    @property
    def contentId(self) -> str | None:
        return self.cid

    @cached_property
    def mimetype(self) -> str | None:
        return self._text(0x370E)

    def getMimetype(self) -> str | None:
        return self.mimetype

    @cached_property
    def longPathname(self) -> str | None:
        return self._text(0x370D)

    @cached_property
    def payloadClass(self) -> str | None:
        return self._text(0x371A)

    @cached_property
    def additionalInformation(self) -> str | None:
        return self._text(0x370F)

    @cached_property
    def attachmentEncoding(self) -> bytes | None:
        return self._stream(0x3702, 0x0102)

    @property
    def hidden(self) -> bool:
        return self._fixed(0x7FFE, 0x000B, False)

    @property
    def isAttachmentContactPhoto(self) -> bool:
        return self._fixed(0x7FFF, 0x000B, False)

    @property
    def renderingPosition(self) -> int | None:
        return self._fixed(0x370B)

    @cached_property
    def createdAt(self) -> datetime.datetime | None:
        return self._fixed(0x3007, 0x0040)

    @property
    def creationTime(self) -> datetime.datetime | None:
        return self.createdAt

    @cached_property
    def modifiedAt(self) -> datetime.datetime | None:
        return self._fixed(0x3008, 0x0040)

    @property
    def lastModificationTime(self) -> datetime.datetime | None:
        return self.modifiedAt

    @cached_property
    def exceptionReplaceTime(self) -> datetime.datetime | None:
        return self._fixed(0x7FF9, 0x0040)

    def getFilename(self, **kwargs) -> str | None:
        raise NotImplementedError(self._NO_NAME)

    def _asked_name(self, kwargs):
        return kwargs.get("customFilename") or (kwargs.get("contentId") and self.cid) or self.name

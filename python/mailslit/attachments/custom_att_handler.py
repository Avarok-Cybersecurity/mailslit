"""Objects that other programs put into a mail, such as a picture that was pasted into the text."""

from __future__ import annotations

import abc
import importlib
import io
import struct
from functools import cached_property
from typing import TYPE_CHECKING

from ..enums import DVAspect, InsecureFeatures
from ..exceptions import DependencyError, FeatureNotImplemented, SecurityError
from ..structures.entry_id import EntryID
from ..structures.ole import ODTStruct, OleStreamStruct

if TYPE_CHECKING:
    from typing import Any

    from . import CustomAttachment

STORAGE = "__substg1.0_3701000D"
_HUNDREDTHS_IN_TWIP = 1.7639


class CustomAttachmentHandler(abc.ABC):
    """Knows the objects of one program. ``registerHandler`` adds own ones."""

    def __init__(self, attachment: CustomAttachment) -> None:
        self.attachment = attachment

    def getStream(self, filename: str | list[str] | tuple[str, ...]) -> bytes | None:
        """A stream of the object by its name."""
        parts = filename.split("/") if isinstance(filename, str) else filename
        return self.attachment.getStream("/".join((STORAGE, *parts)))

    def getStreamAs(self, streamID: Any, overrideClass: Any) -> Any:
        stream = self.getStream(streamID)
        return None if stream is None else overrideClass(stream)

    @cached_property
    def ole(self) -> OleStreamStruct | None:
        stream = self.getStream("\x01Ole")
        return OleStreamStruct(stream) if stream else None

    @cached_property
    def objInfo(self) -> ODTStruct | None:
        return self.getStreamAs("\x03ObjInfo", ODTStruct)

    @cached_property
    def presentationObjs(self) -> dict[str, bytes]:
        """The streams that show the object to programs that do not know it."""
        found = {}
        for name in (f"\x02OlePres{number:03}" for number in range(1000)):
            stream = self.getStream(name)
            if stream is None:
                break
            found[name] = stream
        return found

    @classmethod
    @abc.abstractmethod
    def isCorrectHandler(cls, attachment: CustomAttachment) -> bool:
        """Whether this class knows the object."""

    @abc.abstractmethod
    def generateRtf(self) -> bytes | None:
        """The object as RTF, or None."""

    @property
    @abc.abstractmethod
    def data(self) -> Any:
        """What is saved: bytes, or None for nothing."""

    @property
    @abc.abstractmethod
    def name(self) -> str | None:
        """The name for the file, or None."""

    @property
    @abc.abstractmethod
    def obj(self) -> Any:
        """The object in a form for programs."""


def _places(stream: bytes) -> tuple[int, int, int]:
    """How an object is shown, its width and its height in hundredths of a millimetre."""
    if len(stream) != 12:
        raise ValueError("MailStream is the wrong length.")
    aspect, width, height = struct.unpack("<3I", stream)
    return aspect, width, height


class _OutlookImage(CustomAttachmentHandler):
    """A picture in the text. Its bytes are given as they are in the mail."""

    _CLSID = _ENDING = ""

    def __init__(self, attachment: CustomAttachment) -> None:
        super().__init__(attachment)
        if not self.data:
            raise ValueError("Bitmap data could not be read for Outlook signature.")
        self._size = (0, 0)
        stream = self.getStream("\x03MailStream")
        if stream:
            aspect, *size = _places(stream)
            DVAspect(aspect)
            self._size = (size[0], size[1])
        _ = self.ole  # Is checked.

    @classmethod
    def isCorrectHandler(cls, attachment: CustomAttachment) -> bool:
        return attachment.clsid == cls._CLSID and attachment.exists(f"{STORAGE}/CONTENTS")

    @cached_property
    def data(self) -> bytes | None:
        return self.getStream("CONTENTS")

    @property
    def obj(self) -> bytes | None:
        return self.data

    @property
    def name(self) -> str:
        name = self.attachment.name
        return (name or self.attachment.randomFilename.removesuffix(".bin")) + self._ENDING

    def generateRtf(self) -> bytes:
        """A group with the picture as PNG. Needs Pillow, which this package does not install."""
        if not self.attachment.msg.insecureFeatures & InsecureFeatures.PIL_IMAGE_PARSING:
            raise SecurityError(
                "Generating the RTF for a custom attachment requires the insecure feature "
                "PIL_IMAGE_PARSING."
            )
        try:
            pillow = importlib.import_module("PIL.Image")
        except ImportError:
            raise DependencyError(
                "PIL or Pillow is required for inserting an Outlook Image into the body."
            ) from None
        out = io.BytesIO()
        with pillow.open(io.BytesIO(self.data or b"")) as picture:
            width, height = picture.size
            picture.save(out, "PNG")
        wide, high = (round(side / _HUNDREDTHS_IN_TWIP) for side in self._size)
        return (
            "{\\*\\shppict\n"
            f"{{\\pict\\picscalex100\\picscaley100\\picw{width}\\pich{height}"
            f"\\picwgoal{wide}\\pichgoal{high}\n\\pngblip {out.getvalue().hex()}}}}}"
        ).encode("ascii")


class OutlookImageDIB(_OutlookImage):
    """A picture of pixels."""

    _CLSID, _ENDING = "00000316-0000-0000-C000-000000000046", ".bmp"


class OutlookImageMetafile(_OutlookImage):
    """A drawing."""

    _CLSID, _ENDING = "00000315-0000-0000-C000-000000000046", ".wmf"


class LinkedObjectAttachment(CustomAttachmentHandler):
    """A link to another item in the mailbox ([MS-OXOJRNL] 2.2.2). It holds no file."""

    data = obj = name = None

    def __init__(self, attachment: CustomAttachment) -> None:
        super().__init__(attachment)
        stream = self.getStream("\x03MailStream")
        if not stream:
            raise ValueError("MailStream could not be found.")
        _places(stream)

    @classmethod
    def isCorrectHandler(cls, attachment: CustomAttachment) -> bool:
        return attachment.clsid == "00020D09-0000-0000-C000-000000000046"

    def generateRtf(self) -> None:
        return None

    @cached_property
    def mailMsgAttFld(self) -> EntryID | None:
        """The folder of the item."""
        return EntryID.autoCreate(self.getStream("MailMsgAttFld"))

    @cached_property
    def mailMsgAttMdb(self) -> EntryID | None:
        """The store of the item."""
        return EntryID.autoCreate(self.getStream("MailMsgAttMdb"))

    @cached_property
    def mailMsgAttMsg(self) -> EntryID | None:
        """The item."""
        return EntryID.autoCreate(self.getStream("MailMsgAttMsg"))

    @cached_property
    def mailMsgAttSrchFld(self) -> EntryID | None:
        """A folder in which the item can be searched for."""
        return EntryID.autoCreate(self.getStream("MailMsgAttSrchFld"))

    @cached_property
    def mailMsgAttSrchKey(self) -> bytes | None:
        """A key by which the item can be searched for."""
        return self.getStream("MailMsgAttSrchKey")


_handlers: list[type[CustomAttachmentHandler]] = [
    OutlookImageDIB, OutlookImageMetafile, LinkedObjectAttachment,
]  # fmt: skip


def registerHandler(handler: type[CustomAttachmentHandler]) -> None:
    """Adds a class that is asked when none before it knows an object."""
    if not isinstance(handler, type):
        raise ValueError(":param handler: must be a class, not an instance of a class.")
    if not issubclass(handler, CustomAttachmentHandler):
        raise ValueError(":param handler: must be a subclass of CustomAttachmentHandler.")
    _handlers.append(handler)


def getHandler(attachment: CustomAttachment) -> CustomAttachmentHandler:
    """The first handler that knows the object."""
    for handler in _handlers:
        if handler.isCorrectHandler(attachment):
            return handler(attachment)
    raise FeatureNotImplemented(
        "No valid handler could be found for the attachment. Contact the developers for help. If "
        "the CLSID is not all zeros, include it in the title or message. "
        f"(CLSID: {attachment.clsid})"
    )

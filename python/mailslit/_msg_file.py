"""An Outlook item of any kind."""

from __future__ import annotations

from functools import cached_property
from typing import TYPE_CHECKING

from . import _codecs, _values, attachments
from ._storage import Storage
from ._targets import Target
from .enums import ErrorBehavior, Importance, InsecureFeatures, Priority, Sensitivity
from .exceptions import LimitExceededError, StandardViolationError
from .msg_path import MSGPath
from .ole_writer import exported, put

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Any

    from typing_extensions import Self

    from .attachments import AttachmentBase, SignedAttachment
    from .enums import SaveType
    from .properties import Named

#: Messages inside messages.
MAX_DEPTH = 64


class MSGFile(Storage):
    """What every item has: properties, and attachments."""

    def __init__(self, path, **kwargs) -> None:
        from ._open import open_file, source_of

        self._set_up(open_file(path), 0, (), kwargs, source_of(path), 0)
        self._start()

    @classmethod
    def _inside(cls, *place):
        """An item at a place of a file that is already open."""
        item = cls.__new__(cls)
        item._set_up(*place)
        return item

    @property
    def deencapsulationFunc(self) -> Callable[..., Any] | None:
        """The caller's own function for HTML out of RTF, if one was given."""
        return self.kwargs.get("deencapsulationFunc")

    def _set_up(self, shared, number, path, kwargs, source, depth) -> None:
        self._owner = 1 if depth else 0
        self._depth = depth
        self.kwargs = kwargs
        self.path = source
        self.overrideEncoding = kwargs.get("overrideEncoding")
        Storage.__init__(self, shared, number, path, None, None)
        props = self._properties
        unicode = shared.reader.find(number, "__substg1.0_001A001F") is not None
        page = (None if unicode else 28605) if props is None else props.code_page
        self._page = page
        if not depth:
            shared.filename = self.filename
        self._string_type = _values.UNICODE if page is None else _values.ANSI
        self._decode = _codecs.decoder(page, self.overrideEncoding)
        self.errorBehavior = ErrorBehavior(kwargs.get("errorBehavior", ErrorBehavior.THROW))
        self.insecureFeatures = kwargs.get("insecureFeatures", InsecureFeatures.NONE)

    def _start(self) -> None:
        """What is read right away, so that a damaged file fails where it is opened."""
        if self._properties is None and not self.errorBehavior & ErrorBehavior.STANDARDS_VIOLATION:
            raise StandardViolationError("File does not contain a property stream.")
        if not self.attachmentsDelayed:
            self.attachments  # noqa: B018

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_) -> None:
        self.close()

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.classType}>"

    def exportBytes(self, allowBadEmbed: bool = False) -> bytes:
        """This item as a file of its own, as it was read."""
        return exported(self, allowBadEmbed)

    def export(self, path: Any, allowBadEmbed: bool = False) -> None:
        """Writes it to a path, or to an object with ``write()``."""
        put(self.exportBytes(allowBadEmbed), path)

    def close(self) -> None:
        """Lets go of the file. What was read stays."""
        self._shared.close()

    def _children(self, name):
        """Storages with a number behind their name, up to the first number that is missing."""
        number = 0
        while True:
            child = f"{name}{number:08X}"
            found = self._shared.reader.find(self._number, child)
            if found is None:
                return
            yield found, child
            number += 1

    def _open_inner(self, number, path):
        from ._open import open_item

        if self._depth >= MAX_DEPTH:
            raise LimitExceededError("too much for this reader: messages inside messages")
        kwargs = {k: v for k, v in self.kwargs.items() if k != "filename"}
        return open_item(self._shared, number, path, kwargs, self.path, self._depth + 1)

    @cached_property
    def _raw_attachments(self) -> tuple[AttachmentBase, ...]:
        found = self._children("__attach_version1.0_#")
        return tuple(attachments.read(self, n, name, self.errorBehavior) for n, name in found)

    @property
    def attachments(self) -> tuple[AttachmentBase | SignedAttachment, ...]:
        return self._raw_attachments

    @property
    def attachmentsDelayed(self) -> bool:
        return bool(self.kwargs.get("delayAttachments", False))

    @property
    def attachmentsReady(self) -> bool:
        return "_raw_attachments" in self.__dict__

    @property
    def filename(self) -> str | None:
        if self.kwargs.get("filename") is not None:
            return self.kwargs["filename"]
        return None if self._depth or not isinstance(self.path, str) else self.path

    @property
    def areStringsUnicode(self) -> bool:
        return self._page is None

    @property
    def stringEncoding(self) -> str:
        if self.overrideEncoding is not None:
            return self.overrideEncoding
        return "utf-16-le" if self._page is None else _codecs.page_name(self._page)

    @property
    def prefix(self) -> MSGPath:
        return MSGPath(self._path)

    @property
    def prefixLen(self) -> int:
        return len(self._path)

    @property
    def named(self) -> Named:
        return self._shared.names

    @cached_property
    def classType(self) -> str | None:
        return self._text(0x001A)

    @property
    def importance(self) -> Importance | None:
        return self._as(0x0017, 0x0003, Importance)

    @property
    def importanceString(self) -> str | None:
        names: dict[Importance | None, str] = {Importance.HIGH: "High", Importance.LOW: "Low"}
        return names.get(self.importance)

    @property
    def sensitivity(self) -> Sensitivity | None:
        return self._as(0x0036, 0x0003, Sensitivity)

    @property
    def priority(self) -> Priority | None:
        return self._as(0x0026, 0x0003, Priority)

    @property
    def classified(self) -> bool:
        return bool(
            self.getNamedProp("85B5", "{00062008-0000-0000-C000-000000000046}", default=False)
        )

    def _find(self, filename, prefix=True):
        if prefix:
            return super()._find(filename)
        number = 0
        for part in MSGPath(filename):
            number = self._shared.reader.find(number, part)
            if number is None:
                return None
        return number

    def listDir(self, streams=True, storages=False, includePrefix=True) -> tuple[MSGPath, ...]:
        return self._walk(streams, storages, self._path if includePrefix else ())

    def slistDir(self, streams=True, storages=False, includePrefix=True) -> tuple[str, ...]:
        return tuple(sorted(map(str, self.listDir(streams, storages, includePrefix))))

    def saveAttachments(self, skipHidden: bool = False, **options: Any) -> None:
        """Writes the attachments that are not hidden, without a folder of their own."""
        with Target(options) as target:
            for attachment in self.attachments:
                if not attachment.hidden:
                    attachment._save_to(target, options)

    def save(self, **_: Any) -> tuple[SaveType, str | None]:
        raise NotImplementedError(
            f"Saving is not yet supported for the {type(self).__name__} class."
        )

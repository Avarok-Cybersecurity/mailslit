"""Links between contacts, and business cards ([MS-OXOCNTC] 2.2.1)."""

from __future__ import annotations

import struct

from ..enums import (
    BCImageAlignment,
    BCImageSource,
    BCLabelFormat,
    BCTemplateID,
    BCTextFormat,
)
from ._bytes import Ranged, Reader, Structure
from .entry_id import EntryID

_NO_LABEL = 0xFFFE


class ContactLinkEntry(Structure):
    """The contacts that an item is linked to."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        count, _ = reader.unpack("II")
        self.entries = []
        for _ in range(count):
            entry = reader.sized()
            self.entries.append(EntryID.autoCreate(entry))
            left = len(data) - reader.position
            reader.take(min(-len(entry) % 4, left))
        self._raw = data


class FieldInfo(Structure):
    """One line of a business card."""

    _LAYOUT = "<HBBBxH4s4s"
    _SIZE = struct.calcsize(_LAYOUT)
    textPropertyID, fontSize = Ranged(16), Ranged(8)

    def __init__(self, data: bytes | None = None, labels: bytes = b"") -> None:
        parts = struct.unpack(self._LAYOUT, data or bytes(6) + b"\xfe\xff".ljust(10, b"\0"))
        self.textPropertyID = parts[0]
        self.textFormat, self.labelFormat = BCTextFormat(parts[1]), BCLabelFormat(parts[2])
        self.fontSize, offset = parts[3:5]
        self.valueFontColor, self.labelFontColor = tuple(parts[5][:3]), tuple(parts[6][:3])
        self.labelText: str | None = None
        if offset != _NO_LABEL:
            self.labelText = Reader(labels, offset).until_zero(wide=True).decode("utf-16-le")

    def toBytes(self, offset: int = _NO_LABEL) -> bytes:
        return struct.pack(
            self._LAYOUT,
            *(self.textPropertyID, self.textFormat, self.labelFormat, self.fontSize, offset),
            *(bytes(self.valueFontColor), bytes(self.labelFontColor)),
        )


class BusinessCardDisplayDefinition(Structure):
    """How the card of a contact looks."""

    _LAYOUT = "<BBBBBBBB4sB4x"
    majorVersion, minorVersion, imageArea = Ranged(8), Ranged(8), Ranged(8)

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        parts = struct.unpack(self._LAYOUT, reader.take(struct.calcsize(self._LAYOUT)))
        self.majorVersion, self.minorVersion, template, count = parts[:4]
        if self.majorVersion < 3:
            raise ValueError("Major version was less than 3.")
        self.templateID = BCTemplateID(template)
        self.imageAlignment, self.imageSource = BCImageAlignment(parts[6]), BCImageSource(parts[7])
        self.backgroundColor = tuple(parts[8][:3])
        self.imageArea = parts[9]
        rows = [reader.take(FieldInfo._SIZE) for _ in range(count)]
        labels = reader.rest()
        self.fields = [FieldInfo(row, labels) for row in rows]

    def toBytes(self) -> bytes:
        rows, labels = [], b""
        for field in self.fields:
            rows.append(field.toBytes(_NO_LABEL if field.labelText is None else len(labels)))
            if field.labelText is not None:
                labels += f"{field.labelText}\0".encode("utf-16-le")
        header = struct.pack(
            self._LAYOUT,
            *(self.majorVersion, self.minorVersion, self.templateID, len(rows)),
            *(FieldInfo._SIZE, len(labels), self.imageAlignment, self.imageSource),
            *(bytes(self.backgroundColor), self.imageArea),
        )
        return header + b"".join(rows) + labels

"""What programs write beside an object in a mail ([MS-OLEDS] 2.3, [MS-DOC] 2.9.165)."""

from __future__ import annotations

from ..enums import ODTCf, ODTPersist1, ODTPersist2
from ._bytes import Reader, Structure


class MonikerStream(Structure):
    """The place of an object: the class that finds it, and that class's own data."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.clsid = reader.take(16)
        self.streamData = reader.rest()
        self._raw = data


def _moniker(reader: Reader) -> MonikerStream | None:
    """One behind its length, which counts itself; None for none."""
    length = reader.number()
    return MonikerStream(reader.take(length - 4)) if length > 4 else None


class OleStreamStruct(Structure):
    """The stream ``\\x01Ole``: whether the object is here or a link to it (bit 0 of the flags).

    Behind this, a link has the places of its source. They are in ``toBytes()``.
    """

    def __init__(self, data: bytes) -> None:
        if len(data) < 20:
            raise ValueError("OLE stream is too short.")
        reader = Reader(data)
        version, self.flags, self.linkUpdateOption, reserved = reader.unpack("4I")
        if version != 0x02000001:
            raise ValueError("OLE stream has wrong version magic.")
        if reserved:
            raise ValueError("OLE stream has non-zero reserved int.")
        self.reservedMonikerStream = _moniker(reader)
        self._raw = data


class ODTStruct(Structure):
    """The stream ``\\x03ObjInfo``: the format of an object, and how it is shown."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data.ljust(6, b"\0"))
        first, form, second = reader.unpack("3H")
        self.odtPersist1 = ODTPersist1(first)
        self.cf = ODTCf(form)
        self.odtPersist2 = ODTPersist2(second)
        self._raw = reader.data[:6]

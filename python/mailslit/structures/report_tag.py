"""What ties a report to the mail it is about ([MS-OXOMSG] 2.2.2.22)."""

from __future__ import annotations

from ._bytes import Reader, Structure
from .entry_id import EntryID

_COOKIE = b"PCDFEB09\0"


class ReportTag(Structure):
    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.cookie = reader.take(9)
        if self.cookie != _COOKIE:
            raise ValueError(f"Value did not match (expected {_COOKIE!r}, got {self.cookie!r}).")
        self.version = reader.number()
        self.storeEntryID = EntryID.autoCreate(reader.sized())
        self.folderEntryID = EntryID.autoCreate(reader.sized())
        self.messageEntryID = EntryID.autoCreate(reader.sized())
        self.searchFolderEntryID = EntryID.autoCreate(reader.sized())
        self.messageSearchKey = reader.sized() or None
        self.ansiText = reader.sized() or None
        self._raw = data[: reader.position]

"""Identifiers within one mailbox ([MS-OXCDATA] 2.2.1)."""

from __future__ import annotations

from ._bytes import Reader, Structure


class FolderID(Structure):
    """A folder."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.replicaID = reader.number("H")
        self.globalCounter = int.from_bytes(reader.take(6), "little")
        self._raw = data[:8]


class MessageID(FolderID):
    """A message."""

    @property
    def isFolder(self) -> bool:
        return self._raw == bytes(8)


class ServerID(Structure):
    """A folder or a message, as one server names it."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        if reader.number("B") != 1:
            raise TypeError("Not a standard ServerID.")
        self.folderID = FolderID(reader.take(8))
        self.messageID = MessageID(reader.take(8))
        self.instance = reader.number()
        self._raw = data[:21]

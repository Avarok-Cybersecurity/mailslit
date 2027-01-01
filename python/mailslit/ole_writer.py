"""Writes ``.msg`` files, and other compound files."""

from __future__ import annotations

import copy
import os
from typing import TYPE_CHECKING, Any

from ._mailslit import write_compound
from ._ole_entries import DirectoryEntry, Node, bytes_of, check_name, edit, parts_of
from .enums import DirectoryEntryType

if TYPE_CHECKING:
    from collections.abc import Iterator

    from .msg_classes import MSGFile

_MESSAGE = bytes.fromhex("0b0d020000000000c000000000000046")
#: Behind the header of an embedded message, which is so much shorter than that of a file.
_SHORT_HEADER, _MISSING = 24, bytes(8)
_UNICODE = bytes.fromhex("03000d34020000000000040000000000")
_NAMES = "__nameid_version1.0"
_PROPERTIES = "__properties_version1.0"


class OleWriter:
    """Storages and streams in memory, which are written as a compound file."""

    def __init__(self, rootClsid: bytes = _MESSAGE) -> None:
        root = DirectoryEntry("Root Entry", DirectoryEntryType.ROOT_STORAGE)
        root.clsid = rootClsid
        self._root = Node(root)

    def _find(self, parts):
        node = self._root
        for part in parts:
            if not node.is_storage:
                raise OSError("Attempted to access children of a stream.")
            node = node.children.get(part.upper())
            if node is None:
                raise OSError(f"Entry not found: {'/'.join(parts)}")
        return node

    def _add(self, parts, data, storage):
        *parents, name = parts
        node = self._root
        for part in parents:
            if not node.is_storage:
                raise OSError("Attempted to access children of a stream.")
            node = node.children.setdefault(
                part.upper(), Node(DirectoryEntry(part, DirectoryEntryType.STORAGE))
            )
        if not node.is_storage:
            raise OSError("Attempted to access children of a stream.")
        if name.upper() in node.children:
            raise OSError("Cannot add an entry that already exists.")
        if storage and data is not None:
            raise TypeError("Cannot set the data of a storage object.")
        kind = DirectoryEntryType.STORAGE if storage else DirectoryEntryType.STREAM
        added = Node(DirectoryEntry(name, kind))
        if data is not None:
            added.entry.data = bytes_of(data)
        node.children[name.upper()] = added
        return added

    def addEntry(self, path: Any, data: Any = None, storage: bool = False, **kwargs: Any) -> None:
        added = self._add(parts_of(path), data, storage)
        edit(added.entry, kwargs)

    def editEntry(self, path: Any, **kwargs: Any) -> None:
        edit(self._find(parts_of(path)).entry, kwargs)

    def deleteEntry(self, path: Any) -> None:
        parts = parts_of(path)
        self._find(parts)
        del self._find(parts[:-1]).children[parts[-1].upper()]

    def renameEntry(self, path: Any, newName: str) -> None:
        parts = parts_of(path)
        node = self._find(parts)
        check_name(newName)
        siblings = self._find(parts[:-1]).children
        if newName.upper() in siblings:
            raise OSError("An entry with the new name already exists.")
        siblings[newName.upper()] = siblings.pop(parts[-1].upper())
        node.entry.name = newName

    def getEntry(self, path: Any) -> DirectoryEntry:
        """A copy; changes to it do not reach the file."""
        return copy.copy(self._find(parts_of(path)).entry)

    def walk(self) -> Iterator[tuple[list[str], list[str], list[str]]]:
        """Path, storages and streams of every storage, the root first."""
        todo: list[tuple[list[str], Node]] = [([], self._root)]
        while todo:
            path, node = todo.pop()
            inner = [child for _, child in sorted(node.children.items())]
            storages = [child for child in inner if child.is_storage]
            streams = [child.entry.name for child in inner if not child.is_storage]
            yield path, [child.entry.name for child in storages], streams
            todo += [([*path, child.entry.name], child) for child in storages]

    def listItems(self, streams: bool = True, storages: bool = False) -> list[list[str]]:
        found = []
        for path, inner_storages, inner_streams in self.walk():
            if storages:
                found += [[*path, name] for name in inner_storages]
            if streams:
                found += [[*path, name] for name in inner_streams]
        return sorted(found)

    def fromMsg(self, msg: MSGFile, allowBadEmbed: bool = False) -> None:
        """Takes over everything that belongs to a message."""
        reader, start = msg._shared.reader, msg._number
        self._root.entry.clsid = reader.about(start)[0]
        self._copy(reader, start, [])
        if not start:
            return
        names = reader.find(0, _NAMES)
        if names is not None:
            self._copy(reader, names, [_NAMES])
        properties = self._root.children.get(_PROPERTIES.upper())
        if properties is not None:
            old = properties.entry.data
            new = old[:_SHORT_HEADER] + _MISSING + old[_SHORT_HEADER:]
            if allowBadEmbed and msg._fixed(0x340D) is None:
                new += _UNICODE
            properties.entry.data = new

    def _copy(self, reader, start, path):
        todo = [(start, path)]
        while todo:
            storage, parents = todo.pop()
            for name, number in reader.children(storage):
                inner = [*parents, name]
                if not reader.is_storage(number):
                    self._add(inner, reader.read(number), False)
                    continue
                entry = self._add(inner, None, True).entry
                entry.clsid, entry.stateBits, entry.creationTime, entry.modifiedTime = reader.about(
                    number
                )
                todo.append((number, inner))

    def toBytes(self) -> bytes:
        """The file."""
        rows: list[Any] = []
        todo = [(self._root, 0)]
        for node, parent in todo:
            entry, number = node.entry, len(rows)
            data = None if node.is_storage else entry.data
            times = entry.creationTime, entry.modifiedTime
            rows.append((entry.name, parent, data, entry.clsid, entry.stateBits, *times))
            todo += [(child, number) for child in node.children.values()]
        return write_compound(rows)

    def write(self, path: Any) -> None:
        """Writes to a path, or to an object with ``write()``."""
        put(self.toBytes(), path)


def put(data: bytes, path: Any) -> None:
    """Writes to a path, or to an object with ``write()``."""
    if hasattr(path, "write"):
        path.write(data)
        return
    with open(os.fspath(path), "wb") as file:
        file.write(data)


def exported(msg: MSGFile, allowBadEmbed: bool) -> bytes:
    """The file that holds only this message."""
    writer = OleWriter()
    writer.fromMsg(msg, allowBadEmbed)
    return writer.toBytes()


__all__ = ["DirectoryEntry", "OleWriter"]

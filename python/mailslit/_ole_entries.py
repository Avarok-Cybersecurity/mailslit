"""The entries of a compound file to be written, and what is allowed for them."""

from __future__ import annotations

from .enums import Color, DirectoryEntryType

NO_CLASS = bytes(16)
_NO_ENTRY = 0xFFFFFFFF
_MOST_UNITS = 31


class DirectoryEntry:
    """A storage or a stream of the file to be written."""

    def __init__(self, name: str, type: DirectoryEntryType) -> None:
        self.name = name
        self.type = type
        self.data = b""
        self.clsid = NO_CLASS
        self.creationTime = self.modifiedTime = self.stateBits = 0
        self.color = Color.BLACK
        self.id = -1
        self.leftSiblingID = self.rightSiblingID = self.childID = _NO_ENTRY
        self.startingSectorLocation = 0
        self.leftChild = self.rightChild = self.childTreeRoot = None

    def toBytes(self) -> bytes:
        """The data of a stream."""
        return self.data


class Node:
    """An entry and what lies in it, by its name in capital letters."""

    def __init__(self, entry):
        self.entry = entry
        self.children = {}

    @property
    def is_storage(self):
        return self.entry.type != DirectoryEntryType.STREAM


def _units(text):
    return len(text.encode("utf-16-le", "surrogatepass")) // 2


def parts_of(path):
    """The parts of a path that can be written."""
    if not isinstance(path, str):
        len(path)
        path = "/".join(path)
    parts = [part for part in path.replace("\\", "/").split("/") if part]
    if not parts:
        raise OSError("Path cannot be empty.")
    for part in parts:
        if "!" in part or ":" in part:
            raise ValueError('Illegal character ("!" or ":") found in MSG path.')
        if _units(part) > _MOST_UNITS:
            raise ValueError(
                f"MSG path components cannot excede 31 characters in lengths (got {_units(part)})."
            )
    return parts


def bytes_of(data):
    if isinstance(data, bytes):
        return data
    try:
        return bytes(data)
    except Exception as error:
        raise ValueError("Data must be a bytes instance or convertable to bytes if set.") from error


def _check_time(entry, value, word):
    if entry.type == DirectoryEntryType.STREAM:
        raise ValueError(f"Modification of {word.lower()} cannot be done on a stream.")
    if not isinstance(value, int) or not 0 <= value < 1 << 64:
        raise ValueError(f"{word} must be a positive 8 byte int.")


def edit(entry, changes):
    """Checks every change before the first of them is made."""
    known = ("data", "clsid", "creationTime", "modifiedTime", "stateBits")
    changes = {name: changes[name] for name in known if changes.get(name) is not None}
    if "data" in changes:
        if entry.type != DirectoryEntryType.STREAM:
            raise TypeError("Cannot set the data of a storage object.")
        changes["data"] = bytes_of(changes["data"])
    if "clsid" in changes:
        if not isinstance(changes["clsid"], bytes):
            raise ValueError("CLSID must be bytes.")
        if len(changes["clsid"]) != len(NO_CLASS):
            raise ValueError("CLSID must be 16 bytes.")
    if "creationTime" in changes:
        _check_time(entry, changes["creationTime"], "Creation time")
    if "modifiedTime" in changes:
        _check_time(entry, changes["modifiedTime"], "Modified time")
    bits = changes.get("stateBits", 0)
    if not isinstance(bits, int) or not 0 <= bits < 1 << 32:
        raise ValueError("State bits must be a positive 4 byte int.")
    for name, value in changes.items():
        setattr(entry, name, value)


def check_name(newName):
    """Refuses a name that an entry cannot get."""
    if not isinstance(newName, str):
        raise ValueError("New name must be a string.")
    if not newName:
        raise ValueError("New name must not be empty.")
    if _units(newName) > _MOST_UNITS:
        raise ValueError("New name must be less than 32 characters.")
    if any(character in newName for character in "/\\!:"):
        raise ValueError(
            "Invalid character(s) in new name. Must not contain the following characters: \\//!:"
        )

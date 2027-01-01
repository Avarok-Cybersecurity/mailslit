"""What messages, attachments and recipients have in common: a storage with properties."""

from __future__ import annotations

from functools import cached_property
from typing import TYPE_CHECKING

from . import _values
from .exceptions import InvalidPropertyIdError
from .msg_path import MSGPath
from .properties import NamedProperties, PropertiesStore

if TYPE_CHECKING:
    from typing import Any

_STREAM = "__substg1.0_"


class Shared:
    """An open file, shared by everything that was read from it."""

    def __init__(self, reader) -> None:
        self._reader = reader
        #: The name of the file, as far as it is known.
        self.filename: str | None = None

    @property
    def reader(self):
        if self._reader is None:
            raise OSError("Attempting to open a stream from a closed OLE File")
        return self._reader

    def close(self) -> None:
        self._reader = None

    @cached_property
    def names(self):
        from .properties import Named

        return Named(self.reader)


def split_id(name):
    """Number and type (or None) from '6101', '61010003', 0x6101 or 0x61010003."""
    if isinstance(name, str) and len(name) in (4, 8):
        try:
            number = int(name, 16)
        except ValueError:
            number = -1
        if number >= 0:
            return (number, None) if len(name) == 4 else (number >> 16, number & 0xFFFF)
    elif isinstance(name, int) and 0 <= name <= 0xFFFFFFFF:
        return (name, None) if name <= 0xFFFF else (name >> 16, name & 0xFFFF)
    raise InvalidPropertyIdError(f"{name!r} is not the number of a property.")


class Storage:
    """A storage of the file. ``_owner`` tells the extension which kind it is."""

    _owner = 2

    def __init__(self, shared, number, path, decode, string_type) -> None:
        self._shared = shared
        self._number = number
        self._path = path
        self._decode = decode
        self._string_type = string_type

    @cached_property
    def _properties(self):
        return self._shared.reader.properties(self._number, self._owner)

    def _stream(self, number, kind) -> bytes | None:
        return self._shared.reader.stream(self._number, f"{_STREAM}{number:04X}{kind:04X}")

    def _text(self, number):
        raw = self._stream(number, self._string_type)
        return None if raw is None else self._decode(raw)

    def _fixed(self, number, kind=None, default=None):
        found = None if self._properties is None else self._properties.get(number, kind)
        return default if found is None else _values.fixed(*found)

    def _value(self, number):
        """The value of a property of any type, by what its row says."""
        found = self._properties and self._properties.value(self._shared.reader, number)
        if found is None:
            return None
        kind, value = found
        if isinstance(value, list):
            return [_values.fixed(kind & 0xFFF, item) for item in value]
        return _values.fixed(kind, value)

    def _as(self, number, kind, convert):
        value = self._fixed(number, kind)
        return None if value is None else convert(value)

    @cached_property
    def props(self) -> PropertiesStore:
        """Every property, by its number and type in hexadecimal digits."""
        return PropertiesStore(self._properties, self._owner)

    @cached_property
    def namedProperties(self) -> NamedProperties:
        return NamedProperties(self._shared.names, self)

    def getNamedProp(self, propertyName, guid, default=None) -> Any:
        return self.namedProperties.get((propertyName, guid), default)

    def getNamedAs(self, propertyName, guid, overrideClass) -> Any:
        value = self.getNamedProp(propertyName, guid)
        return None if value is None else overrideClass(value)

    def getPropertyVal(self, name, default=None) -> Any:
        number, kind = split_id(name)
        return self._fixed(number, kind, default)

    def getPropertyAs(self, propertyName, overrideClass) -> Any:
        number, kind = split_id(propertyName)
        return self._as(number, kind, overrideClass)

    def _find(self, filename, prefix=True):
        number = self._number
        for part in MSGPath(filename):
            number = self._shared.reader.find(number, part)
            if number is None:
                return None
        return number

    def getStream(self, filename, prefix=True) -> bytes | None:
        number = self._find(filename, prefix)
        if number is None or self._shared.reader.is_storage(number):
            return None
        return self._shared.reader.read(number)

    def getStreamAs(self, streamID, overrideClass) -> Any:
        value = self.getStream(streamID)
        return None if value is None else overrideClass(value)

    def getStringStream(self, filename, prefix=True) -> str | None:
        raw = self.getStream(f"{MSGPath(filename)}{self._string_type:04X}", prefix)
        return None if raw is None else self._decode(raw)

    def getStringStreamAs(self, streamID, overrideClass) -> Any:
        value = self.getStringStream(streamID)
        return None if value is None else overrideClass(value)

    def _multiple(self, filename, prefix, kind, width):
        name = f"{MSGPath(filename)}{kind:04X}"
        lengths = self.getStream(name, prefix)
        if lengths is None:
            return None
        values = (self.getStream(f"{name}-{i:08X}", prefix) for i in range(len(lengths) // width))
        return [value for value in values if value is not None]

    def getMultipleString(self, filename, prefix=True) -> list[str] | None:
        values = self._multiple(filename, prefix, self._string_type | 0x1000, 4)
        # Every one of several values is stored with the zero that ends it.
        return None if values is None else [self._decode(v).removesuffix("\0") for v in values]

    def getMultipleBinary(self, filename, prefix=True) -> list[bytes] | None:
        return self._multiple(filename, prefix, _values.BINARY | 0x1000, 8)

    def getSingleOrMultipleString(self, filename, prefix=True) -> str | list[str] | None:
        value = self.getStringStream(filename, prefix)
        return self.getMultipleString(filename, prefix) if value is None else value

    def getSingleOrMultipleBinary(self, filename, prefix=True) -> bytes | list[bytes] | None:
        value = self.getStream(f"{MSGPath(filename)}{_values.BINARY:04X}", prefix)
        return self.getMultipleBinary(filename, prefix) if value is None else value

    def exists(self, filename, prefix=True) -> bool:
        return self._find(filename, prefix) is not None

    def sExists(self, filename, prefix=True) -> bool:
        """Whether there is a stream with this name, which lacks the type at its end."""
        *parents, last = MSGPath(filename)
        storage = self._find(parents, prefix)
        if storage is None:
            return False
        last = last.upper()
        names = (name.upper() for name, _ in self._shared.reader.children(storage))
        return any(name.startswith(last) for name in names)

    def existsTypedProperty(self, _id, location=None, _type=None) -> tuple[bool, int]:
        """Whether the property exists, and how many of it."""
        wanted, number = _id.upper(), int(_id, 16)
        rows = [] if self._properties is None else self._properties.entries()
        kinds = {f"{row[1]:04X}" for row in rows if row[0] == number}
        prefix = f"{_STREAM}{wanted}".upper()
        for name, _ in self._shared.reader.children(self._number):
            if name.upper().startswith(prefix) and len(name) == len(prefix) + 4:
                kinds.add(name[-4:].upper())
        found = len(kinds) if _type is None else int(str(_type).upper() in kinds)
        return bool(found), found

    def _walk(self, streams, storages, start):
        reader, todo, found = self._shared.reader, [(self._number, start)], []
        while todo:
            storage, path = todo.pop()
            for name, number in reader.children(storage):
                inner = (*path, name)
                is_storage = reader.is_storage(number)
                if is_storage:
                    todo.append((number, inner))
                if storages if is_storage else streams:
                    found.append(MSGPath(inner))
        return tuple(sorted(found))

    def listDir(self, streams=True, storages=False) -> tuple[MSGPath, ...]:
        return self._walk(streams, storages, ())

    def slistDir(self, streams=True, storages=False) -> tuple[str, ...]:
        return tuple(sorted(map(str, self.listDir(streams, storages))))

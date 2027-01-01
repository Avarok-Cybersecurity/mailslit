"""The properties of a storage, and the names of those with numbers from 0x8000 on."""

from __future__ import annotations

import struct
from functools import cached_property
from typing import TYPE_CHECKING, ClassVar

from . import _values
from .enums import NamedPropertyType, PropertyFlags
from .exceptions import StandardViolationError

if TYPE_CHECKING:
    from typing import Any


class PropBase:
    """One row of a property stream."""

    def __init__(self, row) -> None:
        self.propertyID, self.type, flags, self._value, self._raw = row
        self.name = f"{self.propertyID:04X}{self.type:04X}"
        self.flags = PropertyFlags(flags)

    def __repr__(self) -> str:
        return f"<{type(self).__name__} {self.name}>"


class FixedLengthProp(PropBase):
    """A property whose value is in the row."""

    _SIGNED: ClassVar = {2: "<h", 3: "<i", 20: "<q"}

    @cached_property
    def value(self) -> Any:
        return _values.fixed(self.type, self._value)

    @property
    def signedValue(self) -> Any:
        layout = self._SIGNED.get(self.type)
        return self.value if layout is None else struct.unpack_from(layout, self._raw)[0]


class VariableLengthProp(PropBase):
    """A property whose value is in a stream of its own."""

    @property
    def size(self) -> int:
        return struct.unpack_from("<I", self._raw)[0]

    @property
    def reservedFlags(self) -> int:
        return struct.unpack_from("<I", self._raw, 4)[0]


class PropertiesStore:
    """Every row, by number and type in eight upper-case hexadecimal digits."""

    def __init__(self, properties, owner) -> None:
        rows = [] if properties is None else properties.entries()
        self.props = {}
        for row in rows:
            prop = VariableLengthProp(row) if row[3] is None else FixedLengthProp(row)
            self.props[prop.name] = prop
        header = b"" if properties is None else properties.header
        if owner != 2 and len(header) >= 24:
            counters = struct.unpack_from("<IIII", header, 8)
        else:
            counters = (None,) * 4
        self.nextRecipientId, self.nextAttachmentId = counters[:2]
        self.recipientCount, self.attachmentCount = counters[2:]

    def __contains__(self, name) -> bool:
        return name in self.props

    def __getitem__(self, name) -> Any:
        return self.props[name]

    def __iter__(self):
        return iter(self.props)

    def __len__(self) -> int:
        return len(self.props)

    def get(self, name, default=None) -> Any:
        return self.props.get(name, default)

    def getProperties(self, name):
        """All rows with this number, whatever their type."""
        start = f"{name:04X}" if isinstance(name, int) else name.upper()
        return [prop for key, prop in self.props.items() if key.startswith(start)]

    def getValue(self, name, default=None) -> Any:
        for prop in self.getProperties(name):
            if isinstance(prop, FixedLengthProp):
                return prop.value
        return default

    def items(self):
        return self.props.items()

    def keys(self):
        return self.props.keys()

    def values(self):
        return self.props.values()


class NamedPropertyBase:
    """The name behind a number."""

    def __init__(self, number, guid, name) -> None:
        self.guid = guid
        self.identifier = (name, guid)
        self.propertyStreamID = f"{number:04X}"
        self._number = number


class NumericalNamedProperty(NamedPropertyBase):
    type = NamedPropertyType.NUMERICAL_NAMED

    @property
    def propertyID(self):
        return self.identifier[0]


class StringNamedProperty(NamedPropertyBase):
    type = NamedPropertyType.STRING_NAMED

    @property
    def name(self) -> str | None:
        return self.identifier[0]


class Named:
    """The names in a file, by ``(name, '{GUID}')``."""

    def __init__(self, reader) -> None:
        if reader.find(0, "__nameid_version1.0") is None:
            raise StandardViolationError("Guid stream missing from named properties.")
        self._names = {}
        for number, guid, name in reader.named():
            kind: type[NamedPropertyBase] = StringNamedProperty
            if isinstance(name, int):
                kind, name = NumericalNamedProperty, f"{name:04X}"
            if guid is not None:
                prop = kind(number, guid, name)
                self._names[prop.identifier] = prop
        self._folded = {(n.upper(), g): prop for (n, g), prop in self._names.items()}

    def _get(self, key):
        if not (isinstance(key, tuple) and len(key) == 2 and all(isinstance(k, str) for k in key)):
            raise TypeError("Named property key must be a tuple of two strings.")
        return self._folded.get((key[0].upper(), key[1].upper()))

    def __getitem__(self, key) -> Any:
        found = self._get(key)
        if found is None:
            raise KeyError(key)
        return found

    def __contains__(self, key) -> bool:
        return self._get(key) is not None

    def __iter__(self):
        return iter(self._names)

    def __len__(self) -> int:
        return len(self._names)

    def get(self, key, default=None) -> Any:
        found = self._get(key)
        return default if found is None else found

    def items(self):
        return self._names.items()

    def keys(self):
        return self._names.keys()

    def values(self):
        return self._names.values()


class NamedProperties:
    """The values that one storage has for the names of the file."""

    def __init__(self, named, storage) -> None:
        self._named = named
        self._storage = storage

    def __contains__(self, key) -> bool:
        return self._named._get(key) is not None

    def __getitem__(self, key) -> Any:
        return self._value(self._named[key])

    def get(self, key, default=None) -> Any:
        prop = self._named._get(key)
        return default if prop is None else self._value(prop)

    def _value(self, prop):
        storage, stream = self._storage, f"__substg1.0_{prop.propertyStreamID}"
        value = storage.getSingleOrMultipleString(stream)
        if value is None:
            value = storage.getSingleOrMultipleBinary(stream)
        if value is None:
            value = storage._value(prop._number)
            return value if value != [] else None
        return value or None

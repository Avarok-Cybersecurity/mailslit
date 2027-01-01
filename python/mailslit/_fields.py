"""Attributes that are properties of an item: each one is a line in the class of the item."""

from __future__ import annotations

from typing import TYPE_CHECKING, Generic, TypeVar, overload

if TYPE_CHECKING:
    import datetime
    from collections.abc import Callable
    from typing import Any

T = TypeVar("T")

_END = "-0000-0000-C000-000000000046}"
#: The sets of named properties ([MS-OXPROPS] 1.3.2).
APPOINTMENT, ADDRESS, COMMON = f"{{00062002{_END}", f"{{00062004{_END}", f"{{00062008{_END}"
TASK, LOG, NOTE = f"{{00062003{_END}", f"{{0006200A{_END}", f"{{0006200E{_END}"
MEETING = "{6ED8DA90-450B-101B-98DA-00AA003F1305}"
CALENDAR = "{11000E07-B51B-40D6-AF21-CAA85EDAB1D0}"
PUBLIC = "{00020329-0000-0000-C000-000000000046}"


class Field(Generic[T]):
    """Reads the property when the attribute is asked for the first time."""

    def __init__(self, read: Callable[[Any], Any], convert: Callable[[Any], T], absent: T) -> None:
        self._read = read
        self._convert = convert
        self._absent = absent

    def __set_name__(self, owner: type, name: str) -> None:
        self._name = name

    @overload
    def __get__(self, item: None, owner: type) -> Field[T]: ...
    @overload
    def __get__(self, item: object, owner: type) -> T: ...

    def __get__(self, item, owner):
        if item is None:
            return self
        found = self._read(item)
        value = self._absent if found is None else self._convert(found)
        item.__dict__[self._name] = value
        return value


def _same(value: Any) -> Any:
    return value


def _source(place, tagged):
    """How to read a property: by its number, or by its set and its name there."""
    if len(place) == 1:
        number = place[0]
        return lambda item: tagged(item, number)
    group, name = place
    key = f"{name:04X}" if isinstance(name, int) else name
    return lambda item: item.getNamedProp(key, group)


def _tagged_text(item, number):
    return item.getSingleOrMultipleString(f"__substg1.0_{number:04X}")


def _tagged_data(item, number):
    return item.getSingleOrMultipleBinary(f"__substg1.0_{number:04X}")


def _tagged_fixed(item, number):
    return item._fixed(number)


def text(*place: Any, absent: Any = None) -> Field[str | None]:
    return Field(_source(place, _tagged_text), _same, absent)


def texts(*place: Any, absent: Any = None) -> Field[list[str] | None]:
    return Field(_source(place, _tagged_text), _same, absent)


def data(*place: Any) -> Field[Any]:
    return Field(_source(place, _tagged_data), _same, None)


def _below_zero(value):
    return value - (1 << 32) if value >= 1 << 31 else value


def number(*place: Any, absent: Any = None) -> Field[Any]:
    return Field(_source(place, _tagged_fixed), _same, absent)


def signed(*place: Any) -> Field[int | None]:
    """A number of 32 bits that can be below zero."""
    return Field(_source(place, _tagged_fixed), _below_zero, None)


def numbers(*place: Any) -> Field[tuple[int, ...] | None]:
    return Field(_source(place, _tagged_fixed), tuple, None)


def time(*place: Any) -> Field[datetime.datetime | None]:
    return Field(_source(place, _tagged_fixed), _same, None)


def flag(*place: Any, absent: Any = False) -> Field[bool]:
    return Field(_source(place, _tagged_fixed), bool, absent)


def member(*place_and_class: Any, absent: Any = None) -> Field[Any]:
    """A member of an enumeration."""
    *place, convert = place_and_class
    return Field(_source(place, _tagged_fixed), convert, absent)


def structure(*place_and_class: Any) -> Field[Any]:
    *place, convert = place_and_class
    return Field(_source(place, _tagged_data), lambda raw: convert(raw) if raw else None, None)


def each(*place_and_class: Any) -> Field[list[Any] | None]:
    """A list, each element of it converted."""
    *place, convert = place_and_class
    return Field(_source(place, _tagged_fixed), lambda some: [convert(one) for one in some], None)


def chosen(*place_and_class: Any) -> Field[set[Any] | None]:
    """A set of members of an enumeration."""
    *place, convert = place_and_class
    return Field(_source(place, _tagged_fixed), lambda some: {convert(one) for one in some}, None)

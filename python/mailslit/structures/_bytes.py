"""Reads numbers and texts from the start of some bytes on."""

from __future__ import annotations

import struct


class Reader:
    def __init__(self, data: bytes, position: int = 0) -> None:
        self.data = data
        self.position = position

    def take(self, count: int) -> bytes:
        end = self.position + count
        if end > len(self.data):
            raise OSError("Not enough bytes left in buffer.")
        part, self.position = self.data[self.position : end], end
        return part

    def rest(self) -> bytes:
        return self.take(len(self.data) - self.position)

    def unpack(self, layout: str):
        """The numbers of a layout, in which the bytes stand in little endian order."""
        return struct.unpack(f"<{layout}", self.take(struct.calcsize(f"<{layout}")))

    def number(self, layout: str = "I"):
        return self.unpack(layout)[0]

    def sized(self) -> bytes:
        """Bytes behind the number that tells how many they are."""
        return self.take(self.number())

    def until_zero(self, wide: bool = False) -> bytes:
        """The bytes before the zero that ends them."""
        step, at = (2 if wide else 1), self.position
        end = bytes(step)
        while True:
            at = self.data.find(end, at)
            if at < 0:
                raise OSError("Could not find null character.")
            if (at - self.position) % step == 0:
                break
            at += 1
        found, self.position = self.data[self.position : at], at + step
        return found


def guid(data: bytes) -> str:
    """16 bytes as ``{8-4-4-4-12}``."""
    first, second, third, rest = struct.unpack("<IHH8s", data)
    rest = rest.hex().upper()
    return f"{{{first:08X}-{second:04X}-{third:04X}-{rest[:4]}-{rest[4:]}}}"


class Structure:
    """Something that is made from bytes and can be turned into them again."""

    _raw: bytes = b""

    def toBytes(self) -> bytes:
        return self._raw

    def __repr__(self) -> str:
        return f"<{type(self).__name__}>"


class Ranged:
    """An attribute that holds a number of so many bits."""

    def __init__(self, bits: int, signed: bool = False) -> None:
        low = -(1 << (bits - 1)) if signed else 0
        self._range = range(low, low + (1 << bits))

    def __set_name__(self, owner, name) -> None:
        self._name = name

    def __get__(self, item: object, owner: type | None = None) -> int:
        return item.__dict__.get(self._name, 0)

    def __set__(self, item, value) -> None:
        if value not in self._range:
            limits = f"between {self._range[0]} and {self._range[-1]}"
            if self._range[0] == 0:
                limits = f"less than 0x{len(self._range):X}"
            raise ValueError(f":property {self._name}: MUST be {limits}.")
        item.__dict__[self._name] = value

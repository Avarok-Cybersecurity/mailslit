"""Paths inside a compound file."""

from __future__ import annotations


class MSGPath:
    """The names of the storages around an entry, and its own."""

    __slots__ = ("parts",)

    def __init__(self, *parts) -> None:
        names: list[str] = []
        for part in parts:
            if isinstance(part, str):
                names += [name for name in part.replace("\\", "/").split("/") if name]
            else:
                names += MSGPath(*part).parts
        self.parts: tuple[str, ...] = tuple(names)

    def __str__(self) -> str:
        return "/".join(self.parts)

    def __repr__(self) -> str:
        return f"MSGPath({str(self)!r})"

    def __iter__(self):
        return iter(self.parts)

    def __len__(self) -> int:
        return len(self.parts)

    def __truediv__(self, other) -> MSGPath:
        return MSGPath(self, other)

    def __eq__(self, other) -> bool:
        if not isinstance(other, MSGPath):
            return NotImplemented
        return [p.upper() for p in self.parts] == [p.upper() for p in other.parts]

    def __hash__(self) -> int:
        return hash(str(self).upper())

    def __lt__(self, other) -> bool:
        return [p.upper() for p in self.parts] < [p.upper() for p in other.parts]

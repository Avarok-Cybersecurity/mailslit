"""The recipients of a message."""

from __future__ import annotations

from functools import cached_property

from ._storage import Storage
from .structures.entry_id import AddressBookEntryID, EntryID, PermanentEntryID


class Recipient(Storage):
    """Somebody to whom a message goes."""

    def __init__(self, shared, number, path, decode, string_type, type_class) -> None:
        super().__init__(shared, number, path, decode, string_type)
        self.typeFlags = self._fixed(0x0C15, default=0)
        self.type = type_class(self.typeFlags & 0xF)

    def __repr__(self) -> str:
        return f"<Recipient {self.formatted}>"

    @cached_property
    def name(self) -> str | None:
        return self._text(0x3001)

    @cached_property
    def smtpAddress(self) -> str | None:
        return self._text(0x39FE)

    @cached_property
    def email(self) -> str | None:
        return self.smtpAddress or self._text(0x3003)

    @property
    def formatted(self) -> str:
        return f"{self.name} <{self.email}>"

    @cached_property
    def account(self) -> str | None:
        return self._text(0x3A00)

    @cached_property
    def transmittableDisplayName(self) -> str | None:
        return self._text(0x3A20)

    @cached_property
    def instanceKey(self) -> bytes | None:
        return self._stream(0x0FF6, 0x0102)

    @cached_property
    def recordKey(self) -> bytes | None:
        return self._stream(0x0FF9, 0x0102)

    @cached_property
    def searchKey(self) -> bytes | None:
        return self._stream(0x300B, 0x0102)

    @cached_property
    def entryID(self) -> EntryID | None:
        """The address as an object; its class tells which kind of address it is."""
        raw = self._stream(0x0FFF, 0x0102)
        if not raw:
            return None
        found: EntryID = EntryID.autoCreate(raw)
        return PermanentEntryID(raw) if isinstance(found, AddressBookEntryID) else found

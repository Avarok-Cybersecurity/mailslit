"""Identifiers of people, folders and messages ([MS-OXCDATA] 2.2)."""

from __future__ import annotations

from typing import Any

from ..enums import (
    AddressBookType,
    ContactAddressIndex,
    DisplayType,
    EntryIDType,
    MacintoshEncoding,
    MessageFormat,
    MessageType,
    OORBodyFormat,
    WrappedType,
)
from ._bytes import Reader, Structure, guid

#: Identifiers may be wrapped in others; no program wraps more of them than this.
_MOST_LAYERS = 16


class EntryID(Structure):
    """What all kinds have in common: flags, and who gave the identifier."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.flags = reader.take(4)
        self.providerUID = reader.take(16)
        self._read(reader)
        self.position = reader.position
        self._raw = data

    def _read(self, reader: Reader) -> None:
        raise NotImplementedError

    @property
    def longTerm(self) -> bool:
        return self.flags == bytes(4)

    @property
    def entryIDType(self) -> EntryIDType | bytes:
        try:
            return EntryIDType(self.providerUID)
        except ValueError:
            return self.providerUID

    @classmethod
    def autoCreate(cls, data: bytes | None, _layer: int = 0) -> Any:
        """The identifier of the right class; None for no data."""
        if not data:
            return None
        if len(data) < 20:
            raise ValueError("Cannot create an EntryID with less than 20 bytes.")
        try:
            kind = EntryIDType(data[4:20])
        except ValueError:
            raise ValueError(
                f'Unrecognized UID "{data[4:20].hex().upper()}". '
                "You should probably report this to the developers."
            ) from None
        if kind == EntryIDType.WRAPPED:
            return WrappedEntryID(data, _layer)
        return _KINDS[kind](data)(data)


class OneOffRecipient(EntryID):
    """Somebody who is not in the address book."""

    def _read(self, reader):
        _, first, second = reader.unpack("HBB")
        self.macintoshEncoding = MacintoshEncoding(first >> 5 & 3)
        self.format = OORBodyFormat(first >> 1 & 15)
        self.messageFormat = MessageFormat(first & 1)
        self.areStringUnicode = wide = bool(second & 0x80)
        self.canLookup = not second & 0x10
        texts = [reader.until_zero(wide) for _ in range(3)]
        if wide:
            texts = [text.decode("utf-16-le", "replace") for text in texts]
        self.displayName, self.addressType, self.emailAddress = texts


class AddressBookEntryID(EntryID):
    """An entry in the address book of a server."""

    def _read(self, reader):
        self.version = reader.number()
        if self.version != 1:
            raise ValueError(f"Version must be 1 on address book entry IDs (got {self.version}).")
        self.type = AddressBookType(reader.number())
        self.X5000DN = reader.until_zero()


class ContactAddressEntryID(EntryID):
    """One of the addresses of a contact."""

    def _read(self, reader):
        reader.take(8)
        self.index = ContactAddressIndex(reader.number())
        self.entryIDCount = reader.number()
        self.entryID = MessageEntryID(reader.take(self.entryIDCount))


class PersonalDistributionListEntryID(EntryID):
    """A distribution list among the contacts."""

    def _read(self, reader):
        reader.take(8)
        index = reader.number()
        if index != 255:
            raise ValueError(f"Index must be 255 (got {index}).")
        self.entryIDCount = reader.number()
        self.entryID = MessageEntryID(reader.take(self.entryIDCount))


def _place(reader):
    """A database, and the number of an object in it."""
    database, number = guid(reader.take(16)), int.from_bytes(reader.take(6), "little")
    reader.take(2)
    return database, number


class FolderEntryID(EntryID):
    """A folder."""

    def _read(self, reader):
        self.folderType = MessageType(reader.number("H"))
        self.databaseGuid, self.globalCounter = _place(reader)


class MessageEntryID(EntryID):
    """A message in a folder."""

    def _read(self, reader):
        self.messageType = MessageType(reader.number("H"))
        self.folderDatabaseGuid, self.folderGlobalCounter = _place(reader)
        self.messageDatabaseGuid, self.messageGlobalCounter = _place(reader)


class StoreObjectEntryID(EntryID):
    """A mailbox, or all the public folders."""

    def _read(self, reader):
        self.version, self.flag = reader.unpack("BB")
        self.dllFileName = reader.take(14)
        reader.take(4)
        self.wrappedProviderUID = reader.take(16)
        self.wrappedType = WrappedType(reader.number())
        self.serverShortname = reader.until_zero()
        is_mailbox = self.wrappedType == WrappedType.MAILBOX_STORE
        self.mailboxDN = reader.until_zero().decode("latin-1") if is_mailbox else None


class NNTPNewsgroupFolderEntryID(EntryID):
    """A newsgroup."""

    def _read(self, reader):
        self.folderType = reader.number("H")
        self.newsgroupName = reader.until_zero()


class WrappedEntryID(EntryID):
    """An identifier in an identifier."""

    def __init__(self, data: bytes, _layer: int = 0) -> None:
        if _layer >= _MOST_LAYERS:
            raise ValueError("Too many identifiers inside of identifiers.")
        self._layer = _layer
        super().__init__(data)

    def _read(self, reader):
        self.type = reader.number("B")
        self.embeddedIsOneOff = not self.type & 0x80
        self.embeddedEntryID = EntryID.autoCreate(reader.rest(), self._layer + 1)


class PermanentEntryID(EntryID):
    """An entry in the address book, as address books give it ([MS-OXNSPI] 2.2.9.3)."""

    def _read(self, reader):
        reader.take(4)
        self.displayTypeString = DisplayType(reader.number())
        self.distinguishedName = reader.until_zero().decode("latin-1")


def _of_contact(data):
    version, kind = data[20:24], data[24:28]
    kinds = {4: ContactAddressEntryID, 5: PersonalDistributionListEntryID}
    found = kinds.get(int.from_bytes(kind, "little"))
    if found is None or version != b"\x03\0\0\0":
        raise ValueError(
            "Found Entry ID matching ContactAddress or PersonalDistributionList but the type "
            f"was invalid ({kind!r})."
        )
    return found


_KINDS = {
    EntryIDType.ONE_OFF_RECIPIENT: lambda _: OneOffRecipient,
    EntryIDType.ADDRESS_BOOK_RECIPIENT: lambda _: AddressBookEntryID,
    EntryIDType.CA_OR_PDL_RECIPIENT: _of_contact,
    EntryIDType.PUBLIC_MESSAGE_STORE: lambda d: FolderEntryID if len(d) == 46 else MessageEntryID,
    EntryIDType.NNTP_NEWSGROUP_FOLDER: lambda d: (
        NNTPNewsgroupFolderEntryID if d[20:22] == b"\x0c\0" else StoreObjectEntryID
    ),
}

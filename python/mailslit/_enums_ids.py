"""The enumerations in identifiers of people, folders and messages."""

from enum import Enum, IntEnum


class MessageType(IntEnum):
    """The kind of a store object."""

    PRIVATE_FOLDER = 1
    PUBLIC_FOLDER = 3
    MAPPED_PUBLIC_FOLDER = 5
    PRIVATE_MESSAGE = 7
    PUBLIC_MESSAGE = 9
    MAPPED_PUBLIC_MESSAGE = 11
    PUBLIC_NEWSGROUP_FOLDER = 12


class AddressBookType(IntEnum):
    """The kind of an entry in the address book."""

    LOCAL_MAIL_USER = 0
    DISTRIBUTION_LIST = 1
    BULLETIN_BOARD_OR_PUBLIC_FOLDER = 2
    AUTOMATED_MAILBOX = 3
    ORGANIZATIONAL_MAILBOX = 4
    PRIVATE_DISTRIBUTION_LIST = 5
    REMOTE_MAIL_USER = 6
    CONTAINER = 0x100
    TEMPLATE = 0x101
    ONE_OFF_USER = 0x102
    SEARCH = 0x200


class ContactAddressIndex(IntEnum):
    """Which address of a contact is meant."""

    EMAIL_1 = 0
    EMAIL_2 = 1
    EMAIL_3 = 2
    FAX_1 = 3
    FAX_2 = 4
    FAX_3 = 5


class DisplayType(IntEnum):
    """How an entry in the address book is shown."""

    MAILUSER = 0
    DISTLIST = 1
    FORUM = 2
    AGENT = 3
    ORGANIZATION = 4
    PRIVATE_DISTLIST = 5
    REMOTE_MAILUSER = 6
    CONTAINER = 0x100
    TEMPLATE = 0x101
    ADDRESS_TEMPLATE = 0x102
    SEARCH = 0x200


class OORBodyFormat(IntEnum):
    """The formats that a recipient wants."""

    TEXT_ONLY = 3
    HTML_ONLY = 7
    TEXT_AND_HTML = 11
    UNSPECIFIED = 0


class MacintoshEncoding(IntEnum):
    """How files of a Macintosh are packed."""

    BIN_HEX = 0
    UUENCODE = 1
    APPLE_SINGLE = 2
    APPLE_DOUBLE = 3


class WrappedType(IntEnum):
    """The kind of a wrapped store."""

    MESSAGE_STORE = 6
    MAILBOX_STORE = 12


class AttachmentPermissionType(IntEnum):
    """What others may do with a file in the cloud."""

    NONE = 0
    VIEW = 1
    EDIT = 2


class MessageFormat(IntEnum):
    """The format in which a recipient gets mail."""

    TNEF = 0
    MIME = 1


class EntryIDType(Enum):
    """The kind of an identifier, by the 16 bytes that stand in front."""

    ADDRESS_BOOK_RECIPIENT = bytes.fromhex("DCA740C8C042101AB4B908002B2FE182")
    CA_OR_PDL_RECIPIENT = bytes.fromhex("FE42AA0A18C71A10E8850B651C240000")
    NNTP_NEWSGROUP_FOLDER = bytes.fromhex("38A1BB1005E5101AA1BB08002B2A56C2")
    ONE_OFF_RECIPIENT = bytes.fromhex("812B1FA4BEA310199D6E00DD010F5402")
    PUBLIC_MESSAGE_STORE = bytes.fromhex("1A447390AA6611CD9BC800AA002FC45A")
    WRAPPED = bytes.fromhex("C091ADD3519DCF11A4A900AA0047FAA4")


class EntryIDTypeHex(Enum):
    """The same as hexadecimal text."""

    ADDRESS_BOOK_RECIPIENT = "DCA740C8C042101AB4B908002B2FE182"
    CA_OR_PDL_RECIPIENT = "FE42AA0A18C71A10E8850B651C240000"
    NNTP_NEWSGROUP_FOLDER = "38A1BB1005E5101AA1BB08002B2A56C2"
    ONE_OFF_RECIPIENT = "812B1FA4BEA310199D6E00DD010F5402"
    PUBLIC_MESSAGE_STORE = "1A447390AA6611CD9BC800AA002FC45A"
    WRAPPED = "C091ADD3519DCF11A4A900AA0047FAA4"

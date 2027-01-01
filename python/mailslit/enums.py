"""The enumerations of the reading API, with the names and values of extract-msg."""

from enum import IntEnum, IntFlag

from ._enums_calendar import (  # noqa: F401
    AppointmentAuxilaryFlag,
    AppointmentColor,
    AppointmentStateFlag,
    BusyStatus,
    ClientIntentFlag,
    IconIndex,
    MeetingObjectChange,
    MeetingType,
    RecurCalendarType,
    RecurDOW,
    RecurEndType,
    RecurFrequency,
    RecurMonthNthWeek,
    RecurPatternType,
    RecurPatternTypeSpecificWeekday,
    ResponseStatus,
    ResponseType,
    ServerProcessingAction,
    TZFlag,
)
from ._enums_ids import (  # noqa: F401
    AddressBookType,
    AttachmentPermissionType,
    ContactAddressIndex,
    DisplayType,
    EntryIDType,
    EntryIDTypeHex,
    MacintoshEncoding,
    MessageFormat,
    MessageType,
    OORBodyFormat,
    WrappedType,
)
from ._enums_ole import DVAspect, ODTCf, ODTPersist1, ODTPersist2  # noqa: F401
from ._enums_people import (  # noqa: F401
    BCImageAlignment,
    BCImageSource,
    BCLabelFormat,
    BCTemplateID,
    BCTextFormat,
    ContactLinkState,
    ElectronicAddressProperties,
    Gender,
    LogFlags,
    NoteColor,
    PostalAddressID,
    RetentionFlags,
    SideEffect,
    TaskAcceptance,
    TaskHistory,
    TaskMode,
    TaskMultipleRecipients,
    TaskOwnership,
    TaskRequestType,
    TaskState,
    TaskStatus,
)


class AttachmentType(IntEnum):
    """What an attachment is."""

    DATA = 0
    MSG = 1
    WEB = 2
    SIGNED = 3
    BROKEN = 4
    UNSUPPORTED = 5
    SIGNED_EMBEDDED = 6
    CUSTOM = 7
    UNKNOWN = 0xFFFFFFFF


class BodyTypes(IntFlag):
    """Which bodies a message stores."""

    NONE = 0
    PLAIN = 1
    RTF = 2
    HTML = 4
    ALL = 7


class DeencapType(IntEnum):
    """What to look for in RTF."""

    PLAIN = 0
    HTML = 1


class ErrorBehavior(IntFlag):
    """Which problems do not raise."""

    THROW = 0
    ATTACH_NOT_IMPLEMENTED = 1
    ATTACH_BROKEN = 2
    CUSTOM_ATTACH_TOLERANT = 4
    ATTACH_SUPPRESS_ALL = 7
    RTFDE_MALFORMED = 8
    RTFDE_UNKNOWN_ERROR = 16
    RTFDE = 24
    STANDARDS_VIOLATION = 32
    OLE_DEFECT_INCORRECT = 64
    NAMED_NAME_STREAM = 128
    SUPPRESS_ALL = 4095


class Importance(IntEnum):
    LOW = 0
    MEDIUM = 1
    HIGH = 2


class InsecureFeatures(IntFlag):
    """Accepted and not used: nothing here opens images or runs programs."""

    NONE = 0
    PIL_IMAGE_PARSING = 1
    ALL = 15


class MeetingRecipientType(IntEnum):
    ORGANIZER = 1
    SENDABLE_REQUIRED_ATTENDEE = 1
    SENDABLE_OPTIONAL_ATTENDEE = 2
    SENDABLE_RESOURCE_OBJECT = 3


class DirectoryEntryType(IntEnum):
    UNALLOCATED = 0
    STORAGE = 1
    STREAM = 2
    ROOT_STORAGE = 5


class Color(IntEnum):
    RED = 0
    BLACK = 1


class NamedPropertyType(IntEnum):
    NUMERICAL_NAMED = 0
    STRING_NAMED = 1


class Priority(IntEnum):
    URGENT = 1
    NORMAL = 0
    NOT_URGENT = 0xFFFFFFFF


class PropertyFlags(IntFlag):
    MANDATORY = 1
    READABLE = 2
    WRITABLE = 4


class RecipientType(IntEnum):
    SENDER = 0
    TO = 1
    CC = 2
    BCC = 3


class SaveType(IntEnum):
    """What a call to ``save`` has written."""

    CUSTOM = -1
    NONE = 0
    FILE = 1
    FILES = 2
    FOLDER = 3
    FOLDERS = 4


class Sensitivity(IntEnum):
    NORMAL = 0
    PERSONAL = 1
    PRIVATE = 2
    CONFIDENTIAL = 3

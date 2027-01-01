"""The enumerations of contacts, tasks, journals and notes."""

from enum import IntEnum, IntFlag


class ElectronicAddressProperties(IntEnum):
    """Which electronic addresses a contact has."""

    EMAIL_1 = 0
    EMAIL_2 = 1
    EMAIL_3 = 2
    BUSINESS_FAX = 3
    HOME_FAX = 4
    PRIMARY_FAX = 5


class ContactLinkState(IntEnum):
    """Whether a contact is linked to a person in the address list."""

    DUPLICATE_NOT_LINKED = 0
    DUPLICATE_LINKED = 1
    DUPLICATE_CANNOT_LINK = 2


class Gender(IntEnum):
    """The gender of a contact."""

    UNSPECIFIED = 0
    FEMALE = 1
    MALE = 2


class PostalAddressID(IntEnum):
    """Which address of a contact is the postal one."""

    UNSPECIFIED = 0
    HOME = 1
    WORK = 2
    OTHER = 3


class TaskAcceptance(IntEnum):
    """Whether an assigned task was accepted."""

    NOT_ASSIGNED = 0
    UNKNOWN = 1
    ACCEPTED = 2
    REJECTED = 3


class TaskHistory(IntEnum):
    """What happened last to a task."""

    NONE = 0
    ACCEPTED = 1
    REJECTED = 2
    OTHER = 3
    DUE_DATE_CHANGED = 4
    ASSIGNED = 5


class TaskMode(IntEnum):
    """What the message with a task is for."""

    UNASSIGNED = 0
    EMBEDDED_REQUEST = 1
    ACCEPTED = 2
    REJECTED = 3
    EMBEDDED_UPDATE = 4
    SELF_ASSIGNED = 5


class TaskMultipleRecipients(IntFlag):
    """Whether a task went to several people."""

    SENT = 1
    RECEIVED = 2


class TaskOwnership(IntEnum):
    """Whose copy of a task it is."""

    NOT_ASSIGNED = 0
    ASSIGNERS_COPY = 1
    ASSIGNEES_COPY = 2


class TaskState(IntEnum):
    """The state of an assignment."""

    NOT_ASSIGNED = 1
    ASSIGNEES_COPY_ACCEPTED = 2
    ASSIGNERS_COPY_ACCEPTED = 3
    ASSIGNERS_COPY_REJECTED = 4
    EMBEDDED_REJECTION = 5


class TaskStatus(IntEnum):
    """How far a task is."""

    NOT_STARTED = 0
    IN_PROGRESS = 1
    COMPLETE = 2
    WAITING_ON_OTHER = 3
    DEFERRED = 4


class TaskRequestType(IntEnum):
    """The kind of a message about a task."""

    REQUEST = 0
    ACCEPT = 1
    DECLINE = 2
    UPDATE = 3


class LogFlags(IntFlag):
    """Whether an entry of the journal has an attachment."""

    NO_JOURNAL_ASSOCIATED_ATT = 0
    HAS_JOUNRAL_ASSOCIATED_ATT = 0x40000000


class NoteColor(IntEnum):
    """The colour of a note."""

    BLUE = 0
    GREEN = 1
    PINK = 2
    YELLOW = 3
    WHITE = 4


class RetentionFlags(IntFlag):
    """How the time to keep an item was set."""

    EXPLICIT_TAG = 1
    USER_OVERRIDE = 2
    AUTO_TAG = 4
    PERSONAL_TAG = 8
    EXPLICIT_ARCHIVE_TAG = 0x10
    KEEP_IN_PLACE = 0x20
    SYSTEM_DATA = 0x40
    NEEDS_RESCAN = 0x80
    PENDING_RESCAN = 0x100


class SideEffect(IntFlag):
    """What programs do with an item when it is opened, moved or deleted."""

    OPEN_TO_DELETE = 1
    NO_FRAME = 8
    COERCE_TO_INDEX = 0x10
    OPEN_TO_COPY = 0x20
    OPEN_TO_MOVE = 0x40
    OPEN_FOR_CTX_MENU = 0x100
    CANNOT_UNDO_DELETE = 0x400
    CANNOT_UNDO_COPY = 0x800
    CANNOT_UNDO_MOVE = 0x1000
    HAS_SCRIPT = 0x2000
    OPEN_TO_PERM_DELETE = 0x4000


class BCImageAlignment(IntEnum):
    """Where the picture on a card is."""

    STRETCH = 0
    TOP_LEFT = 1
    TOP_CENTER = 2
    TOP_RIGHT = 3
    MIDDLE_LEFT = 4
    MIDDLE_CENTER = 5
    MIDDLE_RIGHT = 6
    BOTTOM_LEFT = 7
    BOTTOM_CENTER = 8
    BOTTOM_RIGHT = 9


class BCImageSource(IntEnum):
    """Which picture is on a card."""

    CONTACT_PHOTO = 0
    CARD_PHOTO = 1


class BCLabelFormat(IntFlag):
    """How a label on a card is set."""

    NO_LABEL = 0
    ALIGN_RIGHT = 1
    ALIGN_LEFT = 2
    RIGHT_TO_LEFT = 4


class BCTemplateID(IntEnum):
    """The layout of a card."""

    IM_ALIGN_LEFT = 0
    IM_ALIGN_RIGHT = 1
    IM_ALIGN_TOP = 2
    IM_ALIGN_BOTTOM = 3
    NO_IMAGE = 4
    BACKGROUND = 5


class BCTextFormat(IntFlag):
    """How a text on a card is set."""

    DEFAULT = 0
    MULTILINE = 1
    BOLD = 2
    ITALIC = 4
    UNDERLINE = 8
    RIGHT = 0x10
    CENTER = 0x20

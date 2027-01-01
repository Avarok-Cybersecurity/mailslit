"""The enumerations of calendar items."""

from enum import Enum, IntEnum, IntFlag


class AppointmentAuxilaryFlag(IntFlag):
    """What was done with a copy of an appointment."""

    COPIED = 1
    FORCE_MEETING_RESPONSE = 2
    FORWARDED = 4
    REPAIR_UPDATE_MESSAGE = 0x20


class AppointmentColor(IntEnum):
    """The colour of an appointment in old versions of Outlook."""

    NONE = 0
    RED = 1
    BLUE = 2
    GREEN = 3
    GREY = 4
    ORANGE = 5
    CYAN = 6
    OLIVE = 7
    PURPLE = 8
    TEAL = 9
    YELLOW = 10


class AppointmentStateFlag(IntFlag):
    """The state of an appointment."""

    MEETING = 1
    RECEIVED = 2
    CANCELED = 4


class BusyStatus(IntEnum):
    """How the time of an appointment is shown to others."""

    OL_FREE = 0
    OL_TENTATIVE = 1
    OL_BUSY = 2
    OL_OUT_OF_OFFICE = 3
    OL_WORKING_ELSEWHERE = 4


class ClientIntentFlag(IntFlag):
    """What the user did with a meeting."""

    MANAGER = 1
    DELEGATE = 2
    DELETED_WITH_NO_RESPONSE = 4
    DELETED_EXCEPTION_WITH_NO_RESPONSE = 8
    RESPONDED_TENTATIVE = 0x10
    RESPONSED_ACCEPT = 0x20
    RESPONDED_DECLINE = 0x40
    MODIFIED_START_TIME = 0x80
    MODIFIED_END_TIME = 0x100
    MODIFIED_LOCATION = 0x200
    RESPONDED_EXCEPTION_DECLINE = 0x400
    CANCELED = 0x800
    EXCEPTION_CANCELED = 0x1000


class ResponseStatus(IntEnum):
    """The answer to an invitation."""

    NONE = 0
    ORGANIZED = 1
    TENTATIVE = 2
    ACCEPTED = 3
    DECLINED = 4
    NOT_RESPONDED = 5


class IconIndex(IntEnum):
    """The icon of an item."""

    UNSPECIFIED = 0xFFFFFFFF
    SINGLE_INSTANCE_APPOINTMENT = 0x400
    RECURRING_APPOINTMENT = 0x401
    SINGLE_INSTANCE_MEETING = 0x402
    RECURRING_MEETING = 0x403
    MEETING_REQUEST_UPDATE = 0x404
    ACCEPT_MEETING_REQUEST = 0x405
    DECLINE_MEETING_REQUEST = 0x406
    TENTATIVELY_ACCEPT_MEETING_REQUEST = 0x407
    MEETING_CANCELLATION = 0x408
    MEETING_UPDATE_INFORMATIONAL = 0x409
    FORWARD_NOTIFICATION = 0x40B


class MeetingObjectChange(IntFlag):
    """What changed in a meeting."""

    START = 1
    END = 2
    RECUR = 4
    LOCATION = 8
    SUBJECT = 0x10
    REQUIRED_ATTENDEE = 0x20
    OPTIONAL_ATTENDEE = 0x40
    BODY = 0x80
    RESPONSE = 0x200
    ALLOW_PROPOSE = 0x400
    DEPRECATED = 0x800


class RecurCalendarType(IntEnum):
    """The calendar of a series."""

    DEFAULT = 0
    CAL_GREGORIAN = 1
    CAL_GREGORIAN_US = 2
    CAL_JAPAN = 3
    CAL_TAIWAN = 4
    CAL_KOREA = 5
    CAL_HIJRI = 6
    CAL_THAI = 7
    CAL_HEBREW = 8
    CAL_GREGORIAN_ME_FRENCH = 9
    CAL_GREGORIAN_ARABIC = 10
    CAL_GREGORIAN_XLIT_ENGLISH = 11
    CAL_GREGORIAN_XLIT_FRENCH = 12
    CAL_LUNAR_JAPANESE = 14
    CAL_CHINESE_LUNAR = 15
    CAL_SAKA = 16
    CAL_LUNAR_ETO_CHN = 17
    CAL_LUNAR_ETO_KOR = 18
    CAL_LUNAR_ROKUYOU = 19
    CAL_LUNAR_KOREAN = 20
    CAL_UMALQURA = 23


class MeetingType(IntEnum):
    """The kind of an invitation."""

    EMPTY = 0
    REQUEST = 1
    FULL = 0x10000
    INFO = 0x20000
    OUT_OF_DATE = 0x80000
    DELEGATOR_COPY = 0x100000


class ServerProcessingAction(IntFlag):
    """What the server did with a meeting."""

    DELEGATOR_WANTS_COPY = 2
    CREATED_ON_PRINCIPLE = 0x10
    UPDATED_CAL_ITEM = 0x80
    COPIED_OLD_PROPERTIES = 0x100
    SEND_AUTO_RESPONSE = 0x400
    REVIVED_EXCEPTION = 0x800
    PROCESSED_MEETING_FORWARD_NOTIFICATION = 0x1000


class ResponseType(Enum):
    """The kind of an answer."""

    ACCEPT = "pos"
    DECLINE = "neg"
    TENTATIVE = "tent"


class RecurPatternType(IntEnum):
    """How a series repeats."""

    DAY = 0
    WEEK = 1
    MONTH = 2
    MONTH_NTH = 3
    MONTH_END = 4
    HJ_MONTH = 10
    HJ_MONTH_NTH = 11
    HJ_MONTH_END = 12


class RecurFrequency(IntEnum):
    """How often a series repeats."""

    DAILY = 0x200A
    WEEKLY = 0x200B
    MONTHLY = 0x200C
    YEARLY = 0x200D


class RecurEndType(IntEnum):
    """How a series ends."""

    END_AFTER_DATE = 0x2021
    END_AFTER_N_OCCURRENCES = 0x2022
    NEVER_END = 0x2023


class RecurDOW(IntEnum):
    """The first day of the week."""

    SUNDAY = 0
    MONDAY = 1
    TUESDAY = 2
    WEDNESDAY = 3
    THURSDAY = 4
    FRIDAY = 5
    SATURDAY = 6


class RecurMonthNthWeek(IntEnum):
    """Which one of the weekdays in a month."""

    FIRST = 1
    SECOND = 2
    THIRD = 3
    FOURTH = 4
    LAST = 5


class RecurPatternTypeSpecificWeekday(IntFlag):
    """The weekdays of a series ([MS-OXOCAL] 2.2.1.44.1.3)."""

    SUNDAY = 1
    MONDAY = 2
    TUESDAY = 4
    WEDNESDAY = 8
    THURSDAY = 0x10
    FRIDAY = 0x20
    SATURDAY = 0x40


class TZFlag(IntFlag):
    """How a rule for the time zone is used."""

    RECUR_CURRENT_TZREG = 1
    EFFECTIVE_TZREG = 2

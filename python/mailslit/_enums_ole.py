"""Enumerations of objects that other programs put into a mail."""

from enum import IntEnum, IntFlag


class DVAspect(IntEnum):
    CONTENT = 1
    THUMBNAIL = 2
    ICON = 4
    DOCPRINT = 8


class ODTCf(IntEnum):
    UNSPECIFIED = 0
    RICH_TEXT_FORMAT = 1
    TEXT_FORMAT = 2
    METAFILE = 3
    BITMAP = 4
    DEVICE_INDEPENDENT_BITMAP = 5
    HTML_FORMAT = 10
    UNICODE_TEXT_FORMAT = 20


class ODTPersist1(IntFlag):
    RESERVED_1 = 1 << 0
    F_DEF_HANDLER = 1 << 1
    RESERVED_2 = 1 << 2
    RESERVED_3 = 1 << 3
    F_LINK = 1 << 4
    RESERVED_4 = 1 << 5
    F_ICON = 1 << 6
    F_IS_OLE1 = 1 << 7
    F_MANUAL = 1 << 8
    F_RECOMPOSE_ON_RESIZE = 1 << 9
    RESERVED_5 = 1 << 10
    RESERVED_6 = 1 << 11
    F_OCX = 1 << 12
    F_STREAM = 1 << 13
    RESERVED_7 = 1 << 14
    F_VIEW_OBJECT = 1 << 15


class ODTPersist2(IntFlag):
    F_EMF = 1 << 0
    RESERVED_1 = 1 << 1
    F_QUERIED_EMF = 1 << 2
    F_STORED_AS_EMF = 1 << 3
    RESERVED_2 = 1 << 4
    RESERVED_3 = 1 << 5
    RESERVED_4 = 1 << 6
    RESERVED_5 = 1 << 7
    RESERVED_6 = 1 << 8
    RESERVED_7 = 1 << 9
    RESERVED_8 = 1 << 10
    RESERVED_9 = 1 << 11
    RESERVED_10 = 1 << 12
    RESERVED_11 = 1 << 13
    RESERVED_12 = 1 << 14
    RESERVED_13 = 1 << 15

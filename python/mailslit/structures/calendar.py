"""Series of appointments, time zones, and the identifiers of meetings ([MS-OXOCAL] 2.2.1)."""

from __future__ import annotations

import struct
from typing import TYPE_CHECKING

from .. import _values
from ..enums import (
    RecurCalendarType,
    RecurDOW,
    RecurEndType,
    RecurFrequency,
    RecurMonthNthWeek,
    RecurPatternType,
    RecurPatternTypeSpecificWeekday,
    TZFlag,
)
from ._bytes import Ranged, Reader, Structure

if TYPE_CHECKING:
    import datetime

_VERSION = 0x3004
_NTH = (RecurPatternType.MONTH_NTH, RecurPatternType.HJ_MONTH_NTH)
#: What some programs write in place of NEVER_END; the specification allows it.
_NO_END = 0xFFFFFFFF


class RecurrencePattern(Structure):
    """How a series repeats. Dates are minutes since 1601."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.readerVersion, self.writerVersion = reader.unpack("HH")
        if self.readerVersion != _VERSION or self.writerVersion != _VERSION:
            raise ValueError("Reader version or writer version was not set to 0x3004.")
        self.recurFrequency = RecurFrequency(reader.number("H"))
        self.patternType = RecurPatternType(reader.number("H"))
        self.calendarType = RecurCalendarType(reader.number("H"))
        self.firstDateTime, self.period, self.slidingFlag = reader.unpack("III")
        self.patternTypeSpecific = self._specific(reader)
        end = reader.number()
        self.endType = RecurEndType.NEVER_END if end == _NO_END else RecurEndType(end)
        self.occurrenceCount = reader.number()
        self.firstDayOfWeek = RecurDOW(reader.number())
        self.deletedInstanceDates = self._dates(reader)
        self.modifiedInstanceDates = self._dates(reader)
        self.startDate, self.endDate = reader.unpack("II")
        self._raw = data[: reader.position]

    def _specific(self, reader):
        """The weekdays; or the day of the month; or the weekdays and which one of them."""
        if self.patternType == RecurPatternType.DAY:
            return None
        if self.patternType == RecurPatternType.WEEK:
            return RecurPatternTypeSpecificWeekday(reader.number())
        if self.patternType in _NTH:
            days, which = reader.unpack("II")
            return RecurPatternTypeSpecificWeekday(days), RecurMonthNthWeek(which)
        return reader.number()

    @staticmethod
    def _dates(reader):
        count = reader.number()
        return struct.unpack(f"<{count}I", reader.take(4 * count))


class SystemTime(Structure):
    """A date and a time in parts; in rules for time zones, the day on which the time changes."""

    year, month, dayOfWeek, day = Ranged(16), Ranged(16), Ranged(16), Ranged(16)
    hour, minute, second, milliseconds = Ranged(16), Ranged(16), Ranged(16), Ranged(16)
    _NAMES = ("year", "month", "dayOfWeek", "day", "hour", "minute", "second", "milliseconds")

    def __init__(self, data: bytes | None = None) -> None:
        self.unpack(data or bytes(16))

    def unpack(self, data: bytes) -> None:
        for name, value in zip(self._NAMES, struct.unpack("<8H", data)):
            setattr(self, name, value)

    def toBytes(self) -> bytes:
        return struct.pack("<8H", *(getattr(self, name) for name in self._NAMES))


class TimeZoneStruct(Structure):
    """A time zone in the old form. The differences to UTC are minutes."""

    def __init__(self, data: bytes) -> None:
        parts = struct.unpack("<iiiH16sH16s", data)
        self.bias, self.standardBias, self.daylightBias, self.standardYear = parts[:4]
        self.standardDate = SystemTime(parts[4])
        self.daylightYear = parts[5]
        self.daylightDate = SystemTime(parts[6])
        self._raw = data


class TZRule(Structure):
    """The rule of a time zone from one year on."""

    _LAYOUT = "<BBHHH14siii16s16s"
    _SIZE = struct.calcsize(_LAYOUT)

    def __init__(self, data: bytes | None = None) -> None:
        parts = struct.unpack(self._LAYOUT, data or b"\x02\x01\x3e".ljust(self._SIZE, b"\0"))
        self.majorVersion, self.minorVersion, _, flags, self.year, _ = parts[:6]
        self.flags = TZFlag(flags)
        self.bias, self.standardBias, self.daylightBias = parts[6:9]
        self.standardDate, self.daylightDate = SystemTime(parts[9]), SystemTime(parts[10])

    def toBytes(self) -> bytes:
        return struct.pack(
            self._LAYOUT,
            *(self.majorVersion, self.minorVersion, 0x3E, self.flags, self.year, b""),
            *(self.bias, self.standardBias, self.daylightBias),
            *(self.standardDate.toBytes(), self.daylightDate.toBytes()),
        )


class TimeZoneDefinition(Structure):
    """A time zone with its rules."""

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.majorVersion, self.minorVersion, _, _, length = reader.unpack("BBHHH")
        self.keyName = reader.take(2 * length).decode("utf-16-le", "replace")
        self.rules = [TZRule(reader.take(TZRule._SIZE)) for _ in range(reader.number("H"))]
        self._raw = data[: reader.position]


class GlobalObjectID(Structure):
    """What identifies a meeting in the calendars of all who take part."""

    creationTime: datetime.datetime

    def __init__(self, data: bytes) -> None:
        reader = Reader(data)
        self.byteArrayID = reader.take(16)
        high, low, self.month, self.day = reader.unpack("BBBB")
        self.year = high << 8 | low
        self.creationTime = _values.time_value(reader.number("Q"))
        reader.take(8)
        self.data = reader.sized()
        self._raw = data[: reader.position]

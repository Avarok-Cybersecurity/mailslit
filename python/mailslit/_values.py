"""Python values of fixed-length properties ([MS-OXCDATA] 2.11.1)."""

import datetime

from .null_date import NullDate

UNICODE, ANSI, BINARY = 0x001F, 0x001E, 0x0102
CURRENCY, FLOATING_TIME, TIME = 0x0006, 0x0007, 0x0040

_UNIX = 116444736000000000
_LAST_DATE = 915000000000000000
_NEVER = 915151392000000000
_1601 = datetime.datetime(1601, 1, 1)
_1970 = datetime.datetime(1970, 1, 1)
_1899 = datetime.datetime(1899, 12, 30)


def time_value(ticks):
    """A FILETIME: 100 ns units since 1601."""
    if ticks < _UNIX:
        return _1601 + datetime.timedelta(microseconds=ticks // 10)
    if ticks <= _LAST_DATE:
        when = datetime.datetime.fromtimestamp((ticks - _UNIX) / 1e7, datetime.timezone.utc)
        try:
            return when.astimezone()
        except (OSError, OverflowError):  # Windows does not know the local time of far dates.
            return when
    if ticks == _NEVER:
        return NullDate(4500, 12, 31, 23, 59)
    try:
        when = _1970 + datetime.timedelta(hours=1, seconds=(ticks - _UNIX) / 1e7)
    except OverflowError:
        when = datetime.datetime.max
    return NullDate(*when.timetuple()[:6], when.microsecond)


def fixed(kind, value):
    """Turns what the extension gives into what the API promises."""
    if kind == TIME:
        return time_value(value)
    if kind == CURRENCY:
        from decimal import Decimal

        return Decimal(value).scaleb(-4)
    if kind == FLOATING_TIME:
        try:
            return _1899 + datetime.timedelta(days=value)
        except (OverflowError, ValueError):  # Infinity, no number, or a year that Python lacks.
            return value
    return value

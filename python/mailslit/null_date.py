"""Dates that mean "never"."""

import datetime


class NullDate(datetime.datetime):
    """A date after the year 4500, which Outlook writes where there is none."""

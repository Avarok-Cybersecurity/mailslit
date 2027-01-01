"""Appointments, meetings, and mails about them."""

from __future__ import annotations

from typing import Any

from ._calendar_fields import (
    AppointmentFields,
    CalendarBaseFields,
    CalendarFields,
    ExceptionFields,
    ForwardFields,
    RelatedFields,
    RequestFields,
    ResponseFields,
)
from ._fields import APPOINTMENT
from ._message import MessageBase
from .enums import (
    AppointmentStateFlag,
    MeetingRecipientType,
    RecurPatternType,
    ResponseStatus,
    ResponseType,
    SaveType,
)

_STATUS = {
    ResponseStatus.NONE: "None",
    ResponseStatus.ORGANIZED: "Meeting organizer",
    ResponseStatus.TENTATIVE: "Tentatively accepted",
    ResponseStatus.ACCEPTED: "Accepted",
    ResponseStatus.DECLINED: "Declined",
    ResponseStatus.NOT_RESPONDED: "Not yet responded",
}
_REPEATS = {RecurPatternType.DAY: "Daily", RecurPatternType.WEEK: "Weekly"}


class CalendarBase(CalendarBaseFields, MessageBase):
    """What appointments and mails about meetings have in common."""

    recipientTypeClass = MeetingRecipientType

    # Calendar programs take the people from the table of recipients, never from the headers.
    def _addressees(self, field, number):
        some = [r.formatted for r in self.recipients if r.type == number]
        return self.recipientSeparator.join(some) or None


class _WithDates(CalendarBase):
    """Those that show when the meeting is and who takes part."""

    def _free_or_busy(self) -> dict[str, Any]:
        return {}

    def _status(self) -> dict[str, Any]:
        return {"-status-": {"Meeting Status": self._answer()}}

    def _answer(self):
        """The status in words; None when the item does not store it."""
        stored = self.getNamedProp("8218", APPOINTMENT) is not None
        return _STATUS[self.responseStatus] if stored else None

    def _repeats(self):
        series = self.appointmentRecur
        return "(none)" if series is None else _REPEATS.get(series.patternType, "Monthly")

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]]:
        return {
            "-main info-": {"Subject": self.subject, "Location": self.location},
            "-date-": {
                "Start": self._written_date(self.startDate),
                "End": self._written_date(self.endDate),
                **self._free_or_busy(),
            },
            "-recurrence-": {
                "Recurrance": self._repeats(),
                "Recurrence Pattern": self.recurrencePattern,
            },
            **self._status(),
            "-attendees-": {
                "Organizer": self.organizer,
                "Required Attendees": self.to,
                "Optional Attendees": self.cc,
                "Resources": self.bcc,
            },
            "-importance-": {"Importance": self.importanceString},
        }

    def _json_values(self) -> dict[str, Any]:
        return {
            "recurrence": self._repeats(),
            "recurrencePattern": self.recurrencePattern,
            "body": self.body,
            "meetingStatus": self._answer(),
            "organizer": self.organizer,
            "requiredAttendees": self.to,
            "optionalAttendees": self.cc,
            "resources": self.bcc,
            "start": self._written_date(self.startDate),
            "end": self._written_date(self.endDate),
        }


class Calendar(CalendarFields, CalendarBase):
    """What is in a calendar."""


class AppointmentMeeting(AppointmentFields, _WithDates, Calendar):
    """An appointment, or a meeting in a calendar."""

    @property
    def isMeeting(self) -> bool:
        return bool((self.appointmentStateFlags or 0) & AppointmentStateFlag.MEETING)


class MeetingRelated(RelatedFields, CalendarBase):
    """A mail about a meeting."""


class MeetingRequest(RequestFields, _WithDates, MeetingRelated):
    """An invitation."""

    def _free_or_busy(self):
        return {"Show Time As": None if self.appointmentNotAllowPropose else "Tentative"}


class MeetingCancellation(_WithDates, MeetingRelated):
    """A meeting that does not take place."""

    def _free_or_busy(self):
        return {"Show Time As": "Free"}


class MeetingResponse(ResponseFields, MeetingRelated):
    """An answer to an invitation."""

    @property
    def responseType(self) -> ResponseType:
        return ResponseType((self.classType or "").lower().rpartition(".")[2])


class MeetingForwardNotification(ForwardFields, _WithDates, MeetingRelated):
    """News that somebody forwarded an invitation."""

    def _status(self):
        return {}


class MeetingException(ExceptionFields, ForwardFields, Calendar):
    """One meeting of a series that differs from the others."""

    def _save_to(self, target, options):
        return SaveType.NONE, None

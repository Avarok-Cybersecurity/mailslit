"""The classes of Outlook items. Every one has what :class:`MessageBase` reads; the fields that only
appointments, contacts or tasks have are not there, but :meth:`MSGFile.getNamedProp` reads them."""

from ._message import MessageBase
from ._msg_file import MSGFile
from ._signed import MessageSignedBase
from .enums import MeetingRecipientType


class Message(MessageBase):
    """A mail."""


class MessageSigned(MessageSignedBase):
    """A signed mail."""


class Post(MessageBase):
    """A post in a public folder."""


class Contact(MessageBase):
    """A contact."""


class Journal(MessageBase):
    """An entry of the journal."""


class StickyNote(MessageBase):
    """A note."""


class Task(MessageBase):
    """A task."""


class TaskRequest(MessageBase):
    """A task that somebody is asked to do."""


class CalendarBase(MessageBase):
    """What appointments and meetings have in common."""

    recipientTypeClass = MeetingRecipientType


class AppointmentMeeting(CalendarBase):
    """An appointment, or a meeting in a calendar."""


class MeetingRelated(CalendarBase):
    """A mail about a meeting."""


class MeetingRequest(MeetingRelated):
    """An invitation."""


class MeetingCancellation(MeetingRelated):
    """A meeting that does not take place."""


class MeetingResponse(MeetingRelated):
    """An answer to an invitation."""


class MeetingForwardNotification(MeetingRelated):
    """News that somebody forwarded an invitation."""


class MeetingException(MeetingRelated):
    """One meeting of a series that differs from the others."""


__all__ = [
    "AppointmentMeeting", "CalendarBase", "Contact", "Journal", "MSGFile", "MeetingCancellation",
    "MeetingException", "MeetingForwardNotification", "MeetingRelated", "MeetingRequest",
    "MeetingResponse", "Message", "MessageBase", "MessageSigned", "MessageSignedBase", "Post",
    "StickyNote", "Task", "TaskRequest",
]  # fmt: skip

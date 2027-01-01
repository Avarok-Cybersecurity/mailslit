"""The classes of Outlook items."""

from ._calendar import (
    AppointmentMeeting,
    Calendar,
    CalendarBase,
    MeetingCancellation,
    MeetingException,
    MeetingForwardNotification,
    MeetingRelated,
    MeetingRequest,
    MeetingResponse,
)
from ._contact import Contact
from ._message import MessageBase
from ._msg_file import MSGFile
from ._others import Journal, Post, StickyNote, Task, TaskRequest
from ._signed import MessageSignedBase


class Message(MessageBase):
    """A mail."""


class MessageSigned(MessageSignedBase):
    """A signed mail."""


__all__ = [
    "AppointmentMeeting", "Calendar", "CalendarBase", "Contact", "Journal", "MSGFile",
    "MeetingCancellation", "MeetingException", "MeetingForwardNotification", "MeetingRelated",
    "MeetingRequest", "MeetingResponse", "Message", "MessageBase", "MessageSigned",
    "MessageSignedBase", "Post", "StickyNote", "Task", "TaskRequest",
]  # fmt: skip

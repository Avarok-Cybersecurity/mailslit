"""Tasks, journal entries, posts and notes."""

from __future__ import annotations

from typing import Any

from ._fields import COMMON, flag, member, text
from ._message import MessageBase
from ._other_fields import JournalFields, NoteFields, TaskFields
from .attachments import AttachmentBase
from .enums import TaskMode, TaskRequestType, TaskStatus
from .exceptions import StandardViolationError

_STATUS = {
    TaskStatus.NOT_STARTED: "Not Started",
    TaskStatus.IN_PROGRESS: "In Progress",
    TaskStatus.COMPLETE: "Completed",
    TaskStatus.WAITING_ON_OTHER: "Waiting on someone else",
    TaskStatus.DEFERRED: "Deferred",
}


class Post(MessageBase):
    """A post in a public folder."""

    conversation = text(0x0070)

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]]:
        return {
            "-main details-": {
                "From": self.sender,
                "Posted At": self._written_date(self.date),
                "Conversation": self.conversation,
            },
            "-subject-": {"Subject": self.subject},
            "-importance-": {"Importance": self.importanceString},
        }

    def _json_values(self) -> dict[str, Any]:
        return {
            "from": self.sender,
            "subject": self.subject,
            "date": self._written_date(self.date),
            "conversation": self.conversation,
            "body": self.body,
        }


class Journal(JournalFields, MessageBase):
    """An entry of the journal."""

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]]:
        return {
            "-basic info-": {
                "Subject": self.subject,
                "Entry Type": self.logTypeDesc or self.logType,
                "Company": ", ".join(self.companies or ()),
            },
            "-time-": {
                "Start": self._written_date(self.logStart),
                "End": self._written_date(self.logEnd),
                "Duration": f"{self.logDuration} minutes",
            },
            "-importance-": {"Importance": self.importanceString},
        }

    def _json_values(self) -> dict[str, Any]:
        return {
            "subject": self.subject,
            "entryType": self.logTypeDesc or self.logType,
            "companies": self.companies,
            "start": self._written_date(self.logStart),
            "end": self._written_date(self.logEnd),
            "duration": self.logDuration,
            "body": self.body,
        }


class StickyNote(NoteFields, MessageBase):
    """A note."""

    headerFormatProperties: None = None  # type: ignore[assignment]

    def _json_values(self) -> dict[str, Any]:
        return {
            "subject": self.subject,
            "date": self._written_date(self.date),
            "body": self.body,
            "height": self.noteHeight,
            "width": self.noteWidth,
            "color": None if self.noteColor is None else self.noteColor.name.lower(),
        }


class Task(TaskFields, MessageBase):
    """A task."""

    def _written(self):
        done = self.taskDateCompleted
        return {
            "status": None if self.taskStatus is None else _STATUS[self.taskStatus],
            "percentComplete": f"{self.percentComplete:.0%}",
            "dateCompleted": None if done is None else done.strftime(self.dateFormat),
            "totalWork": f"{self.taskEstimatedEffort or 0} minutes",
            "actualWork": f"{self.taskActualEffort or 0} minutes",
            "owner": self.taskOwner,
            "importance": self.importanceString,
        }

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]]:
        values = self._written()
        return {
            "-basic info-": {"Subject": self.subject},
            "-status-": {
                "Status": values["status"],
                "Percent Complete": values["percentComplete"],
                "Date Completed": values["dateCompleted"],
            },
            "-work-": {"Total Work": values["totalWork"], "Actual Work": values["actualWork"]},
            "-owner-": {"Owner": values["owner"]},
            "-importance-": {"Importance": values["importance"]},
        }

    def _json_values(self) -> dict[str, Any]:
        return {"subject": self.subject, **self._written()}


class TaskRequest(MessageBase):
    """A task that somebody is asked to do."""

    headerFormatProperties: None = None  # type: ignore[assignment]
    processed = flag(0x7D01)
    taskMode = member(COMMON, 0x8518, TaskMode)

    @property
    def taskRequestType(self) -> TaskRequestType | None:
        last = (self.classType or "").upper().rpartition(".")[2]
        return TaskRequestType.__members__.get("REQUEST" if last == "TASKREQUEST" else last)

    @property
    def taskObject(self) -> AttachmentBase:
        """The attachment that holds the task."""
        for attachment in self.attachments:
            if isinstance(attachment, AttachmentBase) and isinstance(attachment.data, Task):
                return attachment
        raise StandardViolationError("Task object not found on TaskRequest object.")

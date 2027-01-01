"""The properties of tasks, journal entries and notes ([MS-OXOTASK], [MS-OXOJRNL], [MS-OXONOTE])."""

from __future__ import annotations

from ._fields import (
    COMMON,
    LOG,
    NOTE,
    TASK,
    data,
    flag,
    member,
    number,
    signed,
    structure,
    text,
    texts,
    time,
)
from .enums import (
    LogFlags,
    NoteColor,
    TaskAcceptance,
    TaskHistory,
    TaskMode,
    TaskMultipleRecipients,
    TaskOwnership,
    TaskState,
    TaskStatus,
)
from .structures import RecurrencePattern


class TaskFields:
    """Of a task."""

    percentComplete = number(TASK, 0x8102, absent=0.0)
    taskAcceptanceState = member(TASK, 0x812A, TaskAcceptance)
    taskAccepted = flag(TASK, 0x8108)
    taskActualEffort = number(TASK, 0x8110)
    taskAssigner = text(TASK, 0x8121)
    taskAssigners = data(TASK, 0x8117)
    taskComplete = flag(TASK, 0x811C)
    taskCustomFlags = number(TASK, 0x8139)
    taskDateCompleted = time(TASK, 0x810F)
    taskDeadOccurrence = flag(TASK, 0x8109)
    taskDueDate = time(TASK, 0x8105)
    taskEstimatedEffort = number(TASK, 0x8111)
    taskFCreator = flag(TASK, 0x811E)
    taskFFixOffline = flag(TASK, 0x812C)
    taskFRecurring = flag(TASK, 0x8126)
    taskGlobalID = data(COMMON, 0x8519)
    taskHistory = member(TASK, 0x811A, TaskHistory)
    taskLastDelegate = text(TASK, 0x8125)
    taskLastUpdate = time(TASK, 0x8115)
    taskLastUser = text(TASK, 0x8122)
    taskMode = member(COMMON, 0x8518, TaskMode)
    taskMultipleRecipients = member(TASK, 0x8120, TaskMultipleRecipients)
    taskNoCompute = flag(TASK, 0x8124, absent=None)
    taskOrdinal = signed(TASK, 0x8123)
    taskOwner = text(TASK, 0x811F)
    taskOwnership = member(TASK, 0x8129, TaskOwnership)
    taskRecurrence = structure(TASK, 0x8116, RecurrencePattern)
    taskResetReminder = flag(TASK, 0x8107)
    taskRole = text(TASK, 0x8127)
    taskStartDate = time(TASK, 0x8104)
    taskState = member(TASK, 0x8113, TaskState)
    taskStatus = member(TASK, 0x8101, TaskStatus)
    taskStatusOnComplete = flag(TASK, 0x8119)
    taskUpdates = flag(TASK, 0x811B)
    taskVersion = number(TASK, 0x8112)
    teamTask = flag(TASK, 0x8103, absent=None)


class JournalFields:
    """Of an entry in the journal."""

    companies = texts(COMMON, 0x8539)
    logDocumentPosted = flag(LOG, 0x8711)
    logDocumentPrinted = flag(LOG, 0x870E)
    logDocumentRouted = flag(LOG, 0x8710)
    logDocumentSaved = flag(LOG, 0x870F)
    logDuration = number(LOG, 0x8707, absent=0)
    logEnd = time(LOG, 0x8708)
    logFlags = member(LOG, 0x870C, LogFlags, absent=LogFlags(0))
    logStart = time(LOG, 0x8706)
    logType = text(LOG, 0x8700)
    logTypeDesc = text(LOG, 0x8712)


class NoteFields:
    """Of a note."""

    noteColor = member(NOTE, 0x8B00, NoteColor)
    noteHeight = number(NOTE, 0x8B03)
    noteWidth = number(NOTE, 0x8B02)
    noteX = number(NOTE, 0x8B04)
    noteY = number(NOTE, 0x8B05)

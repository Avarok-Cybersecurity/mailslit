"""The properties of appointments and meetings ([MS-OXOCAL] 2.2)."""

from __future__ import annotations

from ._fields import (
    ADDRESS,
    APPOINTMENT,
    CALENDAR,
    COMMON,
    MEETING,
    PUBLIC,
    data,
    each,
    flag,
    member,
    number,
    structure,
    text,
    texts,
    time,
)
from .enums import (
    AppointmentAuxilaryFlag,
    AppointmentColor,
    AppointmentStateFlag,
    BusyStatus,
    ClientIntentFlag,
    IconIndex,
    MeetingObjectChange,
    MeetingType,
    RecurCalendarType,
    ResponseStatus,
    ServerProcessingAction,
)
from .structures import (
    EntryID,
    GlobalObjectID,
    RecurrencePattern,
    TimeZoneDefinition,
    TimeZoneStruct,
)


def _icon(number):
    try:
        return IconIndex(number)
    except ValueError:
        return number


class CalendarBaseFields:
    """Of everything in a calendar, and of mails about meetings."""

    allAttendeesString = text(APPOINTMENT, 0x8238)
    appointmentAuxilaryFlags = member(APPOINTMENT, 0x8207, AppointmentAuxilaryFlag)
    appointmentColor = member(APPOINTMENT, 0x8214, AppointmentColor)
    appointmentDuration = number(APPOINTMENT, 0x8213)
    appointmentEndWhole = time(APPOINTMENT, 0x820E)
    appointmentNotAllowPropose = flag(APPOINTMENT, 0x825A)
    appointmentRecur = structure(APPOINTMENT, 0x8216, RecurrencePattern)
    appointmentSequence = number(APPOINTMENT, 0x8201)
    appointmentStartWhole = time(APPOINTMENT, 0x820D)
    appointmentStateFlags = member(APPOINTMENT, 0x8217, AppointmentStateFlag)
    appointmentSubType = flag(APPOINTMENT, 0x8215)
    appointmentTimeZoneDefinitionEndDisplay = structure(APPOINTMENT, 0x825F, TimeZoneDefinition)
    appointmentTimeZoneDefinitionRecur = structure(APPOINTMENT, 0x8260, TimeZoneDefinition)
    appointmentTimeZoneDefinitionStartDisplay = structure(APPOINTMENT, 0x825E, TimeZoneDefinition)
    appointmentUnsendableRecipients = data(APPOINTMENT, 0x825D)
    birthdayContactAttributionDisplayName = text(ADDRESS, "BirthdayContactAttributionDisplayName")
    birthdayContactEntryID = structure(ADDRESS, "BirthdayContactEntryId", EntryID.autoCreate)
    birthdayContactPersonGuid = data(ADDRESS, "BirthdayContactPersonGuid")
    busyStatus = member(APPOINTMENT, 0x8205, BusyStatus)
    ccAttendeesString = text(APPOINTMENT, 0x823C)
    cleanGlobalObjectID = structure(MEETING, 0x0023, GlobalObjectID)
    clipEnd = time(APPOINTMENT, 0x8236)
    clipStart = time(APPOINTMENT, 0x8235)
    endDate = time(0x0061)
    globalObjectID = structure(MEETING, 0x0003, GlobalObjectID)
    iconIndex = member(0x1080, _icon)
    isBirthdayContactWritable = flag(ADDRESS, "IsBirthdayContactWritable")
    isException = flag(MEETING, 0x000A)
    isRecurring = flag(MEETING, 0x0005)
    keywords = texts(PUBLIC, "Keywords")
    linkedTaskItems = each(APPOINTMENT, 0x820C, EntryID.autoCreate)
    location = text(APPOINTMENT, 0x8208)
    meetingDoNotForward = flag(PUBLIC, "DoNotForward")
    meetingWorkspaceUrl = text(APPOINTMENT, 0x8209)
    nonSendBccTrackStatus = each(COMMON, 0x8545, ResponseStatus)
    nonSendCcTrackStatus = each(COMMON, 0x8544, ResponseStatus)
    nonSendToTrackStatus = each(COMMON, 0x8543, ResponseStatus)
    nonSendableBcc = text(COMMON, 0x8538)
    nonSendableCc = text(COMMON, 0x8537)
    nonSendableTo = text(COMMON, 0x8536)
    optionalAttendees = text(MEETING, 0x0007)
    organizer = text(0x0042)
    ownerAppointmentID = number(0x0062)
    ownerCriticalChange = time(MEETING, 0x001A)
    recurrencePattern = text(APPOINTMENT, 0x8232)
    recurring = flag(APPOINTMENT, 0x8223)
    replyRequested = flag(0x0C17)
    requiredAttendees = text(MEETING, 0x0006)
    resourceAttendees = text(MEETING, 0x0008)
    responseStatus = member(APPOINTMENT, 0x8218, ResponseStatus, absent=ResponseStatus.NONE)
    startDate = time(0x0060)
    timeZoneDescription = text(APPOINTMENT, 0x8234)
    timeZoneStruct = structure(APPOINTMENT, 0x8233, TimeZoneStruct)
    toAttendeesString = text(APPOINTMENT, 0x823B)


class CalendarFields:
    """Of everything in a calendar."""

    clientIntent = member(CALENDAR, 0x0015, ClientIntentFlag)
    fExceptionalAttendees = flag(APPOINTMENT, 0x822B, absent=None)
    reminderDelta = number(COMMON, 0x8501)
    reminderFileParameter = text(COMMON, 0x851F)
    reminderOverride = flag(COMMON, 0x851C)
    reminderPlaySound = flag(COMMON, 0x851E)
    reminderSet = flag(COMMON, 0x8503)
    reminderSignalTime = time(COMMON, 0x8560)
    reminderTime = time(COMMON, 0x8502)


class AppointmentFields:
    """Of an appointment."""

    appointmentCounterProposal = flag(APPOINTMENT, 0x8257)
    appointmentLastSequence = number(APPOINTMENT, 0x8203)
    appointmentProposalNumber = number(APPOINTMENT, 0x8259)
    appointmentReplyName = text(APPOINTMENT, 0x8230)
    appointmentReplyTime = time(APPOINTMENT, 0x8220)
    appointmentSequenceTime = time(APPOINTMENT, 0x8202)
    autoFillLocation = flag(APPOINTMENT, 0x823A)
    fInvited = flag(APPOINTMENT, 0x8229)
    isMeeting = number(APPOINTMENT, 0x8217, absent=False)
    originalStoreEntryID = structure(APPOINTMENT, 0x8237, EntryID.autoCreate)


class RelatedFields:
    """Of a mail about a meeting."""

    attendeeCriticalChange = time(MEETING, 0x0001)
    processed = flag(0x7D01)
    serverProcessed = flag(CALENDAR, 0x85CC)
    serverProcessingActions = member(CALENDAR, 0x85CD, ServerProcessingAction)
    timeZone = number(MEETING, 0x000C)
    where = text(MEETING, 0x0002)


class RequestFields:
    """Of an invitation."""

    appointmentMessageClass = text(MEETING, 0x0024)
    calendarType = member(MEETING, 0x001C, RecurCalendarType)
    changeHighlight = member(APPOINTMENT, 0x8204, MeetingObjectChange)
    forwardInstance = flag(APPOINTMENT, 0x820A)
    intendedBusyStatus = member(APPOINTMENT, 0x8224, BusyStatus)
    meetingType = member(MEETING, 0x0026, MeetingType)
    oldLocation = text(MEETING, 0x0028)
    oldWhenEndWhole = time(MEETING, 0x002A)
    oldWhenStartWhole = time(MEETING, 0x0029)


class ResponseFields:
    """Of an answer."""

    appointmentCounterProposal = flag(APPOINTMENT, 0x8257)
    appointmentProposedDuration = number(APPOINTMENT, 0x8256)
    appointmentProposedEndWhole = time(APPOINTMENT, 0x8251)
    appointmentProposedStartWhole = time(APPOINTMENT, 0x8250)
    isSilent = flag(MEETING, 0x0004)
    promptSendUpdate = flag(COMMON, 0x8045)


class ForwardFields:
    """Of news about a forwarded invitation."""

    forwardNotificationRecipients = data(APPOINTMENT, 0x8261)
    promptSendUpdate = flag(COMMON, 0x8045)


class ExceptionFields:
    """Of one meeting in a series."""

    exceptionReplaceTime = time(APPOINTMENT, 0x8228)
    fExceptionalBody = flag(APPOINTMENT, 0x8206)
    fInvited = flag(APPOINTMENT, 0x8229)

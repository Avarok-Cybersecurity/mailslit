# 08a: Calendar items

Parts: 08a calendar, [08b contact](08b-contact.md), [08c task, journal, note, post](08c-task-journal-note-post.md),
[08d structures and enumerations](08d-structures-and-enums.md). Which `PidTagMessageClass` gives which class: 01-api.md.
Cases: `cases/items-*.json`.

## 1. Reading the tables

| Short | Property set |
|---|---|
| `App` | `{00062002-0000-0000-C000-000000000046}` |
| `Addr` | `{00062004-0000-0000-C000-000000000046}` |
| `Com` | `{00062008-0000-0000-C000-000000000046}` |
| `Task`, `Log`, `Note` | `{00062003-…}`, `{0006200A-…}`, `{0006200E-…}`, same ending |
| `Meet` | `{6ED8DA90-450B-101B-98DA-00AA003F1305}` |
| `Cal` | `{11000E07-B51B-40D6-AF21-CAA85EDAB1D0}` |
| `Pub` | `{00020329-0000-0000-C000-000000000046}` |

- `App:8238 001F` is a named property: set, number (or name) and type. `0042 001F` is a tagged property.
- Type 001F also reads 001E, 101F also 101E, by the string rules of 01-api.md.
- 0040 becomes a local `datetime` by the date rules of 03-people-and-dates.md.
- An empty last column means `None`. All attributes are read-only, computed on first use and then kept.
- An enumeration value that is no member raises `ValueError("99 is not a valid BusyStatus")` when the attribute is read; the
  file opens. Flag sets accept every number. The one exception is `iconIndex` (`items-enums-*`).
- A structure that cannot be parsed raises when the attribute is read (08d). An empty stream gives `None`.
- Cases `items-properties-*` set every property of a class at once; `items-absent-*` set none.

## 2. Every class derived from `MessageBase`, and the plain message

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `classified` | Com:85B5 000B | bool | `False` |
| `commonStart`, `commonEnd` | Com:8516 0040, Com:8517 0040 | datetime | |
| `contactLinkEntry` | Com:8585 0102 | `ContactLinkEntry` | |
| `contacts` | Com:853A 101F | list of str | |
| `currentVersion`, `currentVersionName` | Com:8552 0003, Com:8554 001F | int, str | |
| `reportTag` | 0031 0102 | `ReportTag` | |
| `responseRequested` | 0063 000B | bool | `False` |
| `retentionDate`, `retentionFlags` | 301C 0040, 301D 0003 | datetime, flags `RetentionFlags` | |
| `sideEffects` | Com:8510 0003 | flags `SideEffect` | |

## 3. Class tree

```
MessageBase
  CalendarBase
    Calendar
      AppointmentMeeting      IPM.Appointment
      MeetingException        IPM.OLE.CLASS.{00061055-…}
    MeetingRelated
      MeetingRequest  MeetingCancellation  MeetingResponse  MeetingForwardNotification
```

## 4. `CalendarBase`

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `allAttendeesString` | App:8238 001F | str |  |
| `appointmentAuxilaryFlags` | App:8207 0003 | flags `AppointmentAuxilaryFlag` |  |
| `appointmentColor` | App:8214 0003 | enum `AppointmentColor` |  |
| `appointmentDuration` | App:8213 0003 | int |  |
| `appointmentEndWhole` | App:820E 0040 | datetime |  |
| `appointmentNotAllowPropose` | App:8259 0003 | bool: `True` when the number in 8259 is not 0. See "Known defects" | `False` |
| `appointmentRecur` | App:8216 0102 | `RecurrencePattern` |  |
| `appointmentSequence` | App:8201 0003 | int |  |
| `appointmentStartWhole` | App:820D 0040 | datetime |  |
| `appointmentStateFlags` | App:8217 0003 | flags `AppointmentStateFlag` |  |
| `appointmentSubType` | App:8215 000B | bool | `False` |
| `appointmentTimeZoneDefinitionEndDisplay` | App:825F 0102 | `TimeZoneDefinition` |  |
| `appointmentTimeZoneDefinitionRecur` | App:8260 0102 | `TimeZoneDefinition` |  |
| `appointmentTimeZoneDefinitionStartDisplay` | App:825E 0102 | `TimeZoneDefinition` |  |
| `appointmentUnsendableRecipients` | App:825D 0102 | bytes |  |
| `birthdayContactAttributionDisplayName` | Addr:BirthdayContactAttributionDisplayName 001F | str |  |
| `birthdayContactEntryID` | Addr:BirthdayContactEntryId 0102 | entry id |  |
| `birthdayContactPersonGuid` | Addr:BirthdayContactPersonGuid 0102 | bytes |  |
| `busyStatus` | App:8205 0003 | enum `BusyStatus` |  |
| `ccAttendeesString` | App:823C 001F | str |  |
| `cleanGlobalObjectID` | Meet:0023 0102 | `GlobalObjectID` |  |
| `clipEnd` | App:8236 0040 | datetime |  |
| `clipStart` | App:8235 0040 | datetime |  |
| `endDate` | 0061 0040 | datetime |  |
| `globalObjectID` | Meet:0003 0102 | `GlobalObjectID` |  |
| `iconIndex` | 1080 0003 | enum `IconIndex`; a number that is no member stays an int |  |
| `isBirthdayContactWritable` | Addr:IsBirthdayContactWritable 000B | bool | `False` |
| `isException` | Meet:000A 000B | bool | `False` |
| `isRecurring` | Meet:0005 000B | bool | `False` |
| `keywords` | Pub:Keywords 101F | list of str |  |
| `linkedTaskItems` | App:820C 1102 | list of entry ids |  |
| `location` | App:8208 001F | str |  |
| `meetingDoNotForward` | Pub:DoNotForward 000B | bool | `False` |
| `meetingWorkspaceUrl` | App:8209 001F | str |  |
| `nonSendBccTrackStatus` | Com:8545 1003 | list of enum `ResponseStatus` |  |
| `nonSendCcTrackStatus` | Com:8544 1003 | list of enum `ResponseStatus` |  |
| `nonSendToTrackStatus` | Com:8543 1003 | list of enum `ResponseStatus` |  |
| `nonSendableBcc` | Com:8538 001F | str |  |
| `nonSendableCc` | Com:8537 001F | str |  |
| `nonSendableTo` | Com:8536 001F | str |  |
| `optionalAttendees` | Meet:0007 001F | str |  |
| `organizer` | 0042 001F | str |  |
| `ownerAppointmentID` | 0062 0003 | int |  |
| `ownerCriticalChange` | Meet:001A 0040 | datetime |  |
| `recurrencePattern` | App:8232 001F | str |  |
| `recurring` | App:8223 000B | bool | `False` |
| `replyRequested` | 0C17 000B | bool | `False` |
| `requiredAttendees` | Meet:0006 001F | str |  |
| `resourceAttendees` | Meet:0008 001F | str |  |
| `responseStatus` | App:8218 0003 | enum `ResponseStatus` | `ResponseStatus.NONE` |
| `startDate` | 0060 0040 | datetime |  |
| `timeZoneDescription` | App:8234 001F | str |  |
| `timeZoneStruct` | App:8233 0102 | `TimeZoneStruct` |  |
| `toAttendeesString` | App:823B 001F | str |  |

- `to`, `cc`, `bcc` are always built from the recipient table (03), never from the display strings. The recipient type is read
  as `MeetingRecipientType`: 1 is `to`, 2 `cc`, 3 `bcc`. A recipient with another number, also 0, makes the **file fail to
  open**: `ValueError("0 is not a valid MeetingRecipientType")` (`items-calendar-023`).
- `MeetingRecipientType.ORGANIZER` and `SENDABLE_REQUIRED_ATTENDEE` are both 1, so the first name is shown.

## 5. `Calendar` (adds to 4)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `clientIntent` | Cal:0015 0003 | flags `ClientIntentFlag` |  |
| `fExceptionalAttendees` | App:822B 000B | bool |  |
| `reminderDelta` | Com:8501 0003 | int |  |
| `reminderFileParameter` | Com:851F 001F | str |  |
| `reminderOverride` | Com:851C 000B | bool | `False` |
| `reminderPlaySound` | Com:851E 000B | bool | `False` |
| `reminderSet` | Com:8503 000B | bool | `False` |
| `reminderSignalTime` | Com:8560 0040 | datetime |  |
| `reminderTime` | Com:8502 0040 | datetime |  |

## 6. `AppointmentMeeting` (adds to 5)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `appointmentCounterProposal` | App:8257 000B | bool | `False` |
| `appointmentLastSequence` | App:8203 0003 | int |  |
| `appointmentProposalNumber` | App:8259 0003 | int |  |
| `appointmentReplyName` | App:8230 001F | str (the annotation says datetime) |  |
| `appointmentReplyTime` | App:8220 0040 | datetime |  |
| `appointmentSequenceTime` | App:8202 0040 | datetime |  |
| `autoFillLocation` | App:823A 000B | bool | `False` |
| `fInvited` | App:8229 000B | bool | `False` |
| `isMeeting` | App:8217 0003 | bool: bit 1 of 8217 | `False` |
| `originalStoreEntryID` | App:8237 0102 | entry id |  |

## 7. `MeetingRelated` (adds to 4)

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `attendeeCriticalChange` | Meet:0001 0040 | datetime |  |
| `processed` | 7D01 000B | bool | `False` |
| `serverProcessed` | Cal:85CC 000B | bool | `False` |
| `serverProcessingActions` | Cal:85CD 0003 | flags `ServerProcessingAction` |  |
| `timeZone` | Meet:000C 0003 | int |  |
| `where` | Meet:0002 001F | str |  |

`MeetingRequest` adds:

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `appointmentMessageClass` | Meet:0024 001F | str |  |
| `calendarType` | Meet:001C 0003 | enum `RecurCalendarType` |  |
| `changeHighlight` | App:8204 0003 | flags `MeetingObjectChange` |  |
| `forwardInstance` | App:820A 000B | bool | `False` |
| `intendedBusyStatus` | App:8224 0003 | enum `BusyStatus` |  |
| `meetingType` | Meet:0026 0003 | enum `MeetingType` |  |
| `oldLocation` | Meet:0028 001F | str |  |
| `oldWhenEndWhole` | Meet:002A 0040 | datetime |  |
| `oldWhenStartWhole` | Meet:0029 0040 | datetime |  |

`MeetingResponse` adds:

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `appointmentCounterProposal` | App:8257 000B | bool | `False` |
| `appointmentProposedDuration` | App:8256 0003 | int |  |
| `appointmentProposedEndWhole` | App:8251 0040 | datetime |  |
| `appointmentProposedStartWhole` | App:8250 0040 | datetime |  |
| `isSilent` | Meet:0004 000B | bool | `False` |
| `promptSendUpdate` | Com:8045 000B | bool | `False` |

`responseType` is the part of the message class after the last dot, in lower case: `pos` `ACCEPT`, `neg` `DECLINE`, `tent`
`TENTATIVE`. Anything else raises `ValueError("'foo' is not a valid ResponseType")`. `MeetingCancellation` adds nothing.
`MeetingForwardNotification` and `MeetingException` (this one on top of 5) add:

| Attribute | Property | Value | Absent |
|---|---|---|---|
| `forwardNotificationRecipients` | App:8261 0102 | bytes |  |
| `promptSendUpdate` | Com:8045 000B | bool | `False` |
| `exceptionReplaceTime` | App:8228 0040 | datetime |  |
| `fExceptionalBody` | App:8206 000B | bool | `False` |
| `fInvited` | App:8229 000B | bool | `False` |

`MeetingException.save()` writes nothing (06).

## 8. Header lines (`headerFormatProperties`)

How groups become text and HTML: 07. Order as listed. The label `Recurrance` is spelt like that.

| Group | Label | Value |
|---|---|---|
| `-main info-` | `Subject`, `Location` | `subject`, `location` |
| `-date-` | `Start`, `End` | `startDate`, `endDate` (**not** 820D/820E), by `datetimeFormat` |
| | `Show Time As` | see below |
| `-recurrence-` | `Recurrance` | by `appointmentRecur.patternType`: `DAY` `Daily`, `WEEK` `Weekly`, all month kinds `Monthly`; no pattern `(none)`. The `recurring` flag is not used |
| | `Recurrence Pattern` | `recurrencePattern` |
| `-status-` | `Meeting Status` | `responseStatus`, next table |
| `-attendees-` | `Organizer` | `organizer` |
| | `Required Attendees`, `Optional Attendees`, `Resources` | `to`, `cc`, `bcc` |
| `-importance-` | `Importance` | `importanceString` |

| Class | `Show Time As` | `-status-` |
|---|---|---|
| `AppointmentMeeting` | no such label | yes |
| `MeetingRequest` | `Tentative`; `None` when `appointmentNotAllowPropose` is true | yes |
| `MeetingCancellation` | always `Free` | yes |
| `MeetingForwardNotification` | no such label | no such group |
| `MeetingResponse`, `MeetingException` | the lines of an ordinary message (07) | |

| `ResponseStatus` | `Meeting Status` |
|---|---|
| 0 | `None` |
| 1 | `Meeting organizer` |
| 2 | `Tentatively accepted` |
| 3 | `Accepted` |
| 4 | `Declined` |
| 5 | `Not yet responded` |

An item with nothing but a subject still prints `Recurrance: (none)` (`items-calendar-007`).

## 9. `getJson()`

The four classes with calendar header lines give, in this order: `recurrence` (the word above), `recurrencePattern`, `body`,
`meetingStatus`, `organizer`, `requiredAttendees`, `optionalAttendees`, `resources`, `start`, `end`. There is no `subject` and
no `location`. `MeetingForwardNotification` has `meetingStatus` too. `MeetingResponse` and `MeetingException` give the object of
an ordinary message. `message.json` adds `attachments` (07).

## 10. Known defects, for a decision

| Where | Observed | By [MS-OXPROPS] |
|---|---|---|
| `appointmentNotAllowPropose` | reads App:8259, the number of counter proposals | App:825A 000B |
| `Show Time As` of a request | follows the value above | would be `intendedBusyStatus` |
| recipient types other than 1 to 3 | the file cannot be opened | 0 is the originator |
| month patterns | 08d | |

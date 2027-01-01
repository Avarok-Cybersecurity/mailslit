# 08d: Structures and enumerations

Objects behind the binary properties of 08a to 08c, in `extract_msg.structures`. Binary layouts are Microsoft's: [MS-OXOCAL]
2.2.1.41 and 2.2.1.44 (time zones, recurrence), 2.2.1.27 (global object id), [MS-OXCDATA] 2.2 (entry ids), [MS-OXOCNTC]
2.2.1.7.1 (card) and 2.2.1.8 (contact link), [MS-OXOMSG] 2.2.2.22 (report tag). Only what differs or has to be known is
written here. Cases: `items-structures-*`.

All take the bytes as the single constructor argument, and have `toBytes()`. Numbers are little endian. Attributes are
read-only, except in `BusinessCardDisplayDefinition`, `FieldInfo` and `SystemTime`, whose setters check the range
(`ValueError(":property imageArea: MUST be less than 0x100.")`).

## 1. Calendar structures

| Class | Attributes |
|---|---|
| `RecurrencePattern` | `readerVersion`, `writerVersion` (both must be 3004, else `ValueError("Reader version or writer version was not set to 0x3004.")`), `recurFrequency`, `patternType`, `calendarType`, `firstDateTime`, `period`, `slidingFlag` (int), `patternTypeSpecific`, `endType`, `occurrenceCount`, `firstDayOfWeek`, `deletedInstanceDates`, `modifiedInstanceDates` (tuples of int), `startDate`, `endDate`. Dates stay raw minutes since 1601 |
| `TimeZoneStruct` | exactly 48 bytes: `bias`, `standardBias`, `daylightBias` (signed minutes), `standardYear`, `standardDate`, `daylightYear`, `daylightDate` (`SystemTime`). Other sizes: `struct.error("unpack requires a buffer of 48 bytes")` |
| `TimeZoneDefinition` | `majorVersion`, `minorVersion`, `keyName` (str), `rules` (list of `TZRule`) |
| `TZRule` | `majorVersion`, `minorVersion`, `flags` (`TZFlag`), `year`, `bias`, `standardBias`, `daylightBias`, `standardDate`, `daylightDate`. Made without bytes: version 2.1, the rest 0 |
| `SystemTime` | `year`, `month`, `dayOfWeek`, `day`, `hour`, `minute`, `second`, `milliseconds`; also `unpack(data)`; may be made without bytes (all 0) |
| `GlobalObjectID` | `byteArrayID` (16 bytes), `year`, `month`, `day` (0 when not set; the year is big endian), `creationTime` (datetime, `1601-01-01T00:00:00` for 0), `data` (bytes) |

`patternTypeSpecific` by `patternType`, as observed:

| `patternType` | Read | Value |
|---|---|---|
| `DAY` | nothing | `None` |
| `WEEK` | 4 bytes | flags `RecurPatternTypeSpecificWeekday` |
| `MONTH`, `MONTH_END`, `HJ_MONTH`, `HJ_MONTH_END` | **8 bytes** | tuple (flags `RecurPatternTypeSpecificWeekday`, enum `RecurMonthNthWeek`) |
| `MONTH_NTH`, `HJ_MONTH_NTH` | **4 bytes** | int |

- **Defect:** by [MS-OXOCAL] the last two rows are the other way round (a day number for month patterns, two words for the n-th
  weekday). Every real monthly or yearly pattern therefore raises `ValueError`, for example
  `"8225 is not a valid RecurMonthNthWeek"`, and so do the header lines and saving of the item.
- **Defect:** the weekday names are reversed: `SATURDAY` is 2 and `SUNDAY` 80, while [MS-OXOCAL] has Sunday 1, Monday 2 up to
  Saturday 40.
- Data too short: `OSError("Not enough bytes left in buffer.")`. What follows the pattern (exceptions, times of day) is ignored.
- `toBytes()` gives the same bytes back, without what was ignored. `TimeZoneDefinition.toBytes()` leaves the key name out.

## 2. Entry ids (`structures.entry_id`)

`EntryID.autoCreate(data)` picks the class; `None` or empty data gives `None`. Shorter than 20 bytes:
`ValueError("Cannot create an EntryID with less than 20 bytes.")`. Common attributes: `flags` (4 bytes), `longTerm` (`True` when
they are all zero), `providerUID` (16 bytes), `entryIDType` (enum `EntryIDType`, or the raw 16 bytes when unknown), `position`
(number of bytes used). `toBytes()` returns the original data, unused tail included.

| Provider UID | Condition | Class and attributes |
|---|---|---|
| `812B1FA4BEA310199D6E00DD010F5402` | | `OneOffRecipient`: `displayName`, `addressType`, `emailAddress` (str when `areStringUnicode`, else bytes), `canLookup`, `format` (`OORBodyFormat`), `messageFormat` (`MessageFormat`), `macintoshEncoding` |
| `DCA740C8C042101AB4B908002B2FE182` | | `AddressBookEntryID`: `version`, `type` (`AddressBookType`), `X5000DN` (bytes). Version not 1: `ValueError("Version must be 1 on address book entry IDs (got 2).")` |
| `FE42AA0A18C71A10E8850B651C240000` | version 3, then type 4 | `ContactAddressEntryID`: `index` (`ContactAddressIndex`), `entryIDCount`, `entryID` (a `MessageEntryID`) |
| | version 3, then type 5 | `PersonalDistributionListEntryID`: `entryIDCount`, `entryID`; the index must be 255, else `ValueError("Index must be 255 (got 0).")` |
| | other | `ValueError("Found Entry ID matching ContactAddress or PersonalDistributionList but the type was invalid (b'\x06\x00\x00\x00').")` |
| `1A447390AA6611CD9BC800AA002FC45A` | 46 bytes | `FolderEntryID`: `folderType` (`MessageType`), `databaseGuid`, `globalCounter` |
| | longer | `MessageEntryID`: `messageType`, `folderDatabaseGuid`, `folderGlobalCounter`, `messageDatabaseGuid`, `messageGlobalCounter` |
| `38A1BB1005E5101AA1BB08002B2A56C2` | next 2 bytes 0 | `StoreObjectEntryID`: `version`, `flag`, `dllFileName` (14 bytes), `wrappedProviderUID`, `wrappedType` (`WrappedType`), `serverShortname` (bytes), `mailboxDN` (str or `None`) |
| | next 2 bytes 000C | `NNTPNewsgroupFolderEntryID`: `folderType` (int), `newsgroupName` (bytes) |
| `C091ADD3519DCF11A4A900AA0047FAA4` | | `WrappedEntryID`: `type` (the byte, int), `embeddedIsOneOff` (`True` when bit 80 is **clear**), `embeddedEntryID` (made by `autoCreate`) |
| anything else | | `ValueError("Unrecognized UID \"FFFF…\". You should probably report this to the developers.")` |

- GUIDs are strings `{8-4-4-4-12}` in capitals; a global counter is its 6 bytes as a little endian number.
- A folder or message id of a private store begins with that store's own UID and is refused at top level as unrecognised. Inside a
  contact address it is accepted, and `entryIDType` is then the raw bytes.
- `PermanentEntryID` (`displayTypeString` enum `DisplayType`, `distinguishedName` str) has the address book UID and is never
  chosen by `autoCreate`; it can be made directly.
- `structures.misc_id`: `FolderID` (8 bytes: `replicaID`, `globalCounter`), `MessageID` (the same and `isFolder`, seen `True` only for 8 zero bytes), `ServerID`
  (`folderID`, `messageID`, `instance`; 21 bytes, the first must be 1, else `TypeError("Not a standard ServerID.")`). No attribute
  of a message class returns them.

## 3. Others

| Class | Attributes |
|---|---|
| `ContactLinkEntry` | `entries`: list of entry ids. Nonsense data can give an empty list |
| `ReportTag` | `cookie` (`PCDFEB09` and a NUL, else `ValueError("Value did not match (expected b'PCDFEB09\x00', got …).")`), `version`, `storeEntryID`, `folderEntryID`, `messageEntryID`, `searchFolderEntryID` (entry ids), `messageSearchKey`, `ansiText` (bytes). Size 0 gives `None` |
| `BusinessCardDisplayDefinition` | `majorVersion` (below 3: `ValueError("Major version was less than 3.")`), `minorVersion`, `templateID`, `imageAlignment`, `imageSource`, `backgroundColor` (tuple red, green, blue), `imageArea`, `fields` (list of `FieldInfo`) |
| `FieldInfo` | `textPropertyID` (int), `textFormat`, `labelFormat`, `fontSize`, `labelText` (str or `None`), `valueFontColor`, `labelFontColor` (tuples). `toBytes(offset)` |

**Defect:** a label's offset should count from the start of the text block after the fields. Observed: it counts from the start of the
whole value, and as many bytes as header and fields have (17 + 16 per field) must follow the label's terminator, or reading raises
`OSError("Could not find null character.")`. Real cards with labels give wrong text or this error
(`items-structures-039` to `-041`). Offset FFFE means no label. Colours are the
first three stored bytes in order; the fourth is dropped.

## 4. Enumerations (`extract_msg.enums`)

Values are hexadecimal from A on. *F* marks a flag set. Spellings are as they are (`AUXILARY`, `RESPONSED`, `JOUNRAL`).

| Name | Members |
|---|---|
| `AppointmentAuxilaryFlag` *F* | `COPIED` 1, `FORCE_MEETING_RESPONSE` 2, `FORWARDED` 4, `REPAIR_UPDATE_MESSAGE` 20 |
| `AppointmentColor` | `NONE` 0, `RED` 1, `BLUE` 2, `GREEN` 3, `GREY` 4, `ORANGE` 5, `CYAN` 6, `OLIVE` 7, `PURPLE` 8, `TEAL` 9, `YELLOW` A |
| `AppointmentStateFlag` *F* | `MEETING` 1, `RECEIVED` 2, `CANCELED` 4 |
| `BusyStatus` | `OL_FREE` 0, `OL_TENTATIVE` 1, `OL_BUSY` 2, `OL_OUT_OF_OFFICE` 3, `OL_WORKING_ELSEWHERE` 4 |
| `ClientIntentFlag` *F* | `MANAGER` 1, `DELEGATE` 2, `DELETED_WITH_NO_RESPONSE` 4, `DELETED_EXCEPTION_WITH_NO_RESPONSE` 8, `RESPONDED_TENTATIVE` 10, `RESPONSED_ACCEPT` 20, `RESPONDED_DECLINE` 40, `MODIFIED_START_TIME` 80, `MODIFIED_END_TIME` 100, `MODIFIED_LOCATION` 200, `RESPONDED_EXCEPTION_DECLINE` 400, `CANCELED` 800, `EXCEPTION_CANCELED` 1000 |
| `ResponseStatus` | `NONE` 0, `ORGANIZED` 1, `TENTATIVE` 2, `ACCEPTED` 3, `DECLINED` 4, `NOT_RESPONDED` 5 |
| `IconIndex` | `UNSPECIFIED` FFFFFFFF, `SINGLE_INSTANCE_APPOINTMENT` 400, `RECURRING_APPOINTMENT` 401, `SINGLE_INSTANCE_MEETING` 402, `RECURRING_MEETING` 403, `MEETING_REQUEST_UPDATE` 404, `ACCEPT_MEETING_REQUEST` 405, `DECLINE_MEETING_REQUEST` 406, `TENTATIVELY_ACCEPT_MEETING_REQUEST` 407, `MEETING_CANCELLATION` 408, `MEETING_UPDATE_INFORMATIONAL` 409, `FORWARD_NOTIFICATION` 40B |
| `MeetingObjectChange` *F* | `START` 1, `END` 2, `RECUR` 4, `LOCATION` 8, `SUBJECT` 10, `REQUIRED_ATTENDEE` 20, `OPTIONAL_ATTENDEE` 40, `BODY` 80, `RESPONSE` 200, `ALLOW_PROPOSE` 400, `DEPRECATED` 800 |
| `RecurCalendarType` | `DEFAULT` 0, `CAL_GREGORIAN` 1, `CAL_GREGORIAN_US` 2, `CAL_JAPAN` 3, `CAL_TAIWAN` 4, `CAL_KOREA` 5, `CAL_HIJRI` 6, `CAL_THAI` 7, `CAL_HEBREW` 8, `CAL_GREGORIAN_ME_FRENCH` 9, `CAL_GREGORIAN_ARABIC` A, `CAL_GREGORIAN_XLIT_ENGLISH` B, `CAL_GREGORIAN_XLIT_FRENCH` C, `CAL_LUNAR_JAPANESE` E, `CAL_CHINESE_LUNAR` F, `CAL_SAKA` 10, `CAL_LUNAR_ETO_CHN` 11, `CAL_LUNAR_ETO_KOR` 12, `CAL_LUNAR_ROKUYOU` 13, `CAL_LUNAR_KOREAN` 14, `CAL_UMALQURA` 17 |
| `MeetingType` | `EMPTY` 0, `REQUEST` 1, `FULL` 10000, `INFO` 20000, `OUT_OF_DATE` 80000, `DELEGATOR_COPY` 100000 |
| `ServerProcessingAction` *F* | `DELEGATOR_WANTS_COPY` 2, `CREATED_ON_PRINCIPLE` 10, `UPDATED_CAL_ITEM` 80, `COPIED_OLD_PROPERTIES` 100, `SEND_AUTO_RESPONSE` 400, `REVIVED_EXCEPTION` 800, `PROCESSED_MEETING_FORWARD_NOTIFICATION` 1000 |
| `ResponseType` | `ACCEPT` `pos`, `DECLINE` `neg`, `TENTATIVE` `tent` |
| `MeetingRecipientType` | `ORGANIZER` 1, `SENDABLE_REQUIRED_ATTENDEE` 1, `SENDABLE_OPTIONAL_ATTENDEE` 2, `SENDABLE_RESOURCE_OBJECT` 3 |
| `ElectronicAddressProperties` | `EMAIL_1` 0, `EMAIL_2` 1, `EMAIL_3` 2, `BUSINESS_FAX` 3, `HOME_FAX` 4, `PRIMARY_FAX` 5 |
| `ContactLinkState` | `DUPLICATE_NOT_LINKED` 0, `DUPLICATE_LINKED` 1, `DUPLICATE_CANNOT_LINK` 2 |
| `Gender` | `UNSPECIFIED` 0, `FEMALE` 1, `MALE` 2 |
| `PostalAddressID` | `UNSPECIFIED` 0, `HOME` 1, `WORK` 2, `OTHER` 3 |
| `TaskAcceptance` | `NOT_ASSIGNED` 0, `UNKNOWN` 1, `ACCEPTED` 2, `REJECTED` 3 |
| `TaskHistory` | `NONE` 0, `ACCEPTED` 1, `REJECTED` 2, `OTHER` 3, `DUE_DATE_CHANGED` 4, `ASSIGNED` 5 |
| `TaskMode` | `UNASSIGNED` 0, `EMBEDDED_REQUEST` 1, `ACCEPTED` 2, `REJECTED` 3, `EMBEDDED_UPDATE` 4, `SELF_ASSIGNED` 5 |
| `TaskMultipleRecipients` *F* | `SENT` 1, `RECEIVED` 2 |
| `TaskOwnership` | `NOT_ASSIGNED` 0, `ASSIGNERS_COPY` 1, `ASSIGNEES_COPY` 2 |
| `TaskState` | `NOT_ASSIGNED` 1, `ASSIGNEES_COPY_ACCEPTED` 2, `ASSIGNERS_COPY_ACCEPTED` 3, `ASSIGNERS_COPY_REJECTED` 4, `EMBEDDED_REJECTION` 5 |
| `TaskStatus` | `NOT_STARTED` 0, `IN_PROGRESS` 1, `COMPLETE` 2, `WAITING_ON_OTHER` 3, `DEFERRED` 4 |
| `TaskRequestType` | `REQUEST` 0, `ACCEPT` 1, `DECLINE` 2, `UPDATE` 3 |
| `LogFlags` *F* | `NO_JOURNAL_ASSOCIATED_ATT` 0, `HAS_JOUNRAL_ASSOCIATED_ATT` 40000000 |
| `NoteColor` | `BLUE` 0, `GREEN` 1, `PINK` 2, `YELLOW` 3, `WHITE` 4 |
| `RetentionFlags` *F* | `EXPLICIT_TAG` 1, `USER_OVERRIDE` 2, `AUTO_TAG` 4, `PERSONAL_TAG` 8, `EXPLICIT_ARCHIVE_TAG` 10, `KEEP_IN_PLACE` 20, `SYSTEM_DATA` 40, `NEEDS_RESCAN` 80, `PENDING_RESCAN` 100 |
| `SideEffect` *F* | `OPEN_TO_DELETE` 1, `NO_FRAME` 8, `COERCE_TO_INDEX` 10, `OPEN_TO_COPY` 20, `OPEN_TO_MOVE` 40, `OPEN_FOR_CTX_MENU` 100, `CANNOT_UNDO_DELETE` 400, `CANNOT_UNDO_COPY` 800, `CANNOT_UNDO_MOVE` 1000, `HAS_SCRIPT` 2000, `OPEN_TO_PERM_DELETE` 4000 |
| `RecurPatternType` | `DAY` 0, `WEEK` 1, `MONTH` 2, `MONTH_NTH` 3, `MONTH_END` 4, `HJ_MONTH` A, `HJ_MONTH_NTH` B, `HJ_MONTH_END` C |
| `RecurFrequency` | `DAILY` 200A, `WEEKLY` 200B, `MONTHLY` 200C, `YEARLY` 200D |
| `RecurEndType` | `END_AFTER_DATE` 2021, `END_AFTER_N_OCCURRENCES` 2022, `NEVER_END` 2023 |
| `RecurDOW` | `SUNDAY` 0, `MONDAY` 1, `TUESDAY` 2, `WEDNESDAY` 3, `THURSDAY` 4, `FRIDAY` 5, `SATURDAY` 6 |
| `RecurMonthNthWeek` | `FIRST` 1, `SECOND` 2, `THIRD` 3, `FOURTH` 4, `LAST` 5 |
| `RecurPatternTypeSpecificWeekday` *F* | `SATURDAY` 2, `FRIDAY` 4, `THURSDAY` 8, `WEDNESDAY` 10, `TUESDAY` 20, `MONDAY` 40, `SUNDAY` 80 |
| `TZFlag` *F* | `RECUR_CURRENT_TZREG` 1, `EFFECTIVE_TZREG` 2 |
| `MessageType` | `PRIVATE_FOLDER` 1, `PUBLIC_FOLDER` 3, `MAPPED_PUBLIC_FOLDER` 5, `PRIVATE_MESSAGE` 7, `PUBLIC_MESSAGE` 9, `MAPPED_PUBLIC_MESSAGE` B, `PUBLIC_NEWSGROUP_FOLDER` C |
| `AddressBookType` | `LOCAL_MAIL_USER` 0, `DISTRIBUTION_LIST` 1, `BULLETIN_BOARD_OR_PUBLIC_FOLDER` 2, `AUTOMATED_MAILBOX` 3, `ORGANIZATIONAL_MAILBOX` 4, `PRIVATE_DISTRIBUTION_LIST` 5, `REMOTE_MAIL_USER` 6, `CONTAINER` 100, `TEMPLATE` 101, `ONE_OFF_USER` 102, `SEARCH` 200 |
| `ContactAddressIndex` | `EMAIL_1` 0, `EMAIL_2` 1, `EMAIL_3` 2, `FAX_1` 3, `FAX_2` 4, `FAX_3` 5 |
| `DisplayType` | `MAILUSER` 0, `DISTLIST` 1, `FORUM` 2, `AGENT` 3, `ORGANIZATION` 4, `PRIVATE_DISTLIST` 5, `REMOTE_MAILUSER` 6, `CONTAINER` 100, `TEMPLATE` 101, `ADDRESS_TEMPLATE` 102, `SEARCH` 200 |
| `OORBodyFormat` | `TEXT_ONLY` 3, `HTML_ONLY` 7, `TEXT_AND_HTML` B, `UNSPECIFIED` 0 |
| `MacintoshEncoding` | `BIN_HEX` 0, `UUENCODE` 1, `APPLE_SINGLE` 2, `APPLE_DOUBLE` 3 |
| `WrappedType` | `MESSAGE_STORE` 6, `MAILBOX_STORE` C |
| `BCImageAlignment` | `STRETCH` 0, `TOP_LEFT` 1, `TOP_CENTER` 2, `TOP_RIGHT` 3, `MIDDLE_LEFT` 4, `MIDDLE_CENTER` 5, `MIDDLE_RIGHT` 6, `BOTTOM_LEFT` 7, `BOTTOM_CENTER` 8, `BOTTOM_RIGHT` 9 |
| `BCImageSource` | `CONTACT_PHOTO` 0, `CARD_PHOTO` 1 |
| `BCLabelFormat` *F* | `NO_LABEL` 0, `ALIGN_RIGHT` 1, `ALIGN_LEFT` 2, `RIGHT_TO_LEFT` 4 |
| `BCTemplateID` | `IM_ALIGN_LEFT` 0, `IM_ALIGN_RIGHT` 1, `IM_ALIGN_TOP` 2, `IM_ALIGN_BOTTOM` 3, `NO_IMAGE` 4, `BACKGROUND` 5 |
| `BCTextFormat` *F* | `DEFAULT` 0, `MULTILINE` 1, `BOLD` 2, `ITALIC` 4, `UNDERLINE` 8, `RIGHT` 10, `CENTER` 20 |
| `AttachmentPermissionType` | `NONE` 0, `VIEW` 1, `EDIT` 2 |
| `EntryIDType` | `ADDRESS_BOOK_RECIPIENT`, `CA_OR_PDL_RECIPIENT`, `NNTP_NEWSGROUP_FOLDER`, `ONE_OFF_RECIPIENT`, `PUBLIC_MESSAGE_STORE`, `WRAPPED`; the values are the 16 bytes of section 2 (the NNTP one also for stores). `EntryIDTypeHex`: the same as capital hex text |
| `MessageFormat` | `TNEF` 0, `MIME` 1 |

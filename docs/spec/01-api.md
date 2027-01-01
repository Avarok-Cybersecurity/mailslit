# 01: Public reading API

extract-msg 0.60.2 on CPython 3.12. Only reading is described. Values, None cases and formats are in 02 to 05.
Cases: `cases/msg-classes-props.json`.

Out of scope here, existing in the target: saving (`save`, `saveAttachments`, `saveRaw`, `getSave*Body`, `getJson`,
`asEmailMessage`, `dump`, the `*InjectableHeader` members), writing (`OleWriter`, `export`, `exportBytes`, writable
properties), custom OLE attachment handlers (11), the command line, and the specific fields of Task, TaskRequest,
Appointment, Meeting, Contact, Journal and StickyNote (they also have everything listed for messages below).

## 1. `openMsg(path, **kwargs) -> MSGFile`

`path`:

| Given | Meaning |
|---|---|
| `str`, `pathlib.Path` | file path |
| `bytes` of 1536 or more | content of the file |
| `bytes` under 1536 | a file path |
| object with `read` (binary file, `BytesIO`) | content |
| None, `''`, `b''` | `ValueError(':param path: must be set and must not be empty.')` |
| `bytearray`, `memoryview` | `TypeError` |

Options. Unknown ones are ignored. They are also used for embedded messages.

| Option | Default | Effect |
|---|---|---|
| `strict` | `True` | False: an unrecognised message class gives a plain `MSGFile`, no exception |
| `errorBehavior` | `ErrorBehavior.THROW` | which errors are tolerated, see 05 |
| `overrideEncoding` | None | codec name used for strings in place of the file's. Applied to Unicode files also (`'utf-8'` then fails). `LookupError` if unknown |
| `delayAttachments` | False | attachments are read at the first use of `attachments`; errors in them come then |
| `recipientSeparator` | `';'` | for `to`, `cc`, `bcc` |
| `filename` | None | value of the `filename` attribute |
| `deencapsulationFunc` | None | see 02 section 5 |
| `dateFormat`, `datetimeFormat` | `'%d %B, %Y'`, `'%a, %d %b %Y %H:%M:%S %z'` | only for saved output |
| `insecureFeatures` | `InsecureFeatures.NONE` | only for saved output |
| `prefix`, `parentMsg`, `treePath`, `initAttachment` | | internal use by the target |

`openMsgBulk(path, **kwargs)`: `path` with wildcards; list of messages, or a tuple `(exception, path)` at the first failure.

The package also exports `__version__`, `Attachment`, `AttachmentBase`, `SignedAttachment`, `Message`, `MSGFile`,
`MSGPath`, `Named`, `NamedProperties`, `PropertiesStore`, `Recipient`, and the modules `attachments`, `constants`,
`enums`, `exceptions`, `msg_classes`, `null_date`, `properties`, `structures`, `utils`.

## 2. Class by message class (`001A`)

Compared without case, as a plain text prefix: "and below" means anything that begins with the entry, with or without a
dot (`IPM.NoteX` is a `Message`). The longer entry wins (`IPM.TaskRequestX` is a `TaskRequest`). Trailing spaces and NUL are tolerated.

| Message class | Result |
|---|---|
| `IPM` | `MSGFile` |
| `IPM.Note`, `REPORT`, `IPM.SkypeTeams.Message`, and below | `Message` |
| `IPM.Note.SMIME`, `IPM.Note.SMIME.MultipartSigned` (exactly) | `MessageSigned` |
| `IPM.Post` and below | `Post` |
| `IPM.Appointment` and below | `AppointmentMeeting` |
| `IPM.Schedule.Meeting.Request` / `.Canceled` / `.Resp` / `.Notification.Forward`, and below | `MeetingRequest` / `MeetingCancellation` / `MeetingResponse` / `MeetingForwardNotification` |
| `IPM.OLE.CLASS.{00061055-0000-0000-C000-000000000046}` | `MeetingException` |
| `IPM.Contact`, `IPM.DistList`, and below | `Contact` |
| `IPM.Task` / `IPM.TaskRequest`, and below | `Task` / `TaskRequest` |
| `IPM.Activity` and below | `Journal` |
| `IPM.StickyNote` and below | `StickyNote` |
| `IPM.Document`, `.Report`, `.Remote`, `.Resend`, `.Recall.Report`, `.Configuration`, other `IPM.OLE.Class`, other `IPM.Schedule.Meeting`, and below | `UnsupportedMSGTypeError` |
| `IPM.Outlook.Recall` | `UnsupportedMSGTypeError`, "refused" text |
| anything else, for example `IPM.`, `IPM.Foo`, `IPM.Journal`, `IPM.Sharing`, `IPM.InfoPathForm` | `UnrecognizedMSGTypeError` |

Inheritance: `Message` < `MessageBase` < `MSGFile`; `MessageSigned` < `MessageSignedBase` < `MessageBase`. Module paths:
`extract_msg.msg_classes.message.Message`, `.message_base.MessageBase`, `.msg.MSGFile`, and so on; all are also in
`extract_msg.msg_classes`.

## 3. `MSGFile`

Usable as a context manager; `close()` can be called twice. Values already read stay; a later stream access raises
`OSError('Attempting to open a stream from a closed OLE File')`. Attachments and recipients hold only a weak reference to
their message: when it has been collected, attributes not read yet raise
`ReferenceError('The MSGFile for this Attachment instance has been garbage collected.')`.

| Attribute | Type and value |
|---|---|
| `attachments` | tuple, in storage order |
| `attachmentsDelayed`, `attachmentsReady` | bool |
| `classType` | `str`, `001A` as written |
| `importance` | `Importance` or None (`0017`: LOW=0, MEDIUM=1, HIGH=2) |
| `importanceString` | `'High'`, `'Low'`, None for medium or absent |
| `sensitivity` | `Sensitivity` or None (`0036`: NORMAL=0, PERSONAL=1, PRIVATE=2, CONFIDENTIAL=3) |
| `priority` | `Priority` or None (`0026`: URGENT=1, NORMAL=0, NOT_URGENT=0xFFFFFFFF) |
| `classified` | bool |
| `areStringsUnicode`, `stringEncoding`, `overrideEncoding` | see 02 section 6 |
| `errorBehavior`, `insecureFeatures`, `kwargs` | the options |
| `filename` | the option, else the path as `str` if opened from a path, else None; None for embedded messages |
| `path` | what was given to `openMsg`, also on embedded messages |
| `prefix`, `prefixLen` | `MSGPath` of the message inside the file, number of parts (0 at the top, 2 per level) |
| `props` | `PropertiesStore` |
| `named`, `namedProperties` | section 5 |
| `treePath` | tuple of weak references from the top message down |

A value outside an enum raises `ValueError('7 is not a valid Importance')` when the attribute is read.

Accessors. `filename` is a `str` with `/` or `\`, a sequence of parts, or an `MSGPath`; case is ignored. Inside an embedded
message it is relative to that message, unless `prefix=False`.

| Method | Result |
|---|---|
| `getStream(filename, prefix=True)` | `bytes` or None |
| `getStringStream(filename, prefix=True)` | `str` or None. Name without the type: `'__substg1.0_0037'`. With the type it gives None |
| `getMultipleString(filename, prefix=True)`, `getMultipleBinary(...)` | list; name without the type. `[]` if there is no multi-valued stream, also when a single value exists |
| `getSingleOrMultipleString(...)`, `getSingleOrMultipleBinary(...)` | single value, else list, else `[]` |
| `exists(filename, prefix=True)` | bool, full name |
| `sExists(filename, prefix=True)` | bool, name without the type |
| `existsTypedProperty(_id, location=None, _type=None, prefix=True, propertiesInstance=None)` | `(bool, int)`, `_id` as 4 hex digits |
| `listDir(streams=True, storages=False, includePrefix=True)` | tuple of `MSGPath` |
| `slistDir(...)` same arguments | tuple of `str` with `/`, sorted |
| `getPropertyVal(name, default=None)` | value of a **fixed-length** property, else `default` |
| `getPropertyAs(propertyName, overrideClass)` | `overrideClass(value)`, or None if absent |
| `getNamedProp(propertyName, guid, default=None)`, `getNamedAs(propertyName, guid, overrideClass)` | section 5 |

`MSGPath`: `str(p)` with `/`, `p.parts`, iteration over the parts.

## 4. `props` and property values

`PropertiesStore` is keyed by 8 upper-case hex digits (`'61010003'`): `keys()`, `values()`, `items()`, `get(name, default)`,
`[name]` (`KeyError`), `len`, `in`, `getValue(name)`, `getProperties(name)`, and for a message `recipientCount`,
`attachmentCount`, `nextRecipientId`, `nextAttachmentId`. Entries are `FixedLengthProp` (`value`, `signedValue`) or
`VariableLengthProp` (`size`, `reservedFlags`); both have `name`, `propertyID` (int), `type` (int), `flags` (`PropertyFlags`).

`getPropertyVal` takes `'6101'`, `'61010003'`, `0x6101` or `0x61010003`; other names raise `ValueError`. Strings, binary data, GUIDs and
all multi-valued properties give `default`; they are read from their streams. Types:

| Type | Python value |
|---|---|
| 0002, 0003, 0014 | `int`, **unsigned**: -1 in `PtypInteger32` is 4294967295. `signedValue` gives -1 |
| 000A | `int`; 000B `bool` |
| 0004, 0005 | `float` |
| 0006 | `decimal.Decimal`, 12345 is `1.2345` |
| 0007 | naive `datetime` from the OLE date, 45292.5 is 2024-01-01 12:00 |
| 0040 | `datetime`, see 03 section 7 |

String and binary attributes depend only on the stream: a stream without a row in the property table is read, a row without
a stream gives None.

## 5. Named properties

`msg.getNamedProp(name, guid, default=None)` and the same on attachments (their own values, the map of the file).
- `name`: `str`. String names are matched without case. Numeric names are 4 upper-case hex digits without prefix, `'8501'`. An `int` raises
  `AttributeError`; `'0x8501'` is not found.
- `guid`: in braces, `'{00062008-0000-0000-C000-000000000046}'`, any case. Without braces it is not found.
- Result: for strings `str`, 101F a list of `str`, 0102 `bytes`, fixed types as in section 4 (integers unsigned). Not in the map:
  `default`. In the map with an empty string, empty bytes or an empty list: None, even if `default` is given.

`msg.namedProperties`: `.get((name, guid), default=None)`, `[(name, guid)]` (`KeyError`; `TypeError('Named property key must be a tuple
of two strings.')` for other keys). `len`, `keys` and `items` do not exist and `in` raises the same `TypeError`.

`msg.named`: the map without values. `keys()`, `values()`, `items()`, `len`, iteration, `get`, `[(name, guid)]` (without case; `in` is case sensitive). Keys are tuples
`(name, '{GUID}')` in map order, with the name as written. Values are `StringNamedProperty` or `NumericalNamedProperty` with `identifier` (the
key), `guid`, `propertyStreamID` (`'8001'`), `type` (`NamedPropertyType`), and `name` or `propertyID`. GUIDs are upper case; indexes 1 and 2 give
PS_MAPI and PS_PUBLIC_STRINGS. All messages in a file share the map of the top level.

A file without the map storage opens, but `named`, `namedProperties` and `getNamedProp` raise
`StandardViolationError('Guid stream missing from named properties.')`.

## 6. `MessageBase` (Message, MessageSigned, Post and the others)

| Attribute | Type | See |
|---|---|---|
| `subject` | `str` or None: `0037` as stored. `0E1D` and `003D` are not used; a prefix mark `\x01\x05` stays | |
| `sender`, `to`, `cc`, `bcc` | `str` or None | 03 |
| `recipients` | tuple of `Recipient` | 03 |
| `recipientSeparator`, `recipientTypeClass` | `str`, enum class | 03 |
| `date`, `receivedTime`, `parsedDate`, `isSent` | | 03 |
| `messageId`, `inReplyTo` | `str` or None | 03 |
| `header`, `headerDict`, `headerText`, `headerInit` | | 03 |
| `isRead` | bool, `0E07` bit 1 | |
| `body`, `htmlBody`, `rtfBody`, `compressedRtf` | `str`, `bytes`, `bytes`, `bytes` or None | 02 |
| `detectedBodies` | `BodyTypes` flags | 02 |
| `deencapsulatedRtf` | object or None | 04 |
| `deencapsulateBody(rtfBody, bodyType)` | `str`, `bytes` or None | 04 |
| `crlf` | `'\n'` | |

`MessageSigned` adds `signedBody`, `signedHtmlBody` (02 section 7) and `rawAttachments` (05 section 4).

Attributes are computed on first use and the same object is returned afterwards.

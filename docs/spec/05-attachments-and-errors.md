# 05: Attachments and errors

Cases: `cases/msg-attachments.json`, `cases/msg-signed.json`, `cases/msg-classes-props.json`.

## 1. Which class an attachment gets

`attachments` follows the storages `__attach_version1.0_#00000000`, ... (hexadecimal index) and stops at the first missing
index. Hidden attachments are included. Let M be `3705` (PidTagAttachMethod), 0 if absent.

| Content | Class | `type` (`AttachmentType`) | `data` |
|---|---|---|---|
| stream `37010102`, any M | `Attachment` | DATA (0) | `bytes`, `b''` if empty |
| storage `3701000D`, M = 5, or absent and the storage is a message (11 section 1) | `EmbeddedMsgAttachment` | MSG (1) | the message object |
| storage `3701000D`, other M | custom OLE object (`CustomAttachment`, CUSTOM = 7), if known | CUSTOM (7) | part 11 |
| neither, M = 7 | `WebAttachment` | WEB (2) | raises `NotImplementedError('Cannot get the data of a web attachment.')` |
| in a signed message | `SignedAttachment` | SIGNED (3) or SIGNED_EMBEDDED (6) | `bytes` or message |
| tolerated failures (section 5) | `BrokenAttachment`, `UnsupportedAttachment` | BROKEN (4), UNSUPPORTED (5) | None |

Other value: UNKNOWN = 0xFFFFFFFF. `Attachment` < `AttachmentBase` < `AttachmentABC`.
An attachment without a property stream is read as if it had no properties.

## 2. Attributes

Strings are as stored: no cleaning of path characters, NULs or spaces. Absent gives None, empty gives `''`.

| Attribute | Source |
|---|---|
| `data`, `dataType` | table above; the class of `data` |
| `longFilename`, `shortFilename`, `displayName` | `3707`, `3704`, `3001` |
| `name` | `Attachment`, `WebAttachment`: first non-empty of `longFilename`, `shortFilename`; else None. `displayName` is not used |
| `name` of an embedded message | `displayName` + `'.msg'` if not empty (`d.msg` gives `d.msg.msg`); else as above, without adding anything; else None. The subject is not used |
| `extension` | `3703`, for example `'.txt'` |
| `cid`, `contentId` | `3712`, the same value, without changing angle brackets |
| `mimetype` | `370E`, unchanged (`'IMAGE/PNG; name=x'`) |
| `hidden` | bool, `7FFE000B`; False if absent. `3714` is not used |
| `renderingPosition` | `370B`, unsigned: -1 is 4294967295; None if absent |
| `longPathname` | `370D` |
| `createdAt`, `creationTime`; `modifiedAt`, `lastModificationTime` | `3007`; `3008` |
| `attachmentEncoding`, `additionalInformation`, `payloadClass`, `exceptionReplaceTime`, `isAttachmentContactPhoto` | further properties, None / False if absent |
| `clsid` | `str`, all zeros for a stream |
| `dir`, `msg`, `treePath` | place in the file, the message, weak references |
| `props`, `namedProperties` | as on a message |

Methods: `getFilename`, `getMimetype()`, `getStream`, `getStringStream`, `getMultipleString`, `getPropertyVal`, `getNamedProp`, `exists`,
`sExists`, `existsTypedProperty(id, _type=None)` and the others of 01 section 3, relative to the attachment and without the `prefix` argument.
`listDir` and `slistDir` exist on attachments and recipients but raise `AttributeError("'MSGPath' object has no attribute
'relative_to'")` (a defect of this version).

`getFilename(**kwargs) -> str`:
1. `customFilename='x'` if given, unchanged;
2. `contentId=True` and a non-empty `cid`: the `cid` (ignored by embedded messages);
3. `name`;
4. `Attachment` only: `randomFilename`, the text `UnknownFilename `, five random characters of A-Z 0-9, and `.bin`. It is
   stable for an object, `regenerateRandomName()` changes it. In `cases/` the characters are written `?????`.
   Embedded messages return None.
On web, broken and unsupported attachments it raises `NotImplementedError`.

## 3. Embedded messages

`attachment.data` is an object of the class given by its own message class, with every attribute of 01, its own recipients, attachments,
encoding and bodies, to any depth (10 levels tried). Named property names come from the map at the top of the file. Options are
inherited. Its attachments are read while the outer file is opened, unless `delayAttachments` is set, so a defect deep inside makes `openMsg` fail.

## 4. Signed messages

A `MessageSigned` must have exactly one regular attachment, else
`StandardViolationError('Signed messages without exactly 1 (regular) attachment constitute a violation of the standard.')`.
- `rawAttachments`: tuple with the regular attachment (`smime.p7m`).
- `attachments`: tuple of `SignedAttachment`, one for each part of the MIME entity that has a file name, whatever the disposition. Parts without a name are dropped. The order is
  breadth-first: all parts of the outer level, then those one level deeper. So the outer `smime.p7s` comes before the files inside. If the data is not MIME, the tuple is empty.
- `name`, `longFilename`, `shortFilename`: the same, the decoded MIME file name.
- `data`, `asBytes`: the decoded content. A `message/rfc822` part gives the bytes of the message with LF line ends.
- `mimetype`: lower-case type without parameters. `cid`, `contentId`: None even when the part has a `Content-ID`. `hidden`: False. `emailMessage`: the part.
- A part whose top-level type is not one of application, audio, image, message, multipart, text, video (`font/woff`,
  `model/stl`, `x-foo/bar` tried) makes reading fail with `KeyError("'font/woff'")` from `openMsg`; `SUPPRESS_ALL` does not stop it,
  `delayAttachments` moves it to the first use. An unknown charset in a text part: `LookupError` in the same way.
- No case here produced SIGNED_EMBEDDED; a base64 `application/vnd.ms-outlook` part gave `bytes` and SIGNED.
- There is no `getFilename`, `displayName` or `renderingPosition`.

## 5. Errors while opening

`ErrorBehavior` flags: THROW=0, ATTACH_NOT_IMPLEMENTED=1, ATTACH_BROKEN=2, CUSTOM_ATTACH_TOLERANT=4, ATTACH_SUPPRESS_ALL=7,
RTFDE_MALFORMED=8, RTFDE_UNKNOWN_ERROR=16, RTFDE=24, STANDARDS_VIOLATION=32, OLE_DEFECT_INCORRECT=64, NAMED_NAME_STREAM=128,
SUPPRESS_ALL=4095.

| Situation | Exception and message | Tolerated by |
|---|---|---|
| file missing, a directory | `FileNotFoundError`, `IsADirectoryError` of the system | |
| not a compound file | `InvalidFileFormatError('not an OLE2 structured storage file')` | |
| compound file, no readable or an empty message class | `InvalidFileFormatError('File was confirmed to be an olefile, but was not an MSG file.')` | |
| truncated compound file | `olefile.olefile.OleFileError('incomplete OLE sector')` | |
| truncated under 1536 bytes, given as bytes | `ValueError('embedded null byte')` (taken as a path) | |
| no `__properties_version1.0` | `StandardViolationError('File does not contain a property stream.')` | STANDARDS_VIOLATION |
| recognised, not supported | `UnsupportedMSGTypeError('MSG type "X" currently is not supported by the module. If you would like support, please make a feature request.')` | |
| unknown class | `UnrecognizedMSGTypeError('Could not recognize MSG class type "X". As such, there is a high chance that support may be impossible, but you should contact the developers to find out more.')` | `strict=False` |
| code page | `UnknownCodepageError`, `UnsupportedEncodingError`, `LookupError` (02 section 6) | |
| recipient without properties | `StandardViolationError('Recipients MUST have a property stream.')` | STANDARDS_VIOLATION |
| unknown recipient type | `ValueError('4 is not a valid RecipientType')` | nothing |

The message class is checked before the property stream; with the top-level mask saying Unicode, only `001A001F` counts as the class.

Attachments (raised by `openMsg`, or by `attachments` with `delayAttachments=True`):

| Situation | Exception and message | Tolerated by, result |
|---|---|---|
| M = 1, no data | `StandardViolationError('Attachments of type data MUST have a data stream.')` | STANDARDS_VIOLATION: Broken |
| M = 0 or absent, no data | `NotImplementedError('extract-msg does not support attachments of type afNone.')` | ATTACH_NOT_IMPLEMENTED: Unsupported |
| M = 2, no data | `NotImplementedError('extract-msg does not support attachments of type afByReference. Contact the developer for support.')` | the same |
| M = 5, no data | `NotImplementedError('Could not determine attachment type (5)!')` | the same |
| unknown OLE object | `FeatureNotImplemented('No valid handler could be found for the attachment. Contact the developers for help. If the CLSID is not all zeros, include it in the title or message. (CLSID: 00000000-0000-0000-0000-000000000000)')` | the same |
| embedded message of an unknown class | `UnrecognizedMSGTypeError` | the same |
| embedded message without a class | `InvalidFileFormatError` | ATTACH_BROKEN: Broken |

ATTACH_BROKEN alone does not tolerate a missing data stream; ATTACH_SUPPRESS_ALL (7) does not either.

Later, on reading an attribute: RTF errors (02 section 4, 04 section 8), `UnicodeDecodeError`, enum `ValueError`.

## 6. Exception classes (`extract_msg.exceptions`)

`ExMsgBaseException(Exception)` is the base of all. Direct subclasses: `ConversionError`, `DataNotFoundError`, `DeencapMalformedData`,
`DeencapNotEncapsulated`, `DependencyError`, `FeatureNotImplemented`, `IncompatibleOptionsError`, `InvalidFileFormatError`,
`InvalidPropertyIdError`, `MimetypeFailureError`, `NotWritableError`, `PrefixError`, `SecurityError`, `TZError`, `TooManySectorsError`,
`UnknownCodepageError`, `UnknownTypeError`, `UnrecognizedMSGTypeError`.

| Class | Parent |
|---|---|
| `StandardViolationError` | `InvalidFileFormatError` |
| `UnsupportedEncodingError`, `UnsupportedMSGTypeError` | `FeatureNotImplemented` |
| `ExecutableNotFound`, `WKError` | `DependencyError` |

Exceptions of other packages that reach the caller: `RTFDE.exceptions.*` (04), `lark.exceptions.VisitError`,
`olefile.olefile.OleFileError`, and built-in ones.

## 7. Enums

All are in `extract_msg.enums`. Values of those used for reading: `AttachmentType` (section 1, CUSTOM=7), `RecipientType` (03), `BodyTypes` and
`DeencapType` (PLAIN=0, HTML=1), `Importance`, `Sensitivity`, `Priority` (01), `ErrorBehavior` (section 5), `InsecureFeatures` (NONE=0,
PIL_IMAGE_PARSING=1, ALL=15), `NamedPropertyType` (NUMERICAL_NAMED=0, STRING_NAMED=1), `SaveType` (CUSTOM=-1, NONE=0, FILE=1, FILES=2, FOLDER=3,
FOLDERS=4), `MessageFormat` (TNEF=0, MIME=1). `BodyTypes`, `ErrorBehavior`, `InsecureFeatures`, `PropertyFlags` are `IntFlag`, the others here `IntEnum`.

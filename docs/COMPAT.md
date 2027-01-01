# Compatibility with extract-msg

The Python package matches the reading part of **extract-msg 0.60.2** (with RTFDE 0.1.2.2). What is
matched is written down in [spec/](spec/); how it is checked is in [design/04-proof.md](design/04-proof.md).
"Same" means the same names, arguments, defaults and values.

```diff
- import extract_msg
+ import mailslit as extract_msg
```

## Functions and classes

| extract-msg 0.60.2 | mailslit | Notes |
|---|---|---|
| `openMsg(path, **options)` | same | path, `bytes` or open file; options below |
| `openMsgBulk(path, **options)` | same | |
| `Message(path)`, `MSGFile(path)` and the other classes, called with a path | same | |
| `Message`, `MessageBase`, `MessageSigned`, `MSGFile`, `Post` | same | |
| `Contact`, `Task`, `TaskRequest`, `Journal`, `StickyNote`, `AppointmentMeeting`, `MeetingRequest`, `MeetingResponse`, `MeetingCancellation`, `MeetingForwardNotification`, `MeetingException` | open, with everything a message has | their typed fields (`businessPhone`, `startDate`, …) are not there; `getNamedProp` reads them |
| `Attachment`, `EmbeddedMsgAttachment`, `WebAttachment`, `BrokenAttachment`, `UnsupportedAttachment`, `SignedAttachment` | same | |
| custom attachments: objects of other programs | not read | `FeatureNotImplemented`, or an `UnsupportedAttachment` with `ErrorBehavior.ATTACH_NOT_IMPLEMENTED` |
| `Recipient`, `PropertiesStore`, `FixedLengthProp`, `VariableLengthProp`, `Named`, `NamedProperties`, `MSGPath` | same for reading | properties cannot be changed |
| modules `enums`, `exceptions`, `null_date`, `properties`, `attachments`, `msg_classes` | same names for what is listed here | |
| modules `constants`, `structures`, `utils`, `encoding`, `ole_writer` | not provided | |
| the program `extract_msg` | not provided | |

## Attributes and methods of a message

| | |
|---|---|
| `subject`, `sender`, `to`, `cc`, `bcc`, `recipients`, `recipientSeparator` | same |
| `date`, `receivedTime`, `parsedDate` | same; `tzinfo` is the local zone as a fixed offset, not a `zoneinfo` object |
| `body`, `htmlBody`, `rtfBody`, `compressedRtf`, `signedBody`, `signedHtmlBody`, `detectedBodies`, `deencapsulateBody` | same, apart from the RTF table below |
| `header`, `headerDict`, `headerText`, `headerInit`, `messageId`, `inReplyTo` | same |
| `importance`, `importanceString`, `sensitivity`, `priority`, `classified`, `isRead`, `isSent`, `classType` | same |
| `attachments`, `rawAttachments`, `attachmentsDelayed`, `attachmentsReady` | same |
| `getStream`, `getStringStream`, `getMultipleString`, `getMultipleBinary`, `getSingleOrMultipleString`, `getSingleOrMultipleBinary`, `getStreamAs`, `getStringStreamAs` | same |
| `getPropertyVal`, `getPropertyAs`, `getNamedProp`, `getNamedAs`, `props`, `named`, `namedProperties` | same |
| `exists`, `sExists`, `existsTypedProperty`, `listDir`, `slistDir`, `prefix`, `prefixLen` | same |
| `filename`, `path`, `kwargs`, `errorBehavior`, `insecureFeatures`, `overrideEncoding`, `stringEncoding`, `areStringsUnicode` | same |
| `close`, use as a context manager | same |
| `treePath` | not provided |
| `save`, `saveAttachments`, `saveRaw`, `export`, `exportBytes` | raise `NotImplementedError` with the reason |
| `getJson`, `asEmailMessage`, `dump`, `getSaveBody`, `getSaveHtmlBody`, `getSavePdfBody`, `getSaveRtfBody` and the header parts for saved files | not provided |

Attachments: `data`, `dataType`, `name`, `longFilename`, `shortFilename`, `displayName`, `extension`, `mimetype`, `cid`,
`contentId`, `hidden`, `renderingPosition`, `longPathname`, `payloadClass`, `additionalInformation`,
`attachmentEncoding`, `createdAt`, `modifiedAt`, `exceptionReplaceTime`, `isAttachmentContactPhoto`,
`getFilename`, `randomFilename` and `regenerateRandomName` are the same. `save` raises `NotImplementedError`.

Options of `openMsg`: `strict`, `errorBehavior`, `overrideEncoding`, `delayAttachments`, `recipientSeparator`, `filename`
and `deencapsulationFunc` are the same. `insecureFeatures`, `dateFormat` and `datetimeFormat` are accepted; they concern saving.

## Where extract-msg raises and mailslit reads

| The file has | extract-msg 0.60.2 | mailslit |
|---|---|---|
| bytes in a text that the code page does not define | `UnicodeDecodeError` | U+FFFD |
| an unknown charset in an encoded word of a header | `LookupError` | the word as it stands |
| an attached file of `font/*`, `model/*` or an unknown main type in a signed mail | `KeyError` | the attachment |
| wrapped HTML without a font table, in an undescribed font, or with text after the last brace | `ValueError`, `KeyError`, `MalformedEncapsulatedRtf` | the HTML |
| two `\u` in a row, half a surrogate pair, an empty `{\*}` | `ValueError`, `UnicodeEncodeError`, `VisitError` | the text, with U+FFFD for the half |
| compressed RTF without its end mark, or a checksum on stored RTF | `MalformedRtf`, `Exception` | the RTF |
| an empty stream that names a sector all the same | `OleFileError` | the empty value |

With options that make extract-msg fall back to the plain text when RTF fails, the result differs in the same cases.

## Where both read and the values differ

| | extract-msg 0.60.2 | mailslit |
|---|---|---|
| `\ansicpg65001` in RTF | UTF-8 read as Windows-1252: `Ã¥` | `å` |
| a font without a character set, in a document with another `\ansicpg` | Windows-1252 | the code page of the document |
| character sets 77, 163, 254 and 255 of fonts | Windows-1252, or an error | Macintosh, Vietnamese, and the two of DOS |
| a byte above 0x7F that stands in the RTF itself | copied, so that `htmlBody` is not UTF-8 | decoded |
| two bytes of one character in two pieces, such as `\'82` and a letter | two characters, or an error | one character |
| the text that `\uc` announces for readers without Unicode, in inner groups | partly kept | skipped |
| the space that ends `\u9731 ` | kept | part of the control word |
| `\info`, `\pict`, `\stylesheet`, headers and footers inside wrapped HTML | in the text | left out |
| the soft hyphen `\-` | U+2027 | U+00AD |
| `detectedBodies` of an attached message | always `NONE` | the bodies it has |
| a signed mail with a part of an unknown type, opened with `delayAttachments` | an error first, later the signed part as one unopened attachment | the attachments inside |

Headers are read by Python's `email` module in both packages. Its versions differ a little: before 3.12 it keeps the line
break in front of a value that starts on the next line. Both packages show that.

## Errors

Exceptions have the names and the hierarchy of `extract_msg.exceptions`. Errors that come out of other
packages there are replaced:

| extract-msg 0.60.2 | mailslit |
|---|---|
| `olefile.OleFileError` | `InvalidFileFormatError` |
| `RTFDE.exceptions.MalformedRtf`, `MalformedEncapsulatedRtf`, plain `Exception` from compressed RTF | `DeencapMalformedData` |
| `InvalidFileFormatError` for a code page that nobody knows | `UnknownCodepageError` |
| unlimited depth and size, up to `RecursionError` or `MemoryError` | `LimitExceededError`, an `InvalidFileFormatError` |

## The crate

The Rust crate has no predecessor to match. The same rules about values hold, with one difference:
`Recipient` shows a name alone when there is no address, where the Python API writes `Name <None>`.

# Compatibility with extract-msg

The Python package matches **extract-msg 0.60.2** (with RTFDE 0.1.2.2): reading, saving, and the command line. What is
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
| `Contact`, `Task`, `TaskRequest`, `Journal`, `StickyNote`, `AppointmentMeeting`, `MeetingRequest`, `MeetingResponse`, `MeetingCancellation`, `MeetingForwardNotification`, `MeetingException` | same | with all their fields, such as `businessPhone` or `startDate` |
| `Attachment`, `EmbeddedMsgAttachment`, `WebAttachment`, `BrokenAttachment`, `UnsupportedAttachment`, `SignedAttachment` | same | |
| `CustomAttachment`, `registerHandler`, `attachments.custom_att_handler` | same | objects of other programs, such as a picture that was pasted into the text |
| `Recipient`, `PropertiesStore`, `FixedLengthProp`, `VariableLengthProp`, `Named`, `NamedProperties`, `MSGPath` | same for reading | properties cannot be changed |
| `OleWriter` | same | `fromOleFile` and `addOleEntry` need objects of the package olefile and are not provided; `fromMsg` copies an open message |
| modules `enums`, `exceptions`, `null_date`, `properties`, `attachments`, `msg_classes`, `structures`, `ole_writer` | same names for what is listed here | enumerations of printer settings are not provided |
| module `utils` | `getCommandArgs` and `setupLogging` | the others are internal functions |
| modules `constants`, `encoding`, and the files inside `msg_classes` and `structures` | not provided | import the classes from `mailslit` or from `mailslit.msg_classes` |
| `python -m extract_msg` | `python -m mailslit` | same options, see below |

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
| `save`, `saveAttachments`, `saveRaw`, `export`, `exportBytes` | same; see the tables about saving |
| `getSaveBody`, `getSaveHtmlBody`, `getSaveRtfBody`, `getSavePdfBody`, `getJson`, `asEmailMessage`, `dump`, `headerFormatProperties` and the other parts of saved files | same; see the tables about saving |
| `Contact.businessCard` | not drawn: raises `NotImplementedError` where extract-msg makes a picture with Pillow. `businessCardDisplayDefinition` tells how the card looks |

Attachments: `data`, `dataType`, `name`, `longFilename`, `shortFilename`, `displayName`, `extension`, `mimetype`, `cid`,
`contentId`, `hidden`, `renderingPosition`, `longPathname`, `payloadClass`, `additionalInformation`,
`attachmentEncoding`, `createdAt`, `modifiedAt`, `exceptionReplaceTime`, `isAttachmentContactPhoto`,
`getFilename`, `randomFilename` and `regenerateRandomName` are the same, and so is `save` with its options.

Options of `openMsg`: `strict`, `errorBehavior`, `overrideEncoding`, `delayAttachments`, `recipientSeparator`, `filename`
`deencapsulationFunc`, `insecureFeatures`, `dateFormat` and `datetimeFormat` are the same.

## Where extract-msg raises and mailslit reads

| The file has | extract-msg 0.60.2 | mailslit |
|---|---|---|
| bytes in a text that the code page does not define | `UnicodeDecodeError` | U+FFFD |
| an unknown charset in an encoded word of a header | `LookupError` | the word as it stands |
| an attached file of `font/*`, `model/*` or an unknown main type in a signed mail | `KeyError` | the attachment |
| wrapped HTML without a font table, in an undescribed font, or with text after the last brace | `ValueError`, `KeyError`, `MalformedEncapsulatedRtf` | the HTML |
| two `\u` in a row, half a surrogate pair, an empty `{\*}` | `ValueError`, `UnicodeEncodeError`, `VisitError` | the text, with U+FFFD for the half |
| compressed RTF without its end mark, or a checksum on stored RTF | `MalformedRtf`, `Exception` | the RTF |
| an address of a recipient that is a personal contact, and entry ids of other recipients | `entryID` raises `ValueError`, or gives a shifted address | the entry id |
| `presentationObjs` of an attached object, `ole` of a link to an object | `AttributeError`, `TypeError` | the streams |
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
| text behind the end of base64 in a signed mail | read on by newer versions of Python (3.13.18, 3.14.11), not by older ones | left out with every version |
| a signed mail with a part of an unknown type, opened with `delayAttachments` | an error first, later the signed part as one unopened attachment | the attachments inside |

## Where extract-msg's value contradicts Microsoft's documents

mailslit follows the document. Everywhere else it gives the value of extract-msg, also where another one could be argued for.

| Input | extract-msg 0.60.2 | mailslit | Document |
|---|---|---|---|
| `appointmentRecur` with "the 10th of every month", or "the second Tuesday" | `ValueError`, or the fields behind the pattern are shifted | the pattern | [MS-OXOCAL] 2.2.1.44.1: a day of the month has 4 bytes, a weekday of the month 8 |
| `noteX`, `noteY` of a note 200 wide at place 7, 8 | 200, 200 | 7, 8 | [MS-OXPROPS]: PidLidNoteX is 8B04, PidLidNoteY is 8B05 |
| `appointmentNotAllowPropose`, and `Show Time As` in saved meetings with counter proposals | the number of proposals; an empty line | the flag; the value | [MS-OXOCAL] 2.2.1.26: the flag is 825A |
| `taskRequestType` of class `IPM.TaskRequest.Accept` | None | `TaskRequestType.ACCEPT` | [MS-OXOTASK] 2.2.3 |
| labels in `businessCardDisplayDefinition` | counted from the start of the value | counted from the start of their block | [MS-OXOCNTC] 2.2.1.7.1 |
| `objInfo` of an attached object with the numbers 0200, 3 | format `0200`, which is none | format 3, a metafile | [MS-DOC] 2.9.165 |
| `exportBytes` of an attached message with named properties | the streams with the names are empty | the names | [MS-OXMSG] 2.2.3 |

## Saving

The names of files and folders, their order, their numbers in brackets and their contents are the same, byte for byte, for text, HTML,
RTF, JSON, raw and attachments, apart from these:

| | extract-msg 0.60.2 | mailslit |
|---|---|---|
| a name of a sender that is `.` or `..`, and a folder name that is cut to nothing | the folder above may be used | a number is added; nothing is ever written outside the folder that you name |
| an attachment called `message.txt`, like the body | replaces the body | is saved as `message (2).txt` |
| `saveAttachments(skipHidden=True)` | saves the hidden ones | saves those that are not hidden |
| an archive that has `a/b` when `a\b` is added | both are there | counted as the same name |
| a message without any header line or without a date, a calendar or journal entry with missing parts | `IndexError`, `KeyError`, `ValueError` | saved |
| a picture without a name, an attached message without a name | `TypeError` | saved under a name that is made |
| `customFilename` for a file in a signed message | without effect | used |
| prepared HTML of a page in Windows-1252 | turned into UTF-8 twice | once |
| `raw.zip` | entries carry a description in their names, such as `… - Subject` | entries carry only their numbers; attached messages are included |
| `asEmailMessage` of a message without stored headers | no subject | the subject |
| ... with stored headers | keeps `Content-Type` and the encoding of the old body | leaves them out, because the new mail has its own |

### PDF

extract-msg starts the program wkhtmltopdf, which has to be installed. mailslit draws the pages itself: no program, nothing fetched from the
network, no script run, and the same bytes for the same mail. `wkPath` and `wkOptions` are accepted and do nothing.
The layout is mailslit's own, and not the one of a browser pixel by pixel.

| In the mail | In the PDF |
|---|---|
| paragraphs, headings, lists, tables with joined cells, colours, borders, round corners, links, alignment, `<style>` with simple selectors | drawn |
| pictures that are attached to the mail or written into it (PNG, JPEG, GIF, BMP) | drawn |
| pictures with more pixels than a mail may hold, or than their data can | left out: words stand in their places, and a `PictureTooLargeWarning` has their `count` |
| pictures on the web | never fetched; their alternative text is shown |
| Latin letters with all European accents | the 14 standard fonts of PDF, which are not in the file |
| Greek, Cyrillic, Hebrew, Arabic, Chinese, Japanese, Korean, symbols, emoji | a font of the system, or of `fonts=[…]`; the used letters are stored in the file. Without a font: empty boxes that can still be searched, and a `MissingFontWarning` that names the scripts |
| Indian and other scripts whose letters change places, emoji made of several | letter by letter, which is not right for them |
| `float`, `position`, flexible boxes, gradients, background pictures, shadows, different borders around round corners, round backgrounds behind a part of a line | in the normal order, or not drawn |
| fonts that forbid embedding | not used |
| tags for screen readers | none |

Every change draws the public test mails with both and compares the pages
([`compat/compare_pages.py`](../compat/compare_pages.py)). On 1 January 2027, on a GitHub-hosted runner with Ubuntu 24.04, its
package of wkhtmltopdf, extract-msg 0.60.2 and mailslit 0.2.0:

| Of the 136 mails that both draw | mails |
|---|---:|
| every letter and digit that wkhtmltopdf shows is there | 133 |
| same number of pictures | 132 |
| same number of pages | 121 |
| words at the same place, within 10 % of the width of the page | 126 |
| words at the same place, within 2 % | 5 |

- The last row is low because the layout is another one: margins are wider, and text has the size that the mail asks for, while
  wkhtmltopdf makes it about a quarter smaller. Long mails so get more pages: the largest difference is 20 instead of 5.
- The three mails with other letters: in two, the routes read another code page; in one, an arrow of the font Wingdings is a letter
  for wkhtmltopdf and an arrow here.
- The four mails with another number of pictures: in three, wkhtmltopdf draws signs for pictures that it could not load; in one, it
  cuts pictures into pieces.
- mailslit draws 28 more: 22 that extract-msg cannot read, and 6 for which wkhtmltopdf ends with an error.

## The command line

`python -m mailslit` has the options of `python -m extract_msg`. `--raw` is accepted and does nothing in both; `saveRaw()` does it. The exit
code is 0 also when a file could not be saved, in both. These differ:

- mailslit writes no records about ordinary messages to the log.
- `--pdf` needs no other program, and `--wk-path` and `--wk-options` do nothing.
- A log file that cannot be written is reported on the standard error output.
- Errors that come from other packages or from Python have another text.

## Headers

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

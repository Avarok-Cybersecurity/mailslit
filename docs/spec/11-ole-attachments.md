# 11: Attachments with a storage of another program

Cases: `cases/ole-attachments.json` (run by `tools/runcase.py`, recorded **without** Pillow). Observations that the runner cannot express, such as
own handlers and runs with Pillow, are marked (obs).

[MS-OXCMSG] 2.2.2.9: with attach method 6 (afStorage) the property `3701000D` holds data in the format of some program. In a .msg file
it is the storage `__substg1.0_3701000D`. [MS-OLEDS] 1.3.1: the class id of the storage names the program; the streams with its native data are private to it.

## 1. From attachment to handler

An attachment with a storage `3701000D` and no stream `37010102` becomes:

| Attach method M | Class |
|---|---|
| 5 | `EmbeddedMsgAttachment`, whatever is in the storage |
| absent | `EmbeddedMsgAttachment` if the storage has a stream `__properties_version1.0`; else as the next row |
| any other (0, 1, 2, 3, 4, 6, 7 tried) | `CustomAttachment`, if a handler accepts it. A message storage with M = 6 is not accepted |

| Class id of the storage | Streams it must have | Handler |
|---|---|---|
| `00000316-0000-0000-C000-000000000046` (picture, device independent bitmap) | `CONTENTS` | `OutlookImageDIB` |
| `00000315-0000-0000-C000-000000000046` (picture, metafile) | `CONTENTS` | `OutlookImageMetafile` |
| `00020D09-0000-0000-C000-000000000046` (link to a message, [MS-OXOJRNL] journal-associated attachment) | none for the choice; see below | `LinkedObjectAttachment` |
| anything else, all zeros, `00000319-...` (enhanced metafile) | | none |

The class id decides, the names of the streams alone never do. Other streams do not matter for the choice, and the content of `CONTENTS` is not
looked at: a metafile under the bitmap class id stays an `OutlookImageDIB`, and the reverse.

No handler: `FeatureNotImplemented('No valid handler could be found for the attachment. Contact the developers for help. If the CLSID is not all zeros, include it in the title or message. (CLSID: 00000316-0000-0000-C000-000000000046)')`, with the class id found,
also when a picture has no `CONTENTS`.

A chosen handler then checks the streams. Each row is a `ValueError`:

| Situation | Handler | Message |
|---|---|---|
| `CONTENTS` of length 0 | both pictures | `Bitmap data could not be read for Outlook signature.` |
| `\x03MailStream` absent or of length 0 | linked object | `MailStream could not be found.` (pictures: accepted) |
| its length is not 0 and not 12 | all three | `MailStream is the wrong length.` |
| its first number is not a `DVAspect` | pictures | `0 is not a valid DVAspect` (linked object: accepted) |
| `\x01Ole` not empty, under 20 bytes | pictures | `OLE stream is too short.` |
| version not 0x02000001 | pictures | `OLE stream has wrong version magic.` |
| its fourth number (Reserved1) not 0 | pictures | `OLE stream has non-zero reserved int.` |

`\x03MailStream` is three little-endian 32-bit numbers: aspect, width and height in units of 0.01 mm. `enums.DVAspect`: CONTENT=1, THUMBNAIL=2,
ICON=4, DOCPRINT=8. For a linked object [MS-OXOJRNL] prescribes 4, 0, 0. Width and height may have any value.

These errors come from `openMsg`, or from `attachments` with `delayAttachments=True`. What tolerates them:

| `ErrorBehavior` | no handler | error in a handler |
|---|---|---|
| ATTACH_NOT_IMPLEMENTED (1) | `UnsupportedAttachment` | raised |
| ATTACH_BROKEN (2) | raised | `BrokenAttachment` |
| CUSTOM_ATTACH_TOLERANT (4) | raised: no effect was found | raised: no effect was found |
| STANDARDS_VIOLATION (32), OLE_DEFECT_INCORRECT (64) | raised | raised |
| ATTACH_SUPPRESS_ALL (7), SUPPRESS_ALL (4095) | `UnsupportedAttachment` | `BrokenAttachment` |

Both replacement objects keep the properties (`name`, `clsid`, ...); `data` is None. `message.save` then raises
`NotImplementedError('Unsupported attachments cannot be saved.')` unless `skipNotImplemented=True`.

## 2. `CustomAttachment`

Everything of 05 section 2 applies, with:

| Member | Value |
|---|---|
| `type` | `AttachmentType.CUSTOM` (7) |
| `customHandler` | the handler object |
| `data` | `customHandler.data` |
| `dataType` | class of `data`: `bytes` for pictures, None when `data` is None |
| `clsid` | `str`, capitals, the class id of the storage |
| `name` | `longFilename`, else `shortFilename`, else None (first non-empty). Without an added ending, and not the name of the handler |
| `randomFilename`, `regenerateRandomName()` | as for `Attachment`: `UnknownFilename ?????.bin` |
| `getStream(path)`, `exists(path)` | relative to the attachment: `'__substg1.0_3701000D/CONTENTS'` |

`getFilename(**kwargs)`: 1. `customFilename`, unchanged; 2. `contentId=True` has **no effect** on the results seen: a picture or a link with a `cid` keeps the name below;
3. `customHandler.name` if not empty; 4. `name`; 5. `randomFilename`.

`save(**kwargs)`: `data` None: nothing is written, `(SaveType.NONE, None)`. Otherwise the bytes are written as one file, `(SaveType.FILE, path)`, by the rules of 06 section 5 (forbidden characters, ` (2)`,
`zip`, `customPath`). `skipEmbedded`, `extractEmbedded` and `skipHidden` do nothing here. `data` of another class than `bytes` (own handler):
`TypeError("a bytes-like object is required, not 'str'")`, and an empty file remains (obs).

In `message.save` a custom attachment is a normal member of the list: saved in the order of the file, left out with `skipHidden` if hidden. In the JSON, `attachments` has the saved paths in the same order;
an attachment that saved nothing (a link) has no entry, not even None.

`asEmailMessage`: a picture is a part `application/octet-stream` with the name of `getFilename()`; a link is left out.

`exportBytes`, `export`: the storage is copied with all streams, inner storages and its class id, for supported and tolerated unsupported attachments and inside embedded messages.
`save(raw=True)`: the streams are in `raw.zip` like all others, for example `__attach_version1.0_#00000000/__substg1.0_3701000D/CONTENTS/contents.bin`.

## 3. Handlers (`extract_msg.attachments.custom_att_handler`)

Common members of the base class `CustomAttachmentHandler(attachment)`:

| Member | Value |
|---|---|
| `attachment` | the `CustomAttachment` |
| `getStream(filename)` | `bytes` of a stream in the storage (str `'CONTENTS'`, `'sub/y'`, or a list of parts); None if absent |
| `getStreamAs(streamID, overrideClass)` | `overrideClass(bytes)`; None if absent, the class is then not called |
| `ole` | None without `\x01Ole` (or empty), else `OleStreamStruct` |
| `objInfo` | None without `\x03ObjInfo`, else `ODTStruct` |
| `presentationObjs` | meant as a dict of the `\x02OlePres...` streams. Always raises `AttributeError("'MSGPath' object has no attribute 'relative_to'")` (known defect) |
| `name`, `data`, `obj`, `generateRtf()`, `isCorrectHandler(attachment)` | abstract, below |

| | `OutlookImageDIB` | `OutlookImageMetafile` | `LinkedObjectAttachment` |
|---|---|---|---|
| `name` | attachment's `name` + `.bmp` | attachment's `name` + `.wmf` | None; `getFilename()` gives the attachment's `name` |
| `data`, `obj` | the bytes of `CONTENTS` | the same | None, None |
| `generateRtf()` | section 4 | section 4 | None |

- The ending is always added: `l.bmp` gives `l.bmp.bmp`, `s.emf` gives `s.emf.wmf`. `.emf` is never chosen.
- **The bytes are those of `CONTENTS`, without any change.** No 14-byte file header is made for a bitmap, no placeable header for a metafile. A 2 x 2 pixel DIB of 56 bytes that begins with `28 00 00 00` is
  saved as a 56-byte `.bmp` with the same bytes. See section 6.
- Without a long and short name, `name` of both picture handlers, and so `getFilename()`, `save()`, `message.save` and `asEmailMessage`, raise
  `TypeError("int() can't convert non-string with explicit base")`. `attachment.name` is None, `data` works, and `customFilename` gets round it. `message.save` leaves an empty folder. Known defect. `displayName`, `extension`, `cid` are not used.

`LinkedObjectAttachment` has five more attributes, None if the stream is absent:

| Attribute | Stream | Value |
|---|---|---|
| `mailMsgAttFld`, `mailMsgAttMdb`, `mailMsgAttMsg`, `mailMsgAttSrchFld` | `MailMsgAttFld`, `MailMsgAttMdb`, `MailMsgAttMsg`, `MailMsgAttSrchFld` | entry id objects (08d section 2), None if empty |
| `mailMsgAttSrchKey` | `MailMsgAttSrchKey` | `bytes`, also `b''` |

The names have no `\x03` in front, as in [MS-OXOJRNL]; with it they are not found. Bad entry ids raise on reading the attribute, with the texts of 08d:
`ValueError('Cannot create an EntryID with less than 20 bytes.')`. There is no attribute for `MailMsgAttSubject`; `getStream` gives it.

### Structures

- `OleStreamStruct` ([MS-OLEDS] 2.3.3): `flags`, `linkUpdateOption` (int), `reservedMonikerStream` (None, or `MonikerStream` with `clsid` and `streamData`, both `bytes`), `toBytes()`. The length
  before the moniker counts itself: 24 for 16 + 4 bytes. Bit 0 of the flags set (linked object): reading `ole` raises `TypeError('Cannot parse an OLEStream structure for a linked object.')`; the message still opens. Bytes after the structure are ignored.
- `ODTStruct` ([MS-DOC] 2.9.165): `cf` (`ODTCf`), `odtPersist1` (`ODTPersist1`), `odtPersist2` (`ODTPersist2`), `toBytes()` (6 bytes). From a stream of 4 bytes the **first** number is taken as `cf`, the second as `odtPersist1`; `odtPersist2` is 0. An empty stream gives all zeros.
  2, 6 or more bytes: `struct.error('unpack requires a buffer of 4 bytes')`. Unknown format: `ValueError('512 is not a valid ODTCf')`.
  `ODTCf`: UNSPECIFIED=0, RICH_TEXT_FORMAT=1, TEXT_FORMAT=2, METAFILE=3, BITMAP=4, DEVICE_INDEPENDENT_BITMAP=5, HTML_FORMAT=10, UNICODE_TEXT_FORMAT=20.

## 4. `generateRtf()` of the pictures

1. Without `InsecureFeatures.PIL_IMAGE_PARSING` in `insecureFeatures` of `openMsg` (the default):
   `SecurityError('Generating the RTF for a custom attachment requires the insecure feature PIL_IMAGE_PARSING.')`, with or without Pillow.
2. With it, Pillow absent: `DependencyError('PIL or Pillow is required for inserting an Outlook Image into the body.')`.
3. With both (obs, Pillow 13.0.0) `bytes`, lines separated by LF, no LF at the end:

```
{\*\shppict
{\pict\picscalex100\picscaley100\picwW\pichH\picwgoalX\pichgoalY
\pngblip DATA}}
```

W and H: pixels. X and Y: width and height of `\x03MailStream`, read unsigned, divided by 1.7639 and rounded, which is 1/1440 inch (2540 gives 1440, 999 gives 566, 333 gives 189); 0 without that stream. DATA: the picture as a PNG file, lower-case hex.
`CONTENTS` may be a DIB or a whole `.bmp` or `.png`; the result is the same. Data that Pillow does not know, such as a metafile outside Windows, raises `PIL.UnidentifiedImageError`; cut data `OSError`. The exact PNG bytes depend on Pillow.

Nothing else depends on Pillow: opening, `data`, names, saving and exporting are the same without it.

## 5. Bodies

**No body method uses the handlers.** A handler with a counter in `generateRtf` was never called (obs) by `body`, `htmlBody`, `rtfBody`, `htmlBodyPrepared`, `getSaveBody`, `getSaveRtfBody`, `getSaveHtmlBody`, `getJson` or
`asEmailMessage`; with Pillow and the feature allowed `getSaveRtfBody` and `save(rtf=True)` gave the same RTF.

- `getSaveRtfBody()`, `save(rtf=True)`: `\objattph` stays where it is. Only the header block is added and the RTF is written again as in 07 (`\objattph\'20` becomes `\objattph \'20`).
- `htmlBody` from RTF: `\objattph` gives nothing, the following `\'20` a space (none inside `\htmlrtf`). No `<img>` is made. `getSaveHtmlBody`, with `preparedHtml` or not, and `save(html=True)` follow from that.
- The pictures are written beside the body as files. `renderingPosition` is not used.
- `htmlBodyPrepared`: `<img src="cid:ID">` is replaced as for other attachments (07), since `data` is `bytes`. The type comes from `mimetype`, else from the ending of `attachment.name`, not of `getFilename()`: a picture named `l` raises `MimetypeFailureError`, `l.bmp` gives
  `data:image/bmp;base64,...`. A link has no bytes, its image stays.

## 6. Known defects and differences from the documents

| Behaviour | Document |
|---|---|
| A picture without a file name cannot be named or saved without `customFilename` | the names are optional, [MS-OXCMSG] 2.2.2 |
| `presentationObjs` always raises | [MS-OLEDS] 2.3.4 |
| `ole` raises for a linked object, a valid form | [MS-OLEDS] 2.3.3 |
| `objInfo` raises for the full 6 bytes; with 4 bytes the two fields are exchanged | [MS-DOC] 2.9.165: ODTPersist1, cf, optional ODTPersist2 |
| If `CONTENTS` is a DIB without file header ([MS-WMF] 2.2.2.9), the `.bmp` is no bitmap file that a viewer opens | the content of `CONTENTS` is private to the program, [MS-OLEDS] 1.3.1 |
| Pictures are never placed at `\objattph`, although `generateRtf` is documented for it | [MS-OXRTFEX] 2.2.3.4 |

## 7. Own handlers (obs)

`registerHandler(handler: Type[CustomAttachmentHandler]) -> None` and `getHandler(attachment) -> CustomAttachmentHandler`; the first also in `extract_msg.attachments`.

- Not a class: `ValueError(':param handler: must be a class, not an instance of a class.')`. Another class: `ValueError(':param handler: must be a subclass of CustomAttachmentHandler.')`. (Its docstring says `TypeError`.)
- The subclass defines `isCorrectHandler(attachment) -> bool` (static or class method), the properties `name`, `data`, `obj`, and `generateRtf()`. If one is missing, registering works and the use raises the `TypeError` of Python for abstract classes. `__init__(attachment)` is called once; code in it that calls `super().__init__` has the members of section 3.
- Order: the three built-in handlers first, then own ones in the order of registration. The first whose `isCorrectHandler` is true is used, the later ones are not asked. So a built-in one cannot be replaced. Registering twice is accepted. There is no function to remove one.
- When `isCorrectHandler` is called the attachment already has its properties and `clsid`. An exception in it or in `__init__` leaves `openMsg` unchanged, or gives `BrokenAttachment` with ATTACH_BROKEN; no other handler is tried.
- `name` of the handler may contain any character; it is cleaned when saving. `None` or `''` falls back to the attachment's `name`.

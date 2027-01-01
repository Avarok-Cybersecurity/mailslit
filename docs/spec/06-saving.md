# 06: Saving

extract-msg 0.60.2 on CPython 3.12. Which files are written, where, and under which names. Their content is in 07.
Cases: `cases/save-*.json`. "cwd" is the current working directory.

## 1. Entry points

| Call | Writes | Returns |
|---|---|---|
| `message.save(**options)`, all classes of `MessageBase` | a new folder with header, attachments, body | `(SaveType.FOLDER, path of the folder)` |
| `MeetingException.save(**options)` | nothing | `(SaveType.NONE, None)` |
| `MSGFile.save(**options)` (class `IPM`, or `strict=False`) | nothing | raises `NotImplementedError('Saving is not yet supported for the MSGFile class.')` |
| `message.saveAttachments(skipHidden=False, **options)` | the attachments, without a folder of their own | None |
| `message.saveRaw(path)` | the folder `path` (parents are made) with `raw.zip` (07 section 7) | None |
| `message.export(path)`, `exportBytes()` | a new .msg file | see 10 |
| `attachment.save(**options)` | the attachment | section 6 |

`SaveType`: CUSTOM=-1, NONE=0, FILE=1, FILES=2, FOLDER=3, FOLDERS=4. Only NONE, FILE and FOLDER were seen from these classes.
Paths are `str`, absolute (cwd + `customPath` + name, `..` not resolved), or the relative name inside the archive when `zip` is used.
`save` takes keyword arguments only. Unknown options are ignored.

## 2. Options of `message.save`

All are off (or absent) by default. They are handed on to every attachment, also to embedded messages.

| Option | Effect |
|---|---|
| `html`, `rtf`, `json`, `raw`, `pdf` | format of the body file in place of plain text |
| `attachmentsOnly` | no body file, and no error if there is no body |
| `skipAttachments` | no attachments. With `attachmentsOnly` the folder stays empty |
| `saveHeader` | also `header.txt` (07 section 2) |
| `allowFallback` | see section 3 |
| `skipBodyNotFound` | a missing body is no error |
| `preparedHtml`, `charset` | see 07 |
| `wkPath`, `wkOptions`, `wkAllowExternalFiles` | see 07 section 6 |
| `skipHidden` | leaves out attachments with `hidden` true |
| `skipEmbedded` | leaves out embedded messages |
| `extractEmbedded` | embedded messages become `.msg` files |
| `skipNotImplemented` | leaves out web, unsupported and broken attachments instead of raising |
| `customPath` | `str` or `Path`: parent folder, default cwd. Missing folders are made. `''` is cwd; None raises `TypeError` |
| `customFilename`, `useMsgFilename` | name of the folder, section 4 |
| `contentId` | attachments are named by `cid` if they have one |
| `maxNameLength` | section 4 and 5 |
| `overwriteExisting` | attachments overwrite files of the same name. It does not affect the folder |
| `zip` | section 7 |

`noFolders` is only for the command line: here it does nothing. No option has a limit on the length of the whole path.

## 3. Order of work, and the choice of the body

1. Checks; nothing has been written yet:
   - `rtf` without `allowFallback` and no RTF body: `DataNotFoundError('Could not find the rtfBody.')`. This comes before the next check.
   - More than one of the six: `IncompatibleOptionsError('Only one of the following options may be used at a time: json, raw, html, rtf, attachmentsOnly, pdf.')`.
   - The body is looked for (table below).
   - Folder name (section 4).
2. The folder is made. In an archive nothing is written for it.
3. `raw`: only `raw.zip` is written into the folder, no attachments and no header. Done.
4. `header.txt`. If the headers have no `Date` (07): `KeyError("'Date'")`; the empty folder stays.
5. The attachments in their order, embedded messages included.
6. The body file `message.html`, `.rtf`, `.json`, `.pdf` or `.txt`. It is opened before its content is made, so a failure at this point leaves an
   empty file. It never looks for a free name: an attachment called `message.txt` is **overwritten**, in an archive both entries exist.

An error stops the work, and what has been written stays.

| Asked for | Body present means | Message of `DataNotFoundError` if not |
|---|---|---|
| text, `json`, `raw` | `body` is not None | `Plain text body could not be found.` |
| `html` | `htmlBody` (made from RTF or text if needed, 02) | `Could not find the htmlBody.` |
| `rtf` | `rtfBody` | `Could not find the rtfBody.` |
| `pdf` | `htmlBody` | `Count not find the htmlBody to convert to pdf.` (sic) |
| any, with `allowFallback` | the format asked for, else the next of html, rtf, text | `Could not find a valid body using current options.` |

`raw` needs a plain text body although it does not use it. With `skipBodyNotFound` and nothing found, `message.txt` is written with the header block alone
(also for `html`, `rtf`, `pdf`); for `json` it is `message.json` with `"body": null`.
`pdf` without the program: section 6 of 07; the fallback does not help there.
`raw` with `zip`: `IncompatibleOptionsError('The options `raw` and `zip` are incompatible.')`, if a text body exists.

## 4. Name of the folder

First that applies:

1. `customFilename`, if not empty. Any of `\ / : * ? " < > |` in it:
   `ValueError('Invalid character found in customFilename. Must not contain any of the following characters: \/:*?"<>|')`.
   Other types than `str`: `TypeError`. NUL is not removed and makes the creation of the folder fail.
2. `useMsgFilename`: last part of `message.filename` without its last extension (`my.file.msg` gives `my.file`, `.msg` stays `.msg`, `a.` gives `a`), cleaned as below. On
   macOS and Linux a backslash is not a separator: `C:\d\n.msg` gives `Cdn`. Without a name:
   `ValueError(':param useMsgFilename: is only available if you are using an MSG file on the disk or have provided a filename.')`.
3. `message.defaultFolderName`: date, space, subject.
   - Date: `parsedDate` (03) as `YYYY-MM-DD_HHMM`, in the zone in which that attribute gives it; `00-00-00_0000` without a date.
   - Subject: cleaned. `[No subject]` if None or empty.

Cleaning: the nine characters above and NUL are **removed**, nothing is put in their place; then white space at both ends goes. Everything else stays: dots,
tabs, line feeds, control characters, U+202E, reserved Windows names (`CON`).

Then the whole name (date included) is cut to `maxNameLength`, default **40** here, and white space at its ends is removed again.
The number is used as the end of a slice: 0 gives an empty name, -5 drops five characters.

If the path exists, as a folder or a file, ` (2)`, ` (3)`, ... ` (99)` is appended, after the cut. When all are taken:
`OSError('Failed to create directory "PATH". Reason: [Errno 17] File exists: ...')`, the same text for all other reasons. Each `save` makes a new folder.

Consequences for special names: `.` and an empty name refer to the parent, which exists, so the result is a folder **beside** it: `cwd (2)`.
`..` gives `.. (2)`.

## 5. Name of an attachment file

1. `getFilename(**options)` (05 section 2): `customFilename` if not empty, `cid` with `contentId`, the name in the file, `UnknownFilename ?????.bin`.
   `message.save` does not hand `customFilename` on to attachments. A `customFilename` with one of the nine characters raises the `ValueError` above.
2. Cleaning as in section 4. So no name can leave the folder: `../../evil.txt` becomes `....evil.txt`, `C:\a\b.txt` becomes `Cab.txt`, `/etc/x` becomes `etcx`.
   Angle brackets of a content id go too.
3. If longer than `maxNameLength` (default **256**, in characters): the extension (from the last dot on) is kept and the stem is cut to `maxNameLength` minus its
   length. `abcdefghijkl.text` with 10 is `abcde.text`, with 5 `.text`; below that the count for the stem is negative and counts from its end (4: `abcdefghijk.text`).
   A name such as `.abcdefgh` has no extension. Names over the limit of the file system (255 bytes on most) raise `OSError`.
4. Free name: as for folders, the number goes in front of the extension: `a.tar (2).gz`, `n (2)`, `.h (2)`. After 99:
   `FileExistsError('Could not create the specified file because it already exists ("PATH").')`.
   `overwriteExisting` skips this step, so the last of two attachments of the same name wins.
   `exists` is asked of the file system, so case matters where the file system says so.

Names that are only `.` or `..` or nothing after cleaning (`/`, `   `) exist already as folders: `. (2)`, `.. (2)`, ` (2)`. With `overwriteExisting` they raise `IsADirectoryError`.

## 6. `attachment.save(**options)`

`customPath` must exist here (`FileNotFoundError`, no folder is made); None raises `TypeError`. `skipHidden` is not looked at by the attachment itself.

| Class | Result |
|---|---|
| `Attachment` | the file, `(FILE, path)` |
| `EmbeddedMsgAttachment` | `data.save(**options)`: a folder inside, named by the inner message, `(FOLDER, path)`. The options apply inside as well (format, `contentId`, `skipHidden`, ...); `customFilename` given to this call names the inner folder |
| the same, `skipEmbedded` | `(NONE, None)` |
| the same, `extractEmbedded` | the inner message as a `.msg` file (10), `(FILE, path)`. Name: `customFilename` or `name`, rules of section 5. If there is no name: `TypeError("'NoneType' object is not iterable")` |
| `SignedAttachment` | the file, `(FILE, path)`. Name: `customFilename`, else `name`. `contentId`, `skipEmbedded`, `extractEmbedded` have no effect |
| `WebAttachment`, `UnsupportedAttachment`, `BrokenAttachment` | `NotImplementedError('Web attachments cannot be saved.')`, `Unsupported ...`, `Broken ...`; `(NONE, None)` with `skipNotImplemented` |

- `SignedAttachment.saveEmbededMessage(**options)` is the step for an embedded message; on an attachment with `bytes` it raises
  `AttributeError("'bytes' object has no attribute 'save'")`.
- With `message.save(customFilename=...)` only the outer folder gets the name; with `useMsgFilename` embedded messages use the name of the **outer** file too: `fff/fff/`.
- An embedded message without a body fails the whole `save`, unless `skipBodyNotFound` or `attachmentsOnly` is set.
- `MeetingException` inside a message: nothing is written for it; `extractEmbedded` writes it.

`saveAttachments` calls `save` with the options for each attachment that is **not hidden**. With `skipHidden=True` it saves nothing at all (a defect of this version), and without it the hidden ones are left out.
`customFilename` is used for every one: `c`, `c (2)`.

Custom attachments (`CustomAttachment`) are not described.

## 7. `zip`

| Value | Meaning |
|---|---|
| `str` or `Path` | archive at this path, relative to cwd. Opened for appending: made if absent, entries are added if it exists. An existing file that is no archive keeps its bytes in front. Closed afterwards. The parent folder must exist |
| a `zipfile.ZipFile` | used and left open. Closed: `ValueError('Attempt to use ZIP archive that was already closed')`; for reading: `ValueError("write() requires mode 'w', 'x', or 'a'")` |
| `''`, None | not used |
| other objects, `BytesIO` | `AttributeError` |

- `customPath` is then a place inside the archive, without cwd in front. It is normalised as a path (`./p/` is `p`, `a//b` is `a/b`) and otherwise used as given,
  **also `../x` and `/abs`**, which appear in the entry names. Nothing is made for folders.
- Free names are searched in the archive: a folder is taken if an entry lies below it, a file if the entry exists, comparing with case. With a backslash in `customPath` files of the same name are not noticed, and the archive gets two
  equal entries; the same with `overwriteExisting`.
- `.` and `..` do not exist in an archive: attachments with these names are written as entries `.` and `..`, `customFilename='..'` gives `../a.txt`.
  An implementation may refuse these; see `docs/COMPAT.md` for what mailslit does.
- Entries: stored without compression, with the current time, permission 0600, in the order of section 3.
- An error leaves an archive with the entries written so far.

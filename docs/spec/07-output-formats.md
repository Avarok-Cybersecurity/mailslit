# 07: Content of the saved files

extract-msg 0.60.2 on CPython 3.12. Which file is written when: 06. Cases: `cases/format-*.json`.
Files are written as the bytes of the methods named here; nothing is added. The methods ignore keyword arguments they do not know.

## 1. Header lines

`message.headerFormatProperties` gives the lines in order: a `dict` of groups, each group a `dict` from name to value.

| Group (key) | Lines for `Message`, `MessageSigned` |
|---|---|
| `-basic info-` | `From` = `sender`, `Sent`, `To` = `to`, `Cc` = `cc`, `Bcc` = `bcc`, `Subject` = `subject` |
| `-importance-` | `Importance` = `importanceString` (`High` or `Low`) |

Other classes: 08. `Sent` is `date` formatted with `message.datetimeFormat`, default `%a, %d %b %Y %H:%M:%S %z`; None if `date` is None. `date` is used, not
`parsedDate`, so an unsent message with a transport `Date` has no such line. The null date has no zone and ends in a space. Dates without time use `message.dateFormat`, default `%d %B, %Y`.
Both formats are options of `openMsg`.

A value is None, a `str`, or a tuple `(str or None, bool)`. None and `''` leave the line out; a tuple with True prints an empty value for None.
Groups without a line disappear. If no line at all is left, every injection and `getSaveBody` raise `IndexError('list index out of range')`.

`getInjectableHeader(prefix, joinStr, suffix, formatter)` builds all forms below:
`prefix` + lines + `suffix`. Lines are `formatter(name, value)`, with one `joinStr` between lines of a group and two between groups.

## 2. `message.txt` and `header.txt`

`getSaveBody()`, UTF-8 without a mark at the start:

```
From: Ann <ann@x.org>
Sent: Tue, 02 Jan 2024 04:04:05 +0100
Subject: Hello

Importance: High
-----------------

body as it is
```

`name: value` lines, an empty line between groups, 17 hyphens, an empty line, then `body` unchanged (nothing if None). The line end of the added lines is `message.crlf`: `\r\n` if `\r\n` occurs anywhere in `body`,
else `\n`. Values are not changed, line breaks in a subject included.

`header.txt`: the transport headers as stored (`headerText`), in UTF-8, if there are any. Otherwise the lines `From`, `To`, `Cc`, `Bcc`, `Subject`, `Date`,
`Message-ID` with `\n`, empty where nothing is known. Without a `Date` the second form raises `KeyError("'Date'")`.

## 3. `message.html`

`getSaveHtmlBody(preparedHtml=False, charset='utf-8')`. `b''` if `htmlBody` is None or empty.

Injected block, `htmlInjectableHeader` (a `str`, no line breaks):

```
<div id="injectedHeader"><div><p class="MsoNormal"><b>Subject:</b>&nbsp;Hello<br/><b>...<o:p></o:p></p></div></div>
```

Line: `<b>NAME:</b>&nbsp;VALUE`, joined by `<br/>`. In the value `& < > "` become `&amp; &lt; &gt; &quot;`, each of `\r\n` and `\n` becomes `<br/>`, and every character over U+007F becomes a decimal reference (`&#233;`,
`&#128512;`). Other control characters stay.

Steps for the plain form (`injectHtmlHeader()` does the same but raises
`AttributeError('Cannot inject the HTML header without an HTML body attribute.')` if there is no body):

1. Completing. Tags are matched in **lower case only**. If there is no `<html ...>` tag outside comments: when there is no `<body ...>` tag in any case, the text is put between `<body>` and `</body>`; then it is put between `<html>` and `</html>`.
   With a `<html>` tag in any case nothing is added.
2. The block is put after the first match of `<body` + anything but `>` + `>`, lower case, also inside a comment. If there is none (`<BODY>`, no body tag), the HTML is written without a header, with no error.

The bytes of the body are not decoded, and `charset` has no effect. Examples:

| `htmlBody` | Output, H is the block |
|---|---|
| `hi` | `<html><body>Hhi</body></html>` |
| `<body>x` | `<html><body>Hx</html>` |
| `x</html>` | `<html><body>Hx</html></body></html>` |
| `<BODY>x` | `<html><BODY>x</html>` |
| `<html>hi</html>`, `<HTML><BODY>hi` | unchanged |
| `<body a=">">x` | `<html><body a=">H">x</html>` |

### Prepared form

`preparedHtml=True` gives UTF-8 from an HTML parser. The target uses Beautiful Soup 4 (MIT) with the parser of the Python standard library (`html.parser`), so the exact text follows from those two; the cases fix the common part.

1. `htmlBodyPrepared`: parse `htmlBody`, replace images, serialise.
   - Encoding of the input: byte order mark, else the encoding declared in the HTML (`<meta charset>`, `<meta ... content="...charset=">`, XML declaration), else UTF-8, else windows-1252. A declared encoding that does not fit the bytes is passed over.
   - `<img src="cid:ID">`: attachment with exactly that `cid` (case matters, no decoding of `%40`, no trimming of `<>`), the first if there are several, and only if its `data` is `bytes`. `src` becomes `data:TYPE;base64,DATA`. `cid:` itself is matched in lower case. Other
     tags and attributes are left alone; images without a match also.
   - TYPE is `mimetype` as it stands, if not empty. Otherwise it comes from the ending of the file name, any case: png, gif, bmp `image/...`; jpg, jpeg `image/jpeg`; svg `image/svg+xml`; tif, tiff `image/tif`. Other endings (also webp, ico):
     `MimetypeFailureError('Could not get the mimetype to use for htmlBodyPrepared.')`. This is raised only for an image that is used. The content is not looked at.
   - Serialising: tag and attribute names in lower case; attributes in alphabetical order, in double quotes (single quotes if the value has a double quote and no single one), `disabled=""`; empty elements as `<br/>`; open elements are closed;
     references become characters, only `& < >` are written as references, in attributes too; comments, `script` and `style` stay; an encoding named in a `meta` tag becomes `utf-8`; a line feed follows a doctype; white space only text at the end that has a line feed becomes one line feed.
2. The block is injected as above (now `<body>` is always lower case). If step 1 gives nothing, for example for `</body>`: `AttributeError('Cannot find a prepared HTML body to inject into.')`.
3. If `charset` is not empty and no `<meta http-equiv="Content-Type">` exists: the result is parsed again, and `<meta content="text/html; charset=CHARSET" http-equiv="Content-Type"/>` becomes the first child of `<head>`, which is made in `<html>` if absent. The text of CHARSET is not checked and does not change the encoding, which is always UTF-8.
   References in the block become characters in this pass (`&nbsp;` is U+00A0, `&quot;` a quote).
   **Defect:** this second parse takes the encoding found in step 1, although the text is UTF-8 by now. HTML stored in windows-1252 or declared as such therefore ends up doubly encoded (`é` becomes `Ã©`). With `charset=''` the result is right. An implementation does better to decode as UTF-8.

`injectHtmlHeader(prepared=True)` is steps 1 and 2.

## 4. `message.rtf`

`getSaveRtfBody()` and `injectRtfHeader()` give the same. No RTF body, or an empty one: `AttributeError('Cannot inject the RTF header without an RTF body attribute.')`.

Two blocks (`bytes`). `rtfPlainInjectableHeader`, for plain RTF and `\fromtext`:

```
{{\b From: \b0 Ann <a@x>}\line{\b Subject: \b0 Hello}\line\line{\b Importance: \b0 High}\par\par}
```

`rtfEncapInjectableHeader`, for RTF with `\fromhtml`, is one line; here it is broken for reading, between the parts nothing is added. `_` marks a space at the end:

```
\htmlrtf {\htmlrtf0 {\*\htmltag96 <div>}{\*\htmltag96 <div>}{\*\htmltag64 <p class=MsoNormal>}
  LINE: \htmlrtf {\b\htmlrtf0{\*\htmltag84 <b>}NAME: {\*\htmltag92 </b>}\htmlrtf \b0\htmlrtf0 VALUE\htmlrtf }\htmlrtf0
  JOIN: {\*\htmltag116 <br />}\htmlrtf \line\htmlrtf0_
{\*\htmltag244 <o:p>}{\*\htmlrag252 </o:p>}\htmlrtf \par\par\htmlrtf0 {\*\htmltag72 </p>}{\*\htmltag104 </div>}{\*\htmltag104 </div>}\htmlrtf }\htmlrtf0_
```

(`htmlrag252` is written so.) Values in both: `\ { }` get a backslash; characters under U+0020 and from U+0080 to U+00FF become `\'XX`, upper case; over U+00FF `\uN?` for each UTF-16 unit, N signed 16 bits. Others stay.
In the second block also `<` is `{\*\htmltag84 &lt;}\htmlrtf <\htmlrtf0_` and `>` is `{\*\htmltag84 &gt;}\htmlrtf >\htmlrtf0` without a space, so that a letter after `>` runs into the control word (a defect); `&` stays.

Where the block goes:

**A.** The first match of `{\*\htmltag` + digits (also none) + at most one space + `<body` + anything but `>` + `>}`, in lower case. The block for HTML follows it. The rest of the file is not changed or checked. This needs the word `\fromhtml` (with any number) in the RTF.

**B.** Otherwise the RTF is split into tokens and written again:
- It must begin with `{\rtf1`: `TypeError('Data does not start with "{\rtf1".')`. `{\rtf1` alone: `ValueError('RTF documents cannot be less than 3 tokens.')`.
  Uneven braces: `ValueError('Number of group opens did not match number of group closes.')`; `\*` not followed by a backslash: `ValueError("Bad custom destination (expected a backslash, got b' ').")`; bad hex:
  `ValueError("Hex data was not hexidecimal (got b'zz').")`.
- Every control word is followed by exactly one space, also before `\`, `{` and `}`; CR and LF between tokens are dropped; control symbols (`\'e9`, `\~`, `\{`) and text stay. Text after the last brace stays. So the block too is written with `\par \par }`.
  Data of `\bin` is not handled correctly and is not covered by cases.
- The block goes behind the last of the leading tokens that belong to the header of the document: the words `rtf1`, `ansi`, `mac`, `pc`, `pca`, `ansicpg`, `fbidis`, `fromtext`, `fromhtml`, `deff`, `adeff`, `deflang`, `deflangfe`, `adeflang`, `stshfdbch`, `stshfloch`, `stshfhich`, `stshfbi`;
  the groups `{\fonttbl`, `{\colortbl`, `{\stylesheet`, and every group that begins with `{\*`. The first other token ends the search: `{\info`, `{\listtable` without `\*`, `\uc1`, `\viewkind4`, `\pard`, text.

In B `\fromhtml` also selects the HTML block. The source of a body tag in capitals or with text around it in the same group thus gets the block before its first text.
`RuntimeError` is documented for the case that all ways fail; it was not seen.

## 5. `message.json`

`getJson()` returns `str`; the file is its UTF-8 form with `attachments` added. One line, `", "` and `": "` as separators, everything over U+007E and controls as `\uXXXX`
(the output of `json.dumps` without options). Keys of a message, in order: `from`, `to`, `cc`, `bcc`, `subject`, `date` (text as in `Sent`), `body`. Absent is `null`, empty stays `""`. Other classes: 08.

In the file `attachments` follows: the paths as returned by each `save` (absolute, or the names inside the archive), a folder for embedded messages. Left out attachments do not appear. With `skipAttachments` the key is absent.

## 6. `message.pdf`

`getSavePdfBody(wkPath=None, wkOptions=None, wkAllowExternalFiles=False, **kwargs)` starts the program `wkhtmltopdf` and returns what it writes to its standard output.

| Situation | Result |
|---|---|
| no `wkPath`, no `wkhtmltopdf` on `PATH` | `ExecutableNotFound('Could not find wkhtmltopdf.')` |
| `wkPath` is no file (`PATH` is not searched for it) | `ExecutableNotFound('Path provided was not a valid executable (not a file).')` |
| `wkPath` not executable | `ExecutableNotFound('Path provided was not a valid executable (execution bit not set).')` |
| `wkOptions` with other items than `str` or `bytes` | `TypeError(':param wkOptions: must be an iterable of strings and bytes.')`. A single `str` is taken as its characters |
| exit code not 0 | `WKError` with the standard error output as text |

The program is looked for before the body; without an HTML body it gets an empty input. Arguments: those of `wkOptions`, then `--disable-local-file-access --disable-javascript - -`. Input: the output of `getSaveHtmlBody(**kwargs)` (so `cid:` images appear only with `preparedHtml=True`), parsed and written as in section 3,
without `script`, `iframe` and `meta` refresh elements, and, unless `wkAllowExternalFiles` is set, with the remote addresses emptied: `src`, `srcset`, `background`, `poster`, `data`, `href` except on `a`, and `url(...)` in styles. `data:`, `cid:`, `file:` and relative addresses stay.

## 7. `raw.zip`

Every stream of the message, in the order of its full path as text. Name of a member: path, then ` - ` and a description if the last part is a known property, then `/contents.txt` for 001F and 001E, otherwise `/contents.bin`:
`__substg1.0_0037001F - Subject/contents.txt`. The bytes are as stored (UTF-16 for 001F). Deflated; time stamps 1980-01-01 00:00; permission 0600. So equal messages give equal members.
The 99 known properties and their descriptions are in case `format-raw-001`; they are tied to the type (`0037001E` has none).
`saveRaw` on an embedded message writes the names, without the outer prefix being removed, and **empty** contents (a defect).

## 8. `asEmailMessage()` and `dump()`

`dump()` prints: class name, `Subject: ...`, `Date: ...` (only if `date` is not None; text as in `Sent`), `Body:`, and `body`, each on a line. None is printed as `None`.

`asEmailMessage()` returns an `email.message.EmailMessage`. Headers:
- with transport headers: those, except `Content-Type`; `To`, `Cc`, `Bcc` come at the end;
- otherwise `Date` (if known), `From`, `Message-Id`, `Authentication-Results`, `To`, `Cc`, `Bcc`; empty where unknown. There is no `Subject` (a defect).

Body, always with all three levels: `multipart/mixed` > `multipart/related` > `multipart/alternative` > text as `text/plain` and `htmlBodyPrepared` as `text/html` (UTF-8, quoted-printable; a part is left out if its body is None).
In `multipart/related` the attachments follow: type from `mimetype`, else `application/octet-stream`; base64; `Content-ID` with the `cid`; disposition `attachment`, or `inline` if hidden; name from `getFilename()`. An embedded message is put in as the same structure, directly.
Attachments whose `data` raises or is None (web, broken) are left out; for other types of data `ConversionError` is documented.

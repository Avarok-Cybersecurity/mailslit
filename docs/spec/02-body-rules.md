# 02: Bodies

Cases: `cases/msg-bodies.json`, `cases/msg-signed.json`. Tags are property id + type in hex.

## 1. Sources

| Name below | Stream | Type given to the caller |
|---|---|---|
| PLAIN | `__substg1.0_1000` + `001F` or `001E` | `str` |
| RTF | `__substg1.0_10090102`, decompressed | `bytes` |
| HTML | `__substg1.0_10130102` | `bytes` |

HTML stored as a string (`1013001F`, `1013001E`) is not read at all: `htmlBody` behaves as if it were absent.
String streams are read only with the type of the file (section 6): a `1000001F` in an 8-bit file is absent.

`detectedBodies` is the flag enum `BodyTypes` (PLAIN=1, RTF=2, HTML=4; 0 when none). It says which streams exist.
An empty stream counts as existing.

## 2. `body` (`str` or None)

1. PLAIN if the stream exists, also when it is empty (`''`).
2. Otherwise, if the RTF is `\fromtext`, its text decoded as strict UTF-8.
3. Otherwise None. It is **not** made from HTML or from `\fromhtml1` RTF.

The text is unchanged: CR LF, lone CR or LF, trailing NULs and spaces stay. `rtf` with `\par` gives LF.

## 3. `htmlBody` (`bytes` or None)

1. HTML if the stream exists. The bytes are unchanged: no decoding, trailing NULs stay, an empty stream gives `b''`
   and stops here.
2. Otherwise, if the RTF is `\fromhtml1`, the `html` of `04-rtf-html.md`: UTF-8 bytes, LF, `&nbsp;`.
3. Otherwise made from `body` if that is a non-empty string (so also from `\fromtext` RTF):
   - escape `&` to `&amp;`, `<` to `&lt;`, `>` to `&gt;`, `"` to `&quot;`, `'` to `&#x27;`;
   - remove every CR, replace every LF by `<br />`;
   - put it between `<html><body>` and `</body></html>`;
   - encode as ASCII, every other character as a decimal reference (`&#233;`, `&#128513;`).
4. Otherwise None (also for `body == ''`).

| `body` | `htmlBody` |
|---|---|
| `a` | `<html><body>a</body></html>` |
| `l1` CR LF `l2` LF `l3` CR `<b> & "q" 's` TAB `é 😁` CR LF CR LF `end` | `<html><body>l1<br />l2<br />l3&lt;b&gt; &amp; &quot;q&quot; &#x27;s` TAB `&#233; &#128513;<br /><br />end</body></html>` |
| ` a  b ` | `<html><body> a  b </body></html>` |
| CR LF CR LF | `<html><body><br /><br /></body></html>` |
| `a` NUL | `<html><body>a` NUL `</body></html>` |
| `http://x.org/a?b=1&c=2` | `<html><body>http://x.org/a?b=1&amp;c=2</body></html>` (no link) |

A lone CR disappears, so the words around it join. NUL and other control characters pass through.

`htmlBodyPrepared` (bytes or None) is `htmlBody` after an HTML parser pass that replaces `cid:` images by `data:`
URIs. It depends on the serialiser of Beautiful Soup and is not part of the equality gate.

Same rules for Post, Contact, Task, StickyNote, Journal, AppointmentMeeting and the meeting classes.

## 4. `rtfBody` (`bytes` or None) and `compressedRtf`

`compressedRtf` is the raw stream or None. `rtfBody` is its content per [MS-OXRTFCP], not trimmed, and is given
for any RTF, encapsulated or not.

| Stream | `rtfBody` |
|---|---|
| absent, or 0 bytes | None (`compressedRtf` is `b''` in the second case) |
| under 16 bytes | `Exception('Data must be at least 16 bytes long')` |
| COMPTYPE neither `LZFu` nor `MELA` | `Exception('Unknown type of RTF compression!')` |
| `LZFu`, CRC differs | `Exception('CRC is invalid! The file is corrupt!')` |
| `MELA`, CRC field not 0 | `Exception('CRC is invalid! Must be 0x00000000!')` |

These are plain `Exception` objects. They are raised on access of `rtfBody` and of everything that needs the RTF
(`htmlBody` without HTML, `body` without PLAIN), and no `errorBehavior` value tried here was seen to stop them.
Details:
- COMPSIZE limits the data read: larger than the stream is accepted, smaller cuts the data, which then fails
  the CRC. Bytes after COMPSIZE are ignored.
- RAWSIZE is ignored for `LZFu` (10 and 9999 gave the full content); for `MELA` the content is cut to RAWSIZE.
- The end mark is not needed: decoding stops at the end of the data.

## 5. De-encapsulation errors

See `04-rtf-html.md` section 8. By default they are raised by `htmlBody` when there is no HTML stream, and by `body`
when there is no PLAIN stream. A message with PLAIN and RTF without a font table therefore has a `body` and a raising
`htmlBody`. With `ErrorBehavior.RTFDE` (or `SUPPRESS_ALL`) the next source is used.
`\fromtext` text that is not valid UTF-8 raises `UnicodeDecodeError` from `body`; no flag stops it.

Option `deencapsulationFunc`: called as `f(rtfBody, DeencapType.PLAIN)` for `body` and `f(rtfBody, DeencapType.HTML)`
for `htmlBody` in place of the built-in step, and must return `str`, `bytes` or None.

## 6. Text encoding of the file

`areStringsUnicode` (bool) and `stringEncoding` (str):

1. `340D0003` (PidTagStoreSupportMask) present: Unicode if bit 0x00040000 is set.
2. Absent: Unicode if any stream anywhere in the file (recipients, attachments and embedded messages too) has a
   name ending in `001F`; `101F` does not count. Otherwise 8-bit.
3. Unicode: `stringEncoding` is `'utf-16-le'` and only `001F` / `101F` streams are read as strings.
4. Not Unicode: only `001E` / `101E` are read. The encoding is:
   a. from `3FFD0003` (PidTagMessageCodepage), by the table below;
   b. if that is absent, `'iso-8859-15'`. Not cp1252: byte 0x80 is U+0080 and 0xA4 is the euro sign.
5. Option `overrideEncoding` replaces the encoding in both cases; `areStringsUnicode` does not change.

`3FDE0003` (PidTagInternetCodepage), `3FF10003` (locale) and the code page in the HTML or RTF have no influence on
strings. None of them, nor `3FFD0003`, has influence on `htmlBody` from HTML or RTF, which are never re-encoded.

Decoding is strict, with Python's codec of that name. A bad byte raises `UnicodeDecodeError` when the attribute is read
(for strings needed while opening, from `openMsg`). UTF-16 data with an odd length or an unpaired surrogate raises
too. A byte order mark stays in the text (U+FEFF). One NUL at the end is not removed.

An embedded message has its own encoding, found the same way from its own properties.

| Code page | `stringEncoding` |
|---|---|
| 37, 500, 1026, 20273, 20424 | `IBM037`, `IBM500`, `IBM1026`, `IBM273`, `IBM424` |
| 437, 855, 860, 863, 864, 865 | `IBM437`, `IBM855`, `IBM860`, `IBM863`, `IBM864`, `IBM865` |
| 708 | `ASMO-708` |
| 737, 858, 862, 866, 870, 875, 1047, 1140-1147, 1149 | `cp` + number |
| 775, 850, 852, 857, 861, 869 | `ibm` + number |
| 874, 950, 1250-1258 | `windows-` + number |
| 932 | `shift_jis` |
| 936 | `gb2312` |
| 949 | `ks_c_5601-1987` |
| 1200, 1201, 12000, 12001 | `utf-16-le`, `utf-16-be`, `utf-32`, `utf-32BE` |
| 1361 | `Johab` |
| 10000, 10001, 10003, 10006, 10007 | `macintosh`, `x-mac-japanese`, `x-mac-korean`, `x-mac-greek`, `x-mac-cyrillic` |
| 10029, 10079, 10081 | `x-mac-ce`, `x-mac-icelandic`, `x-mac-turkish` |
| 20127 | `us-ascii` |
| 20277, 20278, 20280, 20284, 20285, 20297, 20290, 20420, 20833, 20838, 20871, 21025 | `cp277`, `cp278`, `cp280`, `cp284`, `cp285`, `cp297`, `cp290`, `cp420`, `cp833`, `cp838`, `cp871`, `cp1025` |
| 20866, 21866 | `koi8-r`, `koi8-u` |
| 20932, 51932 | `EUC-JP`, `euc-jp` |
| 28591-28599, 28603, 28605 | `iso-8859-1` to `-9`, `-13`, `-15` |
| 50220, 50222; 50221; 50225 | `iso-2022-jp`; `csISO2022JP`; `iso-2022-kr` |
| 51936, 51949, 52936, 54936 | `EUC-CN`, `euc-kr`, `hz-gb-2312`, `GB18030` |
| 65000, 65001 | `utf-7`, `utf-8` |

Note 932 and 936: the strict `shift_jis` and `gb2312` codecs reject vendor characters that cp932 and gbk have (byte 0x81
as a lead byte in code page 936 raises).

Other values, all raised by `openMsg` because the message class must be decoded:
- 709, 710, 21027, 50229, 50930, 50931, 50933, 50935, 50936, 50937, 50939, 51950:
  `UnsupportedEncodingError('Code page N is unsupported.')`.
- 720, 10002, 10004, 10005, 10008, 10010, 10017, 10021, 10082, 20000-20005, 20105-20108, 20261, 20269, 20423,
  20880, 20905, 20924, 20936, 20949, 29001, 38598, 50227, 57002-57011: `LookupError('unknown encoding: ...')`.
- 1148: decodes with a codec that did not give back text written in cp500, cp037 or cp1148; not examined further.
- Any other value, 0 included: `UnknownCodepageError('Unknown code page N.')`.

## 7. Signed messages (`MessageSigned`)

The one regular attachment holds a MIME entity; it is parsed, whatever its `370E` says.
- `signedBody`: text of the **last** `text/plain` part that is not an attachment, decoded with its charset
  (bad bytes become U+FFFD), or None.
- `signedHtmlBody`: bytes of the last `text/html` part, as UTF-8, or `b''` when there is none.
- `body`: PLAIN, else `signedBody`, else `\fromtext` RTF, else None.
- `htmlBody`, first that applies: HTML stream; `signedHtmlBody` if not empty; `\fromhtml1` RTF; if an RTF stream exists,
  None; made from `body`.
- HTML made from `body` differs from section 3: it ends with `</body></head>` (sic) and is encoded as
  UTF-8, without numeric references: `<html><body>hé<br />b</body></head>`.

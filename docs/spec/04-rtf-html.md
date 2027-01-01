# 04: RTF to HTML / text de-encapsulation

Observed behaviour of RTFDE 0.1.2.2, called directly and through extract-msg 0.60.2. Every rule here was
checked with an independent throw-away model: it reproduces 1,040 of the 1,047 inputs used to write this
file (the seven others are listed in "Oddities") and all 24 real bodies tried. Inputs and outputs are in
`cases/rtf-*.json`; the group name in brackets is the prefix of the case ids.

## 1. Interface

`DeEncapsulator(raw_rtf: bytes)`, then `.deencapsulate()` (returns None), then:

| Attribute | HTML input | Text input |
|---|---|---|
| `content_type` | `'html'` | `'text'` |
| `html` | bytes | attribute missing |
| `text` | attribute missing | bytes |
| `content` | bytes | same as `text` |

`html` equals `content` except that in `html` every U+00A0 (bytes C2 A0) is replaced by `&nbsp;`, however it
was written: `\~`, `\'a0`, `\u160?`, or raw UTF-8 bytes. `text` and `content` keep C2 A0.
`extract_msg.Message.deencapsulatedRtf` is this object or None. The message uses `html` and `text`.

Before the call extract-msg cuts the RTF after its last `}`. With no `}` at all it raises
`RTFDE.exceptions.MalformedRtf('Invalid RTF data received.')`. Empty RTF gives None.

## 2. Output form

- UTF-8 bytes. No declaration is added, none is changed (a `charset=` in the markup stays as it was).
- Raw bytes 0x80-0xFF in the RTF are copied to the output as they are, with no decoding. The output is then
  possibly not valid UTF-8.
- A line break is a single LF. [MS-OXRTFEX] 2.1.3.1.4.2 says CRLF; the target writes `\n`.
- Nothing is HTML-escaped: `&`, `<`, `>`, `"` pass unchanged inside and outside HTMLTAG groups.
- Text inside HTMLTAG groups and text outside them follow the same conversion rules.

## 3. Conversion table (`A<word> B`, groups control-words, lex)

| RTF | Output | RTF | Output |
|---|---|---|---|
| `\par`, `\line` | LF | `\tab` | U+0009 |
| `\{` `\}` `\\` | `{` `}` `\` | `\lquote` `\rquote` | U+2018 U+2019 |
| `\ldblquote` `\rdblquote` | U+201C U+201D | `\bullet` | U+2022 |
| `\endash` `\emdash` | U+2013 U+2014 | `\~` | U+00A0 (`&nbsp;` in `html`) |
| `\_` | U+00AD | `\-` | U+2027 (not U+00AD) |
| `\'hh` | the byte, decoded (section 6) | `\uN` | the character (section 5) |
| `\:` `\|` `\*` | nothing | any other word | nothing |

The characters are written as UTF-8, not as entities such as `&lsquo;`, which the specification shows.
Words with no output include `\page \sect \cell \row \column \softline \emspace \enspace \qmspace \zwj
\zwnj \ltrmark \rtlmark`.

A word from the table with a number has no output: `\par1 \line1 \tab1 \lquote1 \bullet2` give nothing.
Words are case sensitive: `\Par`, `\LINE` give nothing.

Syntax:
- One space after a control word is its delimiter and is dropped; further spaces are text. Not true for
  `\uN` (section 5). Symbols (`\~ \_ \{ \'hh` ...) have no delimiter: a space after them is text.
- CR and LF are removed everywhere. They do not act as a delimiter: `\b` CR LF space `c` gives ` c`.
- A raw tab is text. NUL and other control bytes are text.
- A backslash before anything not in the table stays in the text with the next character: `\;b` gives `\;b`,
  `\ b` gives `\ b`, `\1b` gives `\1b`, `\+b` gives `\+b`. Backslash before CR or LF gives a lone backslash
  (the RTF specification says `\par`).
- `\'` accepts upper and lower case digits. Without two hex digits it stays text: `\'zz` gives `\'zz`.
- `\binN` skips N bytes.

## 4. Groups

- `{\*\word ...}` is dropped with everything in it, unless the word is `htmltag`. `\mhtmltag`, `\htmlbase`,
  `\generator`, `\fldinst`, `\pntext` after `\*` are all dropped.
- `{\fonttbl ...}` and `{\colortbl ...}` are dropped.
- Every other destination without `\*` is NOT known as a destination: its text is output. `{\info{\title T}}`
  gives `T`, `{\pntext x\tab}` gives `x` TAB, `{\stylesheet{\s0 Normal;}}` gives `Normal;`, `{\pict 0102}`
  gives `0102`; the same for `\header \footer \footnote \object \xe \tc`.
- `{\htmltag64 <p>}` without `\*`, and `\htmltag64 <p>` with no group, output the content.
- Groups nested in an HTMLTAG group are processed as usual (`{\*\htmltag64 a{b}c}` gives `abc`).
- The number of `\htmltag` is not used: none, 0, or any value give the same output. No CRLF, tag or
  attribute is derived from it.
- `\v` and `\deleted` text is output.
- `{\* \foo x}` and `{\*x}` are not ignorable: the output is ` x` and `x`. `{\*}` raises (section 8).

### HTMLRTF
- `\htmlrtf`, `\htmlrtf1`, `\htmlrtf2` (any number but 0) suppress output; `\htmlrtf0` ends it.
- The state belongs to the group: `}` restores the state that was in force at the matching `{`.
  `a{\htmlrtf b}c` gives `ac`; `a\htmlrtf{b\htmlrtf0}c` gives `a`.
- It is not counted: two `\htmlrtf` need one `\htmlrtf0`.
- It also suppresses HTMLTAG groups, and works inside them: `{\*\htmltag64 \htmlrtf<b>\htmlrtf0<i>}` gives `<i>`.
- In suppressed parts `\f`, `\uc`, `\u` and skipping still have their effect.

## 5. `\uN` and `\ucN` (groups uc, skip, uc-whitespace, adjacent-u, surrogate)

- N is decimal. Negative: 65536 is added. 65536 and above is taken as a code point (`\u128513?`).
  Outside 0..0x10FFFF: `ValueError('chr() arg not in range(0x110000)')`.
- After `\uN` the next C characters are skipped; C is the `\ucN` in force.
- C is 1 at the start of **every group**: `\uc2{\u233 wxyz}` skips only `w`. The value is not inherited from
  the parent group (the RTF specification says it is). `}` restores the value of the outer group.
- A pending count belongs to its group too: `{\uc2\u233 x}bcd` gives `é bcd` without the space. Skipping that
  is unfinished when a child group opens goes on after it closes: `\u233{x}bc` gives `éxc`.
- Counts add up: `\uc2\u233 \u234 wxyz` skips four characters.
- Counting units: one raw byte of text (also of raw UTF-8), one `\'hh`, one of `\{ \} \\`.
  Control words, `\~`, `\_`, `\-`, `\:`, `\*`, `\|`, CR and LF are not counted and not skipped; they keep
  their output: `\u233\par bc` gives `é` LF `c`.
- Negative C counts as 0.

**Spaces while skipping.** The space after `\uN` is not consumed as a delimiter; it belongs to the text. Then,
while the pending count is above 0, a text run is read like this:
1. At the start of a run, and after each space that was kept, a space is deleted and not counted.
2. Any other space is kept and not counted.
3. A raw tab is kept and not counted, and ends the state of rule 1.
4. Any other character is deleted and counted.

A run ends at a control word, symbol, `\'hh` or brace. When the count reaches 0, the rest is copied unchanged.

| after `\uc1\u33` | out | after `\uc2\u33` | out | after `\uc0\u33` | out |
|---|---|---|---|---|---|
| ` a b cd` | `! b cd` | ` a b cd` | `!  cd` | ` a b` | `! a b` |
| `   a b cd` | `! b cd` | ` a  b cd` | `!  cd` | `bc` | `!bc` |
| ` a  b cd` | `!  b cd` | ` ab  ` | `!  ` | | |

So with `\uc0`, `\u72 \u101 ` gives `H e ` (Word writes this form and means `He`).

**Surrogates.** A `\uN` in D800..DBFF is joined with the next `\uN` of the same group if that is in
DC00..DFFF. Text, words and child groups between the two do not matter; the character appears at the place of
the first: `\u-10179?abc\u-8703?x` gives U+1F601 `abcx`. Two HTMLTAG groups with one half each do not join.
An unpaired half raises `UnicodeEncodeError`, also in suppressed and dropped parts.

**Adjacent `\u`.** `\uN\uM` with nothing between the digits and the next backslash raises
`ValueError("invalid literal for int() with base 10: b'233\\\\u234'")`. A space, a character, CR LF, a brace
or another word between them avoids it. Seen with `\uc0` and with `\uc1`.

## 6. `\'hh` and code pages (groups fonts, fcharset, fonttbl-shapes, deff, dbcs)

Consecutive `\'hh` (CR and LF between them allowed) are collected and decoded together, strictly, with the
encoding of the current font. `\'82` followed by a space, a word, a brace or a raw letter is a run of its own,
so a double-byte character written as `\'83A` fails.

- Current font: the last `\fN` in the group, inherited by child groups, restored by `}`; before any `\fN`,
  the font of `\deffN`. `\plain` and `\pard` do not reset it. `\f`, `\f-1`, `\afN`, `\langN` have no effect.
- `\ansicpgN` is **not** used for decoding. It is only validated (section 7). Neither are `\mac \pc \pca`.
- The encoding comes from the font's entry in the font table:

| `\fcharset` | encoding | `\fcharset` | encoding | `\fcharset` | encoding |
|---|---|---|---|---|---|
| 128 | cp932 | 162 | cp1254 | 186 | cp1257 |
| 129 | cp949 | | | 204 | cp1251 |
| 134 | gbk (cp936) | 177 | cp1255 | 222 | cp874 |
| 136 | cp950 | 178 | cp1256 | 238 | cp1250 |
| 161 | cp1253 | | | none, all others tried | cp1252 |

  163 (Vietnamese) is among "all others": byte D2 gives U+00D2, not the cp1258 character. The others tried: 0, 1, 2, 77-81, 83-89, 130, 163, 179-181, 254, 255, 7, 999.
- `\cpgN` in the entry is used when there is no `\fcharset` or it is 1 (1251, 932, 65001 tried); an unknown
  N gives cp1252. With another `\fcharset`, `\cpg` is ignored.
- An entry must be a group of its own that begins with `\fN` and no space, and has another control word after
  it: `{\f0\fswiss Arial;}`. These are not registered: `{\f0 Arial;}`, `{\f0 \fswiss A;}`,
  `{\fcharset204\f0 A;}`, entries without braces. Font numbers are compared as text (`\f01` is not `\f1`).
- The last of two entries with one number wins. Of two font tables the first is used.
- A `\'hh` in a font that is not registered raises `KeyError`. So does `\'hh` before any `\fN` when `\deff`
  is missing, has no number, or is followed by a space (`\deff0 {\fonttbl`). Text without `\'hh` is not affected.
- Strict decoding: a byte with no character raises `UnicodeDecodeError` (0x81 0x8D 0x8F 0x90 0x9D in cp1252),
  also in dropped and suppressed parts and in the font table, but not when it is skipped by `\uc`.

## 7. Checks before conversion (groups header, count, nonrtf, trail)

In this order, seen from which error wins:
1. Empty input: `MalformedRtf('Data passed as raw RTF file is an empty string.')`.
2. Braces must balance, the first byte must be `{` and the last `}`. CR, LF and NUL may stand before/after
   (NUL only after). Otherwise `MalformedEncapsulatedRtf('Malformed encapsulated RTF discovered:')`.
3. A `{\fonttbl` group must be a direct child of the outer group, at any place. Otherwise
   `ValueError('No font table found in tree')`. This comes before the next checks, so ordinary RTF without a
   font table raises it instead of "not encapsulated".
4. `{\rtf1` with no space after it: `MalformedRtf('RTF stream does not start with {\\rtf1')`.
5. `\ansi`, `\mac`, `\pc` or `\pca` with no space and no number among the first tokens:
   `MalformedRtf('RTF stream does not include charset control word.')`.
6. `\ansicpgN` must name a code page known to the library:
   ``MalformedRtf("Unsupported unicode codepage number `b'\\ansicpg99999'` found in the header")`` (the value is
   the Python repr of the token). Unknown: no number, 0, 42, 819, 28600, 28604, 28606, 99999, negative.
   Known: the code pages of Microsoft's identifier list (those in `02-body-rules.md` and 709, 710, 720, 21027,
   the 50xxx, 51950, 57002-57011 and x-mac ones, which have no usable codec).
7. Exactly one of `\fromhtml1` and `\fromtext` within the first ten control words of the file, counting
   `\rtf1`. None: `NotEncapsulatedRtf('FROMHTML/TEXT control word not found.')`. Both:
   `MalformedEncapsulatedRtf('RTF file looks like is was supposed to be encapsulated HTML/TEXT but the headers
   are malformed. Turn on debugging to see specific information')`. `\fromhtml`, `\fromhtml0`, `\fromhtml2`,
   `\fromtext1` do not count. Order among the words, and small groups between them, do not matter.

`MalformedRtf`, `MalformedEncapsulatedRtf` and `NotEncapsulatedRtf` are subclasses of `TypeError`.

## 8. What the message does with errors

| Raised in the de-encapsulation | `body`, `htmlBody`, `deencapsulatedRtf` |
|---|---|
| `NotEncapsulatedRtf` | the RTF counts as not encapsulated: None, no error |
| `MalformedRtf`, `MalformedEncapsulatedRtf` | raised, unless `ErrorBehavior.RTFDE_MALFORMED` is set |
| anything else | raised, unless `ErrorBehavior.RTFDE_UNKNOWN_ERROR` is set |

With the flag set the RTF counts as not usable and the next source is tried. "Anything else" was seen as
`ValueError`, `KeyError`, `UnicodeDecodeError`, `UnicodeEncodeError`, `UnboundLocalError`, `RecursionError`
(groups nested 500 deep; 300 work) and `lark.exceptions.VisitError` for `{\*}`.

## 9. Oddities (not explained by the rules above)

- `\u+233?x` gives `?x`; `\b1-2x` takes `1-2` as the number.
- `{\*\htmltag-64 <p>}` gives `-64 <p>`.
- High half, other `\u`, low half (`\u-10179?\u233?\u-8703?`): `UnboundLocalError`.
- In a group, text directly after `\binN` data is lost up to the next control word when another word stands
  before `\bin`: `{\pict\bin2 }}z}y` gives `y`, but `{\bin3 abcz}y` gives `zy`.

## 10. Places where the target fails on input that is valid RTF

Candidates for a deliberate difference. Each raises by default in the target, so no caller can depend on a value:
adjacent `\uN\uM`; no font table; a font with only a name; `\deff0 {`; `\'83A` double-byte pairs (a real mail of
the corpus has this and its `htmlBody` raises); unassigned bytes; unpaired surrogates; `{\*}`; deep nesting;
bytes in dropped groups. Places where it returns a value that differs from the specifications, where a
compatible implementation has to choose equality: LF, `\uc` not inherited, spaces with `\uc0`, `\ansicpg`
unused, raw bytes not decoded, unknown destinations output, `\-` as U+2027.

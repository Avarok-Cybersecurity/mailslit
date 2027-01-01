# 03: People, headers and dates

Cases: `cases/msg-people.json`, `cases/msg-dates-headers.json`. "Header" is the text of `007D001F` / `007D001E`
(PidTagTransportMessageHeaders), parsed as an e-mail header block.

## 1. `sender` (`str` or None)

1. If the header has a `From` field, its value (section 3). An empty field gives `''` and stops here.
2. Otherwise, with NAME = `0C1A` (PidTagSenderName) and SMTP = `5D01` (PidTagSenderSmtpAddress):

| NAME | SMTP | `sender` |
|---|---|---|
| `Al` | `s@x` | `Al <s@x>` |
| `Al` | absent | `Al` |
| absent | `s@x` | `s@x` |
| `''` | `s@x` | ` <s@x>` (leading space) |
| `s@x` | `s@x` | `s@x <s@x>` |
| `''` | absent | `''` |
| absent | absent | None |

Not used: `0C1F` (PidTagSenderEmailAddress), even when `0C1E` is `SMTP`; the "sent representing" properties
(`0042`, `0065`, `5D02`); recipients of type 0. So a message with a name and only an ordinary sender address gives
the name alone. Names are not quoted or trimmed: `Doe, J` stays `Doe, J`; NUL and spaces stay.

## 2. `to`, `cc`, `bcc` (`str` or None)

1. If the header has the field (`To`, `Cc`, `Bcc`) and it is not empty:
   a. take its value (section 3);
   b. replace **every** comma by the separator (`recipientSeparator`, default `;`). Commas in quoted names
      change too: `"B, x" <b@x>` gives `"B; x" <b@x>`; no space is added;
   c. turn each run of two or more spaces into one space. Tabs stay.
2. Otherwise, if there are recipients of the type: their `formatted` texts, in order, joined by the separator
   and a space: `B <b@x>; C <c@x>`.
3. Otherwise `''` if the header has the field but it is empty, else None.

Each field is decided by itself: with only `To` in the header, `cc` comes from the recipients.
`0E04`, `0E03`, `0E02` (the display lists) are never used.

| Header value of `To` | `to` |
|---|---|
| `a@x, b@x` | `a@x; b@x` |
| `a@x,b@x` | `a@x;b@x` |
| `"B, x" <b@x>,c@x;` CRLF SP `d@x` | `"B; x" <b@x>;c@x; d@x` |
| `"A"` CRLF TAB `<b@x>,` CRLF TAB `C <c@x>` | `"A"` TAB `<b@x>;` TAB `C <c@x>` |
| `x ,  y` | `x ; y` |
| `x,` | `x;` |
| `a@x, b@x` with `recipientSeparator='\|'` | `a@x\| b@x` |

## 3. Value of a header field

- Names are matched without regard to case. Of repeated fields the first is used.
- A folded line is joined by deleting the line break and keeping the white space after it (`x` CRLF SP SP `z`
  gives `x  z`; for `to` that becomes one space by 2.1c).
- White space after the colon is dropped; trailing white space stays.
- Encoded words (RFC 2047) are decoded, also inside quotes: `=?utf-8?Q?J=C3=A9?= <a@x>` gives `Jé <a@x>`,
  `"=?iso-8859-1?Q?caf=E9?=" <a@x>` gives `"café" <a@x>`. White space between adjacent encoded words goes.
  A comma that comes out of an encoded word is replaced too (rule 2.1b).
- Unknown charset in an encoded word: `LookupError('unknown encoding: bad')`. Bytes not valid in the charset:
  `UnicodeDecodeError`. Raised by `sender` / `to`, not by `header`.

## 4. Recipients

`recipients` is a tuple in storage order (`__recip_version1.0_#00000000`, ...; indexes are hexadecimal), every
type included. Reading stops at the first missing index: with #1 missing out of four, only #0 is returned; with #0
missing the tuple is empty.

| Attribute | Value |
|---|---|
| `name` | `3001`, `str` or None, `''` possible |
| `email` | `39FE` if not empty, else `3003` if not empty, else None. An Exchange address is returned as it is |
| `formatted` | `f'{name} <{email}>'` always. Missing parts show as `None`: `B <None>`, `None <b@x>` |
| `type` | `RecipientType` from `0C15 & 0xF`: SENDER=0, TO=1, CC=2, BCC=3. Absent: SENDER |
| `typeFlags` | `0C15` as an unsigned integer, 0 when absent |
| `account` | `3A00` |
| `smtpAddress` | `39FE` |
| `transmittableDisplayName` | `3A20` |
| `entryID` | object for `0FFF` or None; malformed data raised `OSError` |
| `searchKey` `instanceKey` `recordKey` | `300B`, `0FF6`, `0FF9` (bytes or None) |

`B <None>` is what `to` shows for a recipient without an address. Names are not quoted: `Doe, J <b@x>`, `a;b <b@x>`.
An unknown type such as 4 or 9 raises `ValueError('4 is not a valid RecipientType')` from `openMsg`, and no
`errorBehavior` stops it. For AppointmentMeeting and the meeting classes the enum is `MeetingRecipientType`.
A recipient without a properties stream: `StandardViolationError('Recipients MUST have a property stream.')`,
accepted with `ErrorBehavior.STANDARDS_VIOLATION`.

Recipients also have the property and stream accessors of `01-api.md`.

## 5. `header`, `headerDict`, `headerText`

- `headerText`: the raw text or None.
- `header`: an `email.message.Message` (policy compat32). Field values are not decoded or unfolded here:
  `header['From']` can be `=?utf-8?Q?J=C3=A9?= <a@x>`. A missing field gives None.
- With a header text, it is the parse of that text and nothing is added. A leading line
  `Microsoft Mail Internet Headers Version 2.0` is dropped. Text that begins with an empty line, or has no
  field, gives a header with no fields (the rest becomes the payload). A line without a colon ends the header.
- Without a header text, it is built with these fields in this order: `Date` (only if `date` is not None,
  RFC 2822 form of `date`, `Tue, 02 Jan 2024 04:04:05 +0100`, or `-0000` for a naive date), `From`, `To`, `Cc`,
  `Bcc`, `Message-Id`, `Authentication-Results`. Missing values are `''`.
- `headerDict`: dict of `header`, keys as written, the first of repeated fields, without `Received`.

## 6. `messageId`, `inReplyTo`

- `messageId`: `Message-Id` of the header if the field is there (any case, `''` if empty), else `1035`, else None.
- `inReplyTo`: `1042` only. The `In-Reply-To` header field is **not** used.

## 7. `date`, `receivedTime`, `parsedDate`

- `date`: `00390040` (PidTagClientSubmitTime), else None. The `Date` header field, `0E060040`, `30070040` and
  `30080040` are **not** used. None when the message is unsent.
- `isSent` (bool): False only if `0E070003` has bit 8 (unsent).
- `receivedTime`: `0E060040` (PidTagMessageDeliveryTime), else None.
- `parsedDate`: 9-tuple of `email.utils.parsedate(header['Date'])`, or None. It uses the built header when
  there is no header text, so it then shows `date`. The offset is not applied and is not returned:
  `Tue, 2 Jan 2024 05:04:05 +0200` gives `(2024, 1, 2, 5, 4, 5, 0, 1, -1)`. Unparsable text gives None.

### Type of every time value (also creation and modification times, named and fixed properties)

T is the unsigned 64-bit FILETIME (100 ns units since 1601-01-01 UTC), E = 116444736000000000 (1970-01-01).

| T | Result |
|---|---|
| T < E | naive `datetime`, 1601-01-01 + T // 10 microseconds (truncated), in UTC |
| E <= T <= 915000000000000000 (4500-07-09) | aware `datetime` in the **local time zone of the machine**, equal to `datetime.fromtimestamp((T - E) / 1e7, tz)`; the division is in double precision, so microseconds are rounded and can differ from truncation by 1 |
| T = 915151392000000000 | `NullDate(4500, 12, 31, 23, 59)`, naive |
| larger | naive `NullDate`, UTC **plus one hour** in every time zone: 4600-01-01T00:00Z gives 4600-01-01 01:00 |
| result after 9999-12-31 23:59:59.999999 | `NullDate(9999, 12, 31, 23, 59, 59, 999999)` |

The limit was found by bisection to within 10 units.

- `tzinfo` is a `zoneinfo.ZoneInfo` with the key of the machine's zone (`Europe/Berlin`, `UTC`), from the package
  tzlocal. `fold` is set in the repeated hour.
- `extract_msg.null_date.NullDate` is a subclass of `datetime.datetime`.
- 2024-01-02T03:04:05.123456Z with TZ=Europe/Berlin: `2024-01-02T04:04:05.123456+01:00`.

The expected values in `cases/` were made with `TZ=Europe/Berlin`. Compare instants, or set TZ.

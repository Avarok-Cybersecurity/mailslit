# 1. Interface

## Python

The API is the reading part of extract-msg 0.60.2, under the same names and with the same values. In
390 public files that import extract-msg, the attributes used most are `body`, `subject`, `sender`,
`date`, `attachments`, `to`, `longFilename`, `cc`, `htmlBody` and `data`. They come with everything that
reading needs around them: recipients, headers, properties, named properties, embedded and signed
messages, and the options of `openMsg`.

Left out of version 0.1, on purpose:

- **Saving and converting** (`save`, `saveAttachments`, `export`, `asEmailMessage`, `getJson`). Names of
  attachments come from the sender, and the code that turns them into paths is where such packages go
  wrong. Writing `attachment.data` to a path of your own is one line.
- **Typed fields of contacts, tasks, appointments and meetings**, such as `Contact.businessPhone` or
  `AppointmentMeeting.startDate`. The items open, and have everything that a mail has;
  `getNamedProp` reads the other fields by number.
- **Objects of other programs** inside attachments (a spreadsheet that was pasted, for example).
- **The command line.**

What to do when extract-msg raises on a file that is fine, or breaks the format's own rules, is a
decision of its own. The rule: where extract-msg returns a value, this package returns the same; where
it raises although the formats say what is meant, this package reads. The exceptions are in
[COMPAT.md](../COMPAT.md), one row each.

## Rust

The crate has an API of its own: `MessageFile::open(bytes, &Limits)`, then `message()`, with functions
for every part. It borrows from the file where a stream lies in one piece. The lower layers are public
too: `cfb::Container` for any compound file, `rtf::decompress` and `rtf::unwrap` for RTF from elsewhere.

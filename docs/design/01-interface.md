# 1. Interface

## Python

The API is that of extract-msg 0.60.2, under the same names and with the same values. In
390 public files that import extract-msg, the attributes used most are `body`, `subject`, `sender`,
`date`, `attachments`, `to`, `longFilename`, `cc`, `htmlBody` and `data`. They come with everything that
reading needs around them: recipients, headers, properties, named properties, embedded and signed
messages, and the options of `openMsg`.

Version 0.1 only read. Since 0.2 mails can be saved, too, and all kinds of items have their fields.

Saving is where such packages go wrong: names of attachments come from the sender, and code turns them into paths. Here
one function cleans a name, one object finds a free place for it in a folder or an archive, and only that object writes.

Left out on purpose:

- **Pictures of business cards.** They would need a drawing library for something that programs rarely ask for. The
  fields of the card are there.
- **Changing properties**, and functions that extract-msg uses internally.

What to do when extract-msg raises on a file that is fine, or breaks the format's own rules, is a
decision of its own. The rule: where extract-msg returns a value, this package returns the same; where
it raises although the formats say what is meant, this package reads; where its value contradicts Microsoft's
documents, the document counts. The exceptions are in
[COMPAT.md](../COMPAT.md), one row each.

## Rust

The crate has an API of its own: `MessageFile::open(bytes, &Limits)`, then `message()`, with functions
for every part. It borrows from the file where a stream lies in one piece. The lower layers are public
too: `cfb::Container` for any compound file, `rtf::decompress` and `rtf::unwrap` for RTF from elsewhere.

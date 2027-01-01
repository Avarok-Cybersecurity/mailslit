# 2. Architecture

```text
python/mailslit        the API: classes, options, dates, saving, the command line
crates/mailslit-py     Python objects at the edges of the crates; no decisions
crates/mail-layout     mail to pages: HTML, CSS, lines, tables, page breaks
crates/pdf-pages       the PDF file: fonts, pictures, text, links
crates/mailslit        everything about the formats
  cfb/                 header, sector tables, directory, streams
  msg/                 properties and their types, named properties, people, headers, messages
  rtf/                 compressed RTF, the lexer, fonts, HTML or text out of RTF
  codepage/            text in the code pages of Windows
  mime/                the mail inside a signed message
```

**Opening** reads the header, the sector tables and the directory. A stream is read when it is
asked for, and borrowed from the file when its sectors follow each other, as they nearly always do.

**Properties** are rows of 16 bytes. Short values are in the row, longer ones in a stream with a
name made from the number and the type. Names of properties from 0x8000 on are in a storage of
their own, once per file.

**RTF to HTML** is one pass over the bytes. The lexer yields groups, control words, symbols and text
without copying. The reader keeps one small record per open group: whether text is visible, which
font, how many characters to skip after `\u`. Text goes to the output with the code page of its font,
and bytes of one character may arrive in several pieces.

**PDF** goes through a seam. `mail_layout::Engine` is a trait: it gets HTML and a width, and gives back a strip, an endless
page with texts, pictures and rectangles at their places. `FlowEngine` is the one that is here; a better one can take its place
without a change elsewhere. What cuts the strip into pages and what writes the file knows nothing about HTML. `pdf-pages` asks
its host for fonts through the trait `FontSource`, so neither crate opens a file. Both are not published on crates.io yet: the
Python package has PDF, the Rust crate does not.

**Python** holds the shared open file and asks for streams by the number of their storage. Values are
computed once, at first use. `mailslit` imports `email` only when headers need it.

## Limits

| | Limit | extract-msg |
|---|---:|---|
| entries in the directory | 1,048,576 | none |
| all streams together | 4 times the file | none |
| RTF after decompression | 256 MB | none |
| groups inside groups in RTF | 4,096 | Python's recursion limit |
| messages inside messages | 64 | Python's recursion limit |

The second one matters most. Nothing in a compound file prevents ten thousand streams from naming the
same sectors, and a file of one megabyte could ask for ten gigabytes. Streams of real files do not
share anything.

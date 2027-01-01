# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2027-01-01

### Added

- Saving: `save`, `saveAttachments`, `saveRaw`, `getSaveBody`, `getSaveHtmlBody`, `getSaveRtfBody`, `getJson` and
  `asEmailMessage`, with the options, names and files of extract-msg 0.60.2. Nothing is written outside the chosen folder.
- PDF files, drawn by the package itself, without another program and without network. `fonts` names fonts for scripts
  that the standard fonts of PDF do not have; `MissingFontWarning` tells when letters became empty boxes.
- All fields of contacts, tasks, appointments, meetings, journal entries, notes and posts.
- Writing `.msg` files: `export`, `exportBytes` and `OleWriter`.
- The command line `python -m mailslit`.
- Objects of other programs as attachments (`CustomAttachment`), with own handlers through `registerHandler`.
- In the crate: `mime`, a reader for the mail inside signed messages, and a writer for compound files.

### Changed

- Signed messages are read by an own MIME reader instead of Python's `email` package, which makes them faster: 9.8 ms instead of
  61 ms for six of them, on the same kind of machine.
- Importing the package takes 22 ms instead of 6 ms there, because it does more. What only saving needs is loaded when it is used.
- `attachments` is a package, as in extract-msg; the imports stay the same.

## [0.1.0] - 2027-01-01

### Added

- The Python package `mailslit`: the reading API of extract-msg 0.60.2 (`openMsg`, `Message` and the
  other classes of Outlook items, attachments, recipients, properties, named properties).
- The Rust crate `mailslit`: compound files, messages, compressed RTF, and HTML or text out of RTF.
  No dependencies, no `unsafe`, `no_std` with `alloc`, WebAssembly.

[Unreleased]: https://github.com/Avarok-Cybersecurity/mailslit/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/Avarok-Cybersecurity/mailslit/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Avarok-Cybersecurity/mailslit/releases/tag/v0.1.0

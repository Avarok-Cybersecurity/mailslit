# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- The Python package `mailslit`: the reading API of extract-msg 0.60.2 (`openMsg`, `Message` and the
  other classes of Outlook items, attachments, recipients, properties, named properties).
- The Rust crate `mailslit`: compound files, messages, compressed RTF, and HTML or text out of RTF.
  No dependencies, no `unsafe`, `no_std` with `alloc`, WebAssembly.

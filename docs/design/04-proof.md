# 4. Proof

| Check | What it shows | Where |
|---|---|---|
| 622 recorded messages | every attribute equals what extract-msg 0.60.2 gave for the same file. In 50 of them extract-msg raises somewhere and mailslit reads; 27 have a named difference | `tests/test_cases.py`, `tests/differences.py` |
| 1,054 recorded pieces of RTF | 592 give the same HTML or text as RTFDE, 274 something else for a named reason; in the rest RTFDE raises | `tests/test_cases.py`, `tests/differences.py` |
| 181 public mails, all properties | 142,778 values from both packages, one by one: every public property of every item, attachment and recipient, with both installed in the same job | `compat/fields.py`, `compat/compare.py` |
| 181 public mails, saved in eleven ways | every file name and every byte of both packages, apart from PDF | `compat/saved.py`, `compat/compare_saved.py` |
| 463 recorded calls and command lines | what is returned, and every file that is there afterwards | `tests/test_actions.py` |
| pages of the PDF files | the letters, pictures and places next to those of wkhtmltopdf, counted; the files are read by PDFium, Poppler, MuPDF and qpdf | `compat/compare_pages.py`, `compat/pdf_*.py` |
| every byte and pair of bytes | the same characters as Python's codecs, in 42 code pages | `tests/test_codepages.py` |
| files that end anywhere, wrong numbers everywhere, random damage | no panic, and results in proportion to the file | `crates/mailslit/tests/hostile.rs` |
| the same through Python | no exception but the documented ones | `tests/test_hostile.py` |
| repeated and nested RTF | time grows with the length, not with its square | `crates/mailslit/tests/hostile.rs` |
| six fuzz targets: files, messages, RTF, MIME, HTML, PDF | two minutes each on every change, half an hour each every week, with a memory limit | `fuzz/` |
| WebAssembly | a mail read inside it gives what the native library gives; no imports | `scripts/wasm/check.mjs` |
| `no_std` | the crate builds for a microcontroller without an operating system | `ci.yml` |

The recorded cases come from running the original on files that `docs/spec/tools/mkmsg.py` builds.
Nobody's mail is in this repository. The 181 public mails are test files of fourteen projects;
`compat/fetch.py` downloads them at fixed commits and checks their hashes.

extract-msg's own test suite is not run here. It tests the original's internals, and reads its example files; those example files are among the 181.

What this does not show: that files unlike all of these are read equally. Where a difference was found,
it is in [COMPAT.md](../COMPAT.md). `compat/compare.py` and `tests/differences.py` fail on any other.

# Sources

This specification describes behaviour. It was written by someone who did not open the source of any package listed as a
target or target dependency, and it is meant for an implementer who has not either.

## Specifications (Microsoft Open Specifications, text read)

No text of them is reproduced here.

| Document | Release | URL |
|---|---|---|
| [MS-OXRTFEX] RTF extensions, encapsulation | 2025-05-20 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxrtfex/ |
| [MS-OXRTFCP] RTF compression | 2025-05-20 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxrtfcp/ |
| [MS-OXMSG] .msg file format | 2025-05-20 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxmsg/ |
| [MS-OXPROPS] property list | 2025-05-20 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxprops/ |
| [MS-OXCMSG] message objects | 2025-05-20 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxcmsg/ |
| [MS-CFB] compound file format | 2026-10-26 | https://learn.microsoft.com/openspecs/windows_protocols/ms-cfb/ |
| [MS-OLEDS] OLE data structures (part 11: 1.3.1, 2.2.2.3, 2.3.3, 2.3.4) | page of 2024-04-23 | https://learn.microsoft.com/openspecs/windows_protocols/ms-oleds/ |
| [MS-OXOJRNL] journal objects (part 11: journal-associated attachments) | page of 2024-04-16 | https://learn.microsoft.com/openspecs/exchange_server_protocols/ms-oxojrnl/ |
| [MS-DOC] Word binary format (part 11: 2.9.165) | page read 2027-01-01 | https://learn.microsoft.com/openspecs/office_file_formats/ms-doc/ |

## Targets, run as black boxes only

Used through `dir()`, `inspect.signature()`, `__mro__`, docstrings shown by `help()`, and by comparing outputs with inputs.

| Package | Version | Licence | URL |
|---|---|---|---|
| extract-msg | 0.60.2 | GPL-3.0 | https://pypi.org/project/extract-msg/0.60.2/ |
| RTFDE | 0.1.2.2 | LGPL-3.0 | https://pypi.org/project/RTFDE/0.1.2.2/ |

Installed with them and executed indirectly, never read: olefile 0.47 (BSD), compressed-rtf 1.0.7 (MIT), red-black-tree-mod 1.22,
lark 1.3.1 (MIT), tzlocal 5.4.5 (MIT), beautifulsoup4 4.15.0 (MIT), ebcdic 2.0.1 (BSD-2-Clause). Their versions can influence
results: tzlocal for `tzinfo`, ebcdic for code pages, olefile for file errors.
Python 3.12.16 (PSF licence): the `email` package and the codecs define part of the behaviour.

Prepared HTML was observed through Beautiful Soup 4.15.0. The behaviour around `wkhtmltopdf` was observed with a stand-in script that records its
arguments and input; the program itself was not installed.

## Inputs

- All inputs in `cases/` were written for this specification, with `tools/mkmsg.py`, `tools/mkcfb.py`, `tools/readcfb.py` and `tools/runcase.py` (original,
  MIT OR Apache-2.0, standard library only, written from [MS-CFB], [MS-OXMSG] and [MS-OXRTFCP]).
- Test files of Apache POI (Apache-2.0, https://github.com/apache/poi) were opened with the target to check the rules. None of
  their content is reproduced.
- Parts 06 to 10 were recorded with the same versions in a new environment, on macOS; other public test messages were used to check the rules, and nothing of them is reproduced.
- Part 08: property names and numbers are from [MS-OXPROPS] (2025-05-20). Each was put into a synthetic file, and the attribute that changed was noted. Attribute and member names come from `dir()` and the enumerations at run time.
- Part 09: `python -m extract_msg --help` and runs of the program.
- Part 10: docstrings of `OleWriter` and `export`, and comparison of files before and after. 172 public test messages were exported to check the rules.

- Part 11: `help()` and `inspect.signature` of the attachment, handler and structure classes, and runs on synthetic files. Pillow 13.0.0 (MIT-CMU) was put on the path, in a temporary folder, for the runs with Pillow only.
  Web searches for the Microsoft pages also listed pages with source of extract-msg and a Wine mailing list; none was opened. The search summary gave one remark about each (that the clipboard format marker is checked; the
  two picture class ids, with their names in Wine). Nothing in part 11 is based on them: the class ids were tried out before.

## Not used

No source file, repository, web page with source, issue tracker, or third-party description of the targets. Exception texts are
quoted where a caller can see them. One message of an accidental `UnboundLocalError` contains a name internal to the target; it is left
out here and in the case file.

**Accidental exposure (part 09, 2027-01-01).** The command line prints tracebacks to standard output. The first version of the
case runner did not remove them when other text stood before them on the line, and a few were shown: the single statement of
extract-msg's `MSGFile.__init__` that hands the path to olefile, and about five statements of olefile's opening code (opening the
file, reporting a defect). They say nothing beyond what 01 and 05 already describe from behaviour; nothing in the specification is
based on them. `tools/runcli.py` now drops every traceback before anything is printed or stored.

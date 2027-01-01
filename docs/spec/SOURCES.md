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

## Not used

No source file, repository, web page with source, issue tracker, or third-party description of the targets. Exception texts are
quoted where a caller can see them. One message of an accidental `UnboundLocalError` contains a name internal to the target; it is left
out here and in the case file.

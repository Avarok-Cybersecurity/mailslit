"""Where this package deliberately gives something else than extract-msg 0.60.2.

docs/COMPAT.md explains each of them. Cases in which extract-msg raises and this package returns a
value need no entry. A test fails when an entry is no longer needed.
"""

import sys

OPTION = "extract-msg is told to ignore RTF that it cannot read; here the RTF is read"
RAW = "bytes beyond ASCII in RTF are decoded; extract-msg copies them, which is not valid UTF-8"
FLAGS = "detectedBodies of an attached message tells about that message"
DELAYED = "after an error, extract-msg gives the unopened attachment in place of the signed parts"

MESSAGES = {
    **dict.fromkeys((f"attachments-{n:03}" for n in (33, 34, 36, 65, 66)), FLAGS),
    **dict.fromkeys((f"bodies-{n:03}" for n in (64, 65, 66, 67)), RAW),
    **dict.fromkeys(
        (
            f"bodies-{n:03}"
            for n in (14, 29, 30, 33, 35, 37, 39, 41, 43, 45, 47, 49, 51, 53, 55, 73, 75)
        ),
        OPTION,
    ),
    "signed-065": DELAYED,
}

# The cases were recorded with Python 3.12. The header parser of an older one keeps the line break
# before a value that starts on the next line, and extract-msg shows the same there.
if sys.version_info < (3, 12):
    MESSAGES["dates-headers-065"] = "Python's own header parser was different before 3.12"

#: Groups of RTF cases: how many of them differ, and why.
RTF = {
    "dbcs": "the default code page of the document counts, and so do pairs of bytes",
    "nofont-ansicpg": "the default code page of the document counts",
    "fcharset": "fonts without a character set use the default code page; more sets are known",
    "fonts": r"\plain returns to the default font; \cpg counts; tags use the default code page",
    "fonttbl-shapes": "a font entry is understood in any order",
    "fonttbl-place": "the later of two font tables adds to the first",
    "uc": "a fallback is skipped as the RTF specification counts it",
    "skip": "a fallback is skipped as the RTF specification counts it",
    "uc-whitespace": r"the space after \u is its delimiter",
    "adjacent-u": r"the space after \u is its delimiter; controls count as a fallback",
    "par-variants": r"\uc holds in inner groups",
    "surrogate": "a half of a pair joins only its neighbour",
    "header": "small groups between the words of the header",
    "count": "small groups between the words of the header",
    "tags": r"\htmltag with a negative number",
    "dest": "titles, pictures, headers and styles are not part of the text",
    "text": r"\- is a soft hyphen; titles are not part of the text",
    "bin": r"the data after \bin is skipped and nothing else",
    "control-words": r"\- is a soft hyphen; a backslash before a line break is a paragraph",
    "hex": "the default code page of the document counts",
    "lex": r"\- is a soft hyphen; bytes beyond ASCII are decoded",
}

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

ORDER = "a message without any header line is saved; extract-msg raises IndexError"
MONTHS = "[MS-OXOCAL] 2.2.1.44.1: the day of a month has 4 bytes, the nth weekday 8"
PLACE = "[MS-OXONOTE] 2.2.1: PidLidNoteX is 8B04 and PidLidNoteY is 8B05"
LABELS = "[MS-OXOCNTC] 2.2.1.7.1: labels are counted from the start of their block"
COUNTER = "[MS-OXOCAL] 2.2.1.26: PidLidAppointmentNotAllowPropose is 825A"
SAFE = "a name never leads out of the folder, and is never '.' or '..'"
NAMED = "[MS-OXMSG] 2.2.3: an attached message keeps the names of its properties"
RAW_NAMES = "raw.zip names streams by their numbers only"
VISIBLE = "saveAttachments(skipHidden=True) saves those that are not hidden"
PDF = "PDF files are drawn by this package; wkhtmltopdf is not used"
BACKSLASH = "in an archive, names that are equal but for the kind of slash count as equal"
EMAIL = "the subject is set, and headers about the encoding of the old body are left out"
REQUEST = "[MS-OXOTASK] 2.2.3: the class of a task request tells its type"

NAMELESS = "[MS-OXCMSG] 2.2.2: names are optional; a picture without one gets a name when saved"
PRESENTATION = "[MS-OLEDS] 2.3.4: presentation streams are given; extract-msg raises AttributeError"
LINKED = "[MS-OLEDS] 2.3.3: the stream of a link is read; extract-msg raises TypeError"
OBJECT = "[MS-DOC] 2.9.165: the format is the second number, and a third may follow"

#: Cases of saving, writing and fields, and why the result is another one.
ACTIONS = {
    "items-calendar-012": COUNTER,
    "items-properties-calendar-001": COUNTER,
    "items-properties-calendar-002": COUNTER,
    **dict.fromkeys(("items-calendar-015", "items-calendar-016"), MONTHS),
    **dict.fromkeys((f"items-structures-{n:03}" for n in (3, 4, 5, 6)), MONTHS),
    **dict.fromkeys((f"items-structures-{n:03}" for n in (39, 40, 41)), LABELS),
    **dict.fromkeys((f"items-other-{n:03}" for n in (26, 27, 28, 29)), REQUEST),
    **dict.fromkeys(("items-other-034", "items-properties-other-006"), PLACE),
    **dict.fromkeys(("items-other-003", "items-other-036"), ORDER),
    "items-other-006": "a birthday that is only stored as a local day is shown",
    "items-other-037": "entries of the journal have header lines and can be saved",
    **dict.fromkeys((f"ole-attachments-{n:03}" for n in (1, 2, 3)), PRESENTATION),
    "ole-attachments-006": NAMELESS,
    "ole-attachments-011": RAW_NAMES,
    "ole-attachments-013": EMAIL,
    "ole-attachments-028": LINKED,
    "ole-attachments-029": OBJECT,
    **dict.fromkeys(("write-export-006", "write-export-007"), NAMED),
    "write-olewriter-014": "an empty new name is refused, and no broken file is left",
    "save-embedded-005": "an attached message without a name is saved under its date and subject",
    **dict.fromkeys(("save-embedded-010", "save-embedded-011"), VISIBLE),
    "save-embedded-013": "customFilename counts for the attachments of signed messages",
    "save-folders-005": ORDER,
    **dict.fromkeys(("save-folders-012", "save-folders-013"), SAFE),
    **dict.fromkeys(("save-names-003", "save-names-015"), SAFE),
    "save-names-016": "an attachment never replaces the file of the message",
    "save-options-007": PDF,
    **dict.fromkeys(("save-options-010", "save-options-013"), RAW_NAMES),
    "save-options-011": "the headers of a message without a date can be saved",
    "save-options-012": "raw with zip is refused before the body is looked for",
    **dict.fromkeys(("save-zip-007", "save-zip-008"), BACKSLASH),
    **dict.fromkeys((f"format-email-{n:03}" for n in (1, 2, 3, 4)), EMAIL),
    "format-prepared-013": "a file in one encoding is not written in two",
    "format-raw-001": RAW_NAMES,
    "format-raw-002": "raw.zip holds what is in an attached message",
    "format-text-009": ORDER,
}

#: Command lines, and why they do something else.
COMMANDS = {
    "cli-format-006": "RTF without a font table can be read",
    **dict.fromkeys(("cli-format-013", "cli-format-014"), PDF),
    **dict.fromkeys(("cli-input-007", "cli-logging-008"), "the text of the error is another one"),
    "cli-logging-007": "what is wrong with the log is said on the standard error output",
    **dict.fromkeys(
        (f"cli-logging-{n:03}" for n in (5, 9, 15, 16, 17, 18)),
        "this package logs nothing about ordinary messages",
    ),
    "cli-output-002": "the text of the error is another one",
}

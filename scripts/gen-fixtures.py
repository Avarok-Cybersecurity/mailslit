"""Writes the messages in crates/mailslit/tests/data. Nobody sent them: they are made here.

python3 scripts/gen-fixtures.py [--check]
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "docs" / "spec" / "tools"))

from mkmsg import build  # noqa: E402

DATA = ROOT / "crates" / "mailslit" / "tests" / "data"
NOTE = ["001A001F", "IPM.Note"]
UNICODE = ["340D0003", 262144]
HTML = (
    r"{\rtf1\ansi\ansicpg1251\fromhtml1 \deff0{\fonttbl{\f0\fswiss Arial;}"
    r"{\f1\fcharset204 Arial;}}{\*\htmltag64 <p>}\htmlrtf {\htmlrtf0 \f1\'cf\'f0\'e8\'e2\'e5\'f2, "
    r"\u9731?{\*\htmltag84 <b>}\htmlrtf {\b\htmlrtf0 world\htmlrtf }\htmlrtf0"
    r"{\*\htmltag92 </b>}\htmlrtf }\htmlrtf0{\*\htmltag72 </p>}}"
)
ADA = [["3001001F", "Ada"], ["39FE001F", "ada@example.org"], ["0C150003", 1]]
BOB = [["3001001F", "Bob"], ["3003001F", "bob@example.org"], ["0C150003", 2]]
INNER = {
    "props": [NOTE, UNICODE, ["0037001F", "the inner one"], ["1000001F", "inner text"]],
    "attachments": [{"props": [["37050003", 1], ["37010102", {"text": "deep"}]]}],
}
RECIPES = {
    "full": {
        "props": [
            NOTE, UNICODE, ["0037001F", "Re: caf\u00e9"], ["0C1A001F", "Zoe"],
            ["5D01001F", "zoe@example.org"], ["00390040", "2024-02-29T12:30:00Z"],
            ["0E060040", "2024-02-29T12:30:05Z"], ["0E070003", 1], ["1035001F", "<1@example.org>"],
            ["1042001F", "<0@example.org>"], ["10090102", {"rtf": HTML}],
        ],
        "rtf_mode": "lzfu",
        "recipients": [{"props": ADA}, {"props": BOB}],
        "attachments": [
            {"props": [
                ["37050003", 1], ["3707001F", "../../etc/passwd"], ["3704001F", "PASSWD"],
                ["370E001F", "text/plain"], ["3712001F", "one@two"],
                ["37010102", {"text": "x" * 9000}],
            ]},
            {"props": [["37050003", 5], ["3001001F", "inner"]], "msg": INNER},
        ],
        "named": [
            {"guid": "00062008-0000-0000-C000-000000000046", "id": 0x8554, "type": "001F",
             "value": "16.0"},
            {"guid": "00020386-0000-0000-C000-000000000046", "name": "x-spam", "type": "001F",
             "value": "no"},
        ],
    },
    "ansi": {
        "codepage": "cp1251",
        "props": [
            ["001A001E", "IPM.Note"], ["3FFD0003", 1251],
            ["0037001E", "\u041f\u0440\u0438\u0432\u0435\u0442"], ["1000001E", "\u0434\u0430 <b>"],
            ["007D001E", "From: =?utf-8?B?w4E=?= <a@example.org>\r\nTo: b@example.org\r\n\r\n"],
        ],
    },
    "text-in-rtf": {
        "props": [
            NOTE, UNICODE,
            ["10090102", {"rtf": r"{\rtf1\ansi\fromtext \deff0{\fonttbl{\f0\fswiss A;}}a\par b}"}],
        ],
    },
}  # fmt: skip


def main(arguments):
    stale = []
    for name, recipe in RECIPES.items():
        path, data = DATA / f"{name}.msg", build(recipe)
        if arguments == ["--check"]:
            stale += [] if path.exists() and path.read_bytes() == data else [path.name]
        else:
            path.write_bytes(data)
    if stale:
        sys.exit(f"run scripts/gen-fixtures.py again: {', '.join(stale)}")


if __name__ == "__main__":
    main(sys.argv[1:])

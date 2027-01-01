"""Writes crates/pdf-pages/src/text/letters.rs from the character database of Python.

python scripts/gen-letters.py [--check]
"""

import pathlib
import sys
import unicodedata

OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/pdf-pages/src/text/letters.rs"
MARKS = {
    "\u0300": "`",
    "\u0301": "\u00b4",
    "\u0302": "\u02c6",
    "\u0303": "\u02dc",
    "\u0304": "\u00af",
    "\u0306": "\u02d8",
    "\u0307": "\u02d9",
    "\u0308": "\u00a8",
    "\u030a": "\u02da",
    "\u030b": "\u02dd",
    "\u030c": "\u02c7",
    "\u0326": ",",
    "\u0327": "\u00b8",
    "\u0328": "\u02db",
}
SHAPES = {"<isolated>": 0, "<final>": 1, "<initial>": 2, "<medial>": 3}


def composed():
    """Letters that are one letter of code page 1252 and one sign of the standard fonts."""
    for code in [*range(0x100, 0x250), *range(0x1E00, 0x1F00)]:
        parts = unicodedata.normalize("NFD", chr(code))
        if len(parts) == 2 and parts[1] in MARKS and parts[0].isascii():
            yield chr(code), parts[0], MARKS[parts[1]]


def arabic():
    """The shapes of each letter: alone, at the end, at the beginning, in the middle; 0 if there is none."""
    letters, pairs = {}, {}
    for code in [*range(0xFB50, 0xFBFF), *range(0xFE80, 0xFEFD)]:
        kind, *base = unicodedata.decomposition(chr(code)).split() or [None]
        if kind not in SHAPES or len(base) > 2:
            continue
        place = pairs if len(base) == 2 else letters
        if len(base) == 2 and (base[0] != "0644" or code < 0xFE80):
            continue
        place.setdefault(int(base[-1], 16), [0, 0, 0, 0])[SHAPES[kind]] = code
    return sorted(letters.items()), sorted(pairs.items())


def quoted(character):
    return (
        "'\\''"
        if character == "'"
        else f"'{character}'"
        if character.isascii()
        else f"'\\u{{{ord(character):x}}}'"
    )


def text():
    rows = [f"({quoted(a)}, b{quoted(b)}, {quoted(c)})" for a, b, c in composed()]
    lines = [
        "//! Made by scripts/gen-letters.py from the Unicode character database. Do not edit.",
        "",
    ]
    lines += [
        "/// A letter, the plain letter in it and the sign over or under it.",
        "#[rustfmt::skip]",
    ]
    lines += ["pub(super) const COMPOSED: &[(char, u8, char)] = &["]
    lines += ["    " + ", ".join(rows[at : at + 4]) + "," for at in range(0, len(rows), 4)] + [
        "];",
        "",
    ]
    letters, pairs = arabic()
    for name, table, about in (
        (
            "ARABIC",
            letters,
            "An Arabic letter and its shapes: alone, at the end, at the beginning, in the middle.",
        ),
        (
            "LAM_ALEF",
            pairs,
            "The second letter after a lam, and the shapes of both as one: alone and at the end.",
        ),
    ):
        count = 4 if name == "ARABIC" else 2
        rows = [
            f"(0x{code:x}, [{', '.join(f'0x{s:x}' for s in shapes[:count])}])"
            for code, shapes in table
        ]
        lines += [
            f"/// {about}",
            "#[rustfmt::skip]",
            f"pub(super) const {name}: &[(u16, [u16; {count}])] = &[",
        ]
        lines += ["    " + ", ".join(rows[at : at + 2]) + "," for at in range(0, len(rows), 2)] + [
            "];",
            "",
        ]
    return "\n".join(lines[:-1]) + "\n"


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        sys.exit(
            0 if OUT.read_text("utf-8") == text() else "letters.rs is not what this script writes"
        )
    OUT.write_text(text(), "utf-8")

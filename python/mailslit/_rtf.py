"""Puts the header block into RTF."""

from __future__ import annotations

import re

_IN_TAG = re.compile(rb"\{\\\*\\htmltag\d* ?<body[^>]*>\}")
_FROM_HTML = re.compile(rb"\\fromhtml(?![a-z])")
_TOKEN = re.compile(
    rb"(?P<word>\\[A-Za-z]+(?:-?\d+)?) ?|(?P<sign>\\'..|\\[^A-Za-z])|(?P<brace>[{}])|[\r\n]+"
    rb"|(?P<text>[^\\{}\r\n]+)",
    re.DOTALL,
)
_HEAD = {
    b"rtf", b"ansi", b"mac", b"pc", b"pca", b"ansicpg", b"fbidis", b"fromtext", b"fromhtml",
    b"deff", b"adeff", b"deflang", b"deflangfe", b"adeflang", b"stshfdbch", b"stshfloch",
    b"stshfhich", b"stshfbi",
}  # fmt: skip
_TABLES = (b"\\fonttbl", b"\\colortbl", b"\\stylesheet", b"\\*")

_LINE = (
    r"\htmlrtf {{\b\htmlrtf0{{\*\htmltag84 <b>}}{}: {{\*\htmltag92 </b>}}\htmlrtf \b0\htmlrtf0 {}"
    r"\htmlrtf }}\htmlrtf0"
)
_BREAK = r"{\*\htmltag116 <br />}\htmlrtf \line\htmlrtf0 "
_START = (
    r"\htmlrtf {\htmlrtf0 {\*\htmltag96 <div>}{\*\htmltag96 <div>}"
    r"{\*\htmltag64 <p class=MsoNormal>}"
)
_END = (
    r"{\*\htmltag244 <o:p>}{\*\htmlrag252 </o:p>}\htmlrtf \par\par\htmlrtf0 "
    r"{\*\htmltag72 </p>}{\*\htmltag104 </div>}{\*\htmltag104 </div>}\htmlrtf }\htmlrtf0 "
)
_SIGNS = {
    "<": r"{\*\htmltag84 &lt;}\htmlrtf <\htmlrtf0 ",
    ">": r"{\*\htmltag84 &gt;}\htmlrtf >\htmlrtf0",
}
#: A digit would belong to the number of the control word before it.
_SWALLOWED = re.compile(r"(>\\htmlrtf0)(?=\d)")


def escaped(text):
    """Text as RTF, in ASCII."""
    out = []
    for character in text:
        number = ord(character)
        if character in "\\{}":
            out.append(f"\\{character}")
        elif 0x20 <= number < 0x80:
            out.append(character)
        elif number < 0x100:
            out.append(f"\\'{number:02X}")
        else:
            raw = character.encode("utf-16-le", "surrogatepass")
            units = (int.from_bytes(raw[i : i + 2], "little", signed=True) for i in (0, 2))
            out += [f"\\u{unit}?" for unit in list(units)[: len(raw) // 2]]
    return "".join(out)


def plain_block(message):
    return message.getInjectableHeader(
        "{",
        r"\line",
        r"\par\par}",
        lambda name, value: rf"{{\b {name}: \b0 {escaped(value)}}}",
    ).encode("ascii")


def html_block(message):
    def line(name, value):
        value = "".join(_SIGNS.get(c) or escaped(c) for c in value)
        return _LINE.format(name, _SWALLOWED.sub(r"\1 ", value))

    return message.getInjectableHeader(_START, _BREAK, _END, line).encode("ascii")


def _tokens(rtf):
    """The tokens, and for each one the depth of the braces after it."""
    if not rtf.startswith(b"{\\rtf1"):
        raise TypeError('Data does not start with "{\\rtf1".')
    tokens, depth, at = [], 0, 0
    while at < len(rtf):
        found = _TOKEN.match(rtf, at)
        if found is None:
            raise ValueError("The RTF ends within a control word.")
        at = found.end()
        kind = found.lastgroup
        if kind is None:
            continue
        token = found[kind]
        if token == b"\\*" and rtf[at : at + 1] != b"\\":
            raise ValueError(
                f"Bad custom destination (expected a backslash, got {rtf[at : at + 1]!r})."
            )
        if token[:2] == b"\\'" and not re.fullmatch(rb"[0-9A-Fa-f]{2}", token[2:]):
            raise ValueError(f"Hex data was not hexidecimal (got {token[2:]!r}).")
        depth += {b"{": 1, b"}": -1}.get(token, 0)
        tokens.append((kind, token, depth))
    if len(tokens) < 3:
        raise ValueError("RTF documents cannot be less than 3 tokens.")
    if depth:
        raise ValueError("Number of group opens did not match number of group closes.")
    return tokens


def _head_end(tokens):
    """The number of tokens that come before the text."""
    at = 1
    while at < len(tokens):
        kind, token, depth = tokens[at]
        if kind == "word" and re.match(rb"[a-zA-Z]+", token[1:])[0] in _HEAD:
            at += 1
        elif token == b"{" and at + 1 < len(tokens) and tokens[at + 1][1].startswith(_TABLES):
            while at < len(tokens) and tokens[at][2] >= depth:
                at += 1
            at += 1
        else:
            break
    return at


def injected(message, rtf):
    """The RTF with the block, if there is one, in front of its text."""
    if not rtf:
        raise AttributeError("Cannot inject the RTF header without an RTF body attribute.")
    is_html = _FROM_HTML.search(rtf) is not None
    if is_html:
        body = _IN_TAG.search(rtf)
        if body:
            return rtf[: body.end()] + message.rtfEncapInjectableHeader + rtf[body.end() :]
    tokens = _tokens(rtf)
    end = _head_end(tokens)
    block = message.rtfEncapInjectableHeader if is_html else message.rtfPlainInjectableHeader

    def written(part):
        return b"".join(token + b" " if kind == "word" else token for kind, token, _ in part)

    # The block goes through the same form as the rest: one space behind every control word.
    own = b"".join(
        found[found.lastgroup] + (b" " if found.lastgroup == "word" else b"")
        for found in _TOKEN.finditer(block)
        if found.lastgroup
    )
    return written(tokens[:end]) + own + written(tokens[end:])

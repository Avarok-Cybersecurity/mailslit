"""Code pages: the names that extract-msg gives them, and decoding."""

from __future__ import annotations

import codecs

from . import _mailslit
from .exceptions import UnknownCodepageError, UnsupportedEncodingError

_NAMES = {
    37: "IBM037", 437: "IBM437", 500: "IBM500", 708: "ASMO-708", 855: "IBM855", 860: "IBM860",
    863: "IBM863", 864: "IBM864", 865: "IBM865", 932: "shift_jis", 936: "gb2312",
    949: "ks_c_5601-1987", 1026: "IBM1026", 1200: "utf-16-le", 1201: "utf-16-be", 1361: "Johab",
    10000: "macintosh", 10001: "x-mac-japanese", 10003: "x-mac-korean", 10006: "x-mac-greek",
    10007: "x-mac-cyrillic", 10029: "x-mac-ce", 10079: "x-mac-icelandic", 10081: "x-mac-turkish",
    12000: "utf-32", 12001: "utf-32BE", 20127: "us-ascii", 20273: "IBM273", 20424: "IBM424",
    20866: "koi8-r", 20932: "EUC-JP", 21866: "koi8-u", 50220: "iso-2022-jp", 50221: "csISO2022JP",
    50222: "iso-2022-jp", 50225: "iso-2022-kr", 51932: "euc-jp", 51936: "EUC-CN", 51949: "euc-kr",
    52936: "hz-gb-2312", 54936: "GB18030", 65000: "utf-7", 65001: "utf-8",
}  # fmt: skip
_NAMES.update((n, f"cp{n}") for n in (737, 858, 862, 866, 870, 875, 1047, *range(1140, 1150)))
_NAMES.update((n, f"ibm{n}") for n in (775, 850, 852, 857, 861, 869))
_NAMES.update((n, f"windows-{n}") for n in (874, 950, *range(1250, 1259)))
_NAMES.update((n, f"iso-8859-{n - 28590}") for n in (*range(28591, 28600), 28603, 28605))
_NAMES.update(
    (n, f"cp{n - 20000}")
    for n in (20277, 20278, 20280, 20284, 20285, 20297, 20420, 20833, 20838, 20871, 21025)
)


def page_name(page) -> str:
    """The name of a code page; raises when it has none."""
    try:
        return _NAMES[page]
    except KeyError:
        raise UnknownCodepageError(f"Unknown code page {page}.") from None


#: Encodings of Python that are not character sets of a mail. Some of them take time that grows with
#: the square of the length, and a file decides which charset is asked for.
_NOT_FOR_MAIL = frozenset(("idna", "punycode", "raw-unicode-escape", "unicode-escape"))


def named_text(raw, charset):
    """Text in a charset that a file names. None when Python does not know it."""
    try:
        if codecs.lookup(charset).name.replace("_", "-") in _NOT_FOR_MAIL:
            return None
        return str(raw, charset, "replace")
    except (LookupError, ValueError):
        return None


def decoder(page, override):
    """A function from the bytes of a string stream to text. Bytes without meaning give U+FFFD."""
    if override is not None:
        codecs.lookup(override)
        return lambda raw: str(raw, override, "replace")
    if page is None:
        return lambda raw: str(raw, "utf-16-le", "replace")
    if _mailslit.decode(b"", page) is not None:
        return lambda raw: _mailslit.decode(raw, page)
    name = page_name(page)
    try:
        codecs.lookup(name)
    except LookupError:
        raise UnsupportedEncodingError(f"Code page {page} is unsupported.") from None
    return lambda raw: str(raw, name, "replace")

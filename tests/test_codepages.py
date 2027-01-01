"""Every byte and every pair of bytes of every code page, against the codecs of Python."""

import itertools
import runpy

import pytest

from mailslit import _codecs, _mailslit

from cases import ROOT

GENERATOR = runpy.run_path(str(ROOT / "scripts" / "gen-codepages.py"), run_name="generator")
SINGLE, DOUBLE = GENERATOR["SINGLE"], GENERATOR["DOUBLE"]


@pytest.mark.parametrize(("page", "codec"), SINGLE.items())
def test_one_byte(page, codec):
    for byte in range(256):
        raw = bytes([byte])
        assert _mailslit.decode(raw, page) == str(raw, codec, "replace")


@pytest.mark.parametrize(("page", "codec"), DOUBLE.items())
def test_two_bytes(page, codec):
    checked = 0
    for pair in itertools.product(range(0x80, 256), range(256)):
        raw = bytes(pair)
        ours = _mailslit.decode(raw, page)
        try:
            assert ours == str(raw, codec)
            checked += 1
        except UnicodeDecodeError:
            assert "\ufffd" in ours
    assert checked > 9000


def test_wide_text():
    text = "a\u00e9\u20ac\U0001f4e7"
    for page, codec in ((1200, "utf-16-le"), (1201, "utf-16-be"), (65001, "utf-8")):
        assert _mailslit.decode(text.encode(codec), page) == text
        for end in range(len(text.encode(codec))):
            raw = text.encode(codec)[:end]
            # Python marks half a pair and the odd byte after it once, this library each.
            ours, theirs = _mailslit.decode(raw, page), str(raw, codec, "replace")
            assert ours.rstrip("\ufffd") == theirs.rstrip("\ufffd")
            assert ours.endswith("\ufffd") == theirs.endswith("\ufffd")


def test_a_file_cannot_ask_for_every_codec_of_python():
    assert _codecs.named_text(b"=C3=A9", "quopri") is None
    assert _codecs.named_text(b"x\x9cK\x04\x00\x00b\x00b", "zlib") is None
    assert _codecs.named_text(b"abc", "punycode") is None
    assert _codecs.named_text(b"abc", "a\0b") is None
    assert _codecs.named_text("\u3042".encode("euc-jp"), "EUC-JP") == "\u3042"

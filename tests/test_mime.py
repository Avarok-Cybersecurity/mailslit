"""The reader for the mail inside signed messages, against Python's ``email`` package."""

import random
import re
from email import message_from_bytes, utils
from unittest import mock

import pytest

from mailslit import _mailslit

ENDS = (b"\r\n", b"\r\n", b"\n", b"\r")
TYPES = (
    b"text/plain", b"text/html; charset=utf-8",
    b'text/plain; charset="ISO-8859-1"', b"TEXT/Plain ;x",
    b"text/plain; charset*=us-ascii'en'utf-8", b"nonsense", b"image/png; name=a.png",
    b'application/x; name="a\\"b;c.bin"; x=y', b"application/x; name*0=ab; name*1=cd.txt",
    b"application/x; name*=utf-8''%C3%A9.txt", b"application/x; name*1*=%41; name*0*=latin-1''%e9",
    b"application/x; name=<a>", b'a/b; name=""', b"a/b; name", b"a/b; =x; name = ' q '",
    b"message/rfc822", b"text/plain; name=\xc3\xa9.txt", b"a/b;name=\"=?utf-8?q?=C3=A9?=\"",
)  # fmt: skip
DISPOSITIONS = (
    b"attachment", b"inline; filename=x.txt", b'ATTACHMENT; filename="a b.txt"',
    b"attachment; filename*0*=utf-8'de'%C3; filename*1*=%A9; filename*2=.txt",
    b"attachment;\r\n filename=\"long\r\n name.txt\"", b'attachment; filename="\\\\srv\\a"',
    b"attachment; filename*=nosuch''%41", b"attachment; filename*=%41", b"; filename=y",
)  # fmt: skip
ENCODINGS = (b"base64", b"quoted-printable", b"7bit", b"8BIT", b"BASE64", b"Quoted-Printable", b"q")
BODIES = (
    b"", b"text", b"line\r\nline\r\n", b"SGVsbG8=", b"SGVs\r\nbG8h\r\n", b"SGVsbG8", b"S",
    b"SGVsb", b"S!G V-s", b"=3D=\r\nx=", b"a=C3=A9 =XY==20=\n=", b"\xc3\xa9\r\n",
    b"=\rx\ny",
    b"--b0x\r\n", b"-- b0\n", b"\n\n", b"====",
)  # fmt: skip


#: Text behind the padding of base64. Some versions of Python read on there, and others do not.
AFTER_PADDING = re.compile(r"=[^A-Za-z0-9+/]*[A-Za-z0-9+/]")


def a_mail(pick, depth=0):
    end = pick.choice(ENDS)
    lines = []
    inner = depth < 4 and pick.random() < 0.55
    if inner:
        boundary = b"b%d" % pick.randrange(6)
        kind = pick.choice((b"mixed", b"signed", b"alternative"))
        quoted = pick.choice((b'"%s"', b"%s", b'"%s "')) % boundary
        lines.append(b"Content-Type: multipart/" + kind + b"; boundary=" + quoted)
    elif pick.random() < 0.9:
        lines.append(b"content-type:" + pick.choice((b" ", b"", b"\t")) + pick.choice(TYPES))
    if pick.random() < 0.4:
        lines.append(b"Content-Disposition: " + pick.choice(DISPOSITIONS))
    if pick.random() < 0.6:
        lines.append(b"Content-Transfer-Encoding: " + pick.choice(ENCODINGS))
    pick.shuffle(lines)
    if pick.random() < 0.05:
        lines.insert(0, b"From someone")
    text = b"".join(line + end for line in lines) + (end if pick.random() < 0.95 else b"no header")
    if not inner:
        return text + pick.choice(BODIES)
    text += pick.choice((b"", b"preamble" + end))
    for _ in range(pick.randrange(1, 4)):
        text += b"--" + boundary + pick.choice((b"", b"", b" \t")) + end + a_mail(pick, depth + 1)
        text += pick.choice((end, end, end, b""))
    return text + pick.choice((b"--" + boundary + b"--" + end + b"epilogue" + end, b""))


def expected(mail):
    """What Python's package says about every part without parts."""
    level, found = [message_from_bytes(mail)], []
    while level:
        inner = []
        for part in level:
            if part.get_content_maintype() == "multipart" and part.is_multipart():
                inner += part.get_payload()
                continue
            name = part.get_param("filename", None, "content-disposition")
            name = part.get_param("name", None, "content-type") if name is None else name
            content = None
            is_base64 = str(part.get("Content-Transfer-Encoding", "")).lower() == "base64"
            # Before Python 3.12, get_payload() stumbles over a charset with a language.
            if is_base64 and AFTER_PADDING.search(str(part._payload)):
                content = mock.ANY
            elif part.get_content_maintype() != "message":
                content = part.get_payload(decode=True)
            found.append(
                (
                    part.get_content_type(),
                    part.get_content_disposition(),
                    part.get_content_charset(),
                    None if name is None else utils.collapse_rfc2231_value(name).strip(),
                    content,
                )
            )
        level = inner
    return found


def got(mail):
    found = []
    for kind, disposition, charset, name, content, _ in _mailslit.mime_parts(mail):
        if isinstance(name, tuple):
            raw, encoding = name
            try:
                name = raw.decode(encoding or "us-ascii", "replace").strip()
            except LookupError:
                name = raw.decode("latin-1").strip()
        found.append((kind, disposition, charset, name, content))
    return found


@pytest.mark.parametrize("seed", range(40))
def test_parts_are_those_of_python(seed):
    pick = random.Random(seed)
    for _ in range(200):
        mail = a_mail(pick)
        assert got(mail) == expected(mail), mail


def test_what_is_read_better():
    """Python keeps Base64 as it is when a space follows its name, and reads on behind the end."""
    spaced = b"Content-Transfer-Encoding: base64 \r\n\r\nSGVsbG8="
    assert got(spaced)[0][4] == b"Hello"
    ended = b"Content-Type: multipart/mixed; boundary=b\n\n--b\n--b--\nbehind"
    assert got(ended) == []


@pytest.mark.parametrize("text", [b"QUI=\r\nQUI=", b"QU=I=QUJD"])
def test_base64_ends_at_its_padding(text):
    mail = b"Content-Transfer-Encoding: base64\r\n\r\n" + text
    assert [content for *_, content in got(mail)] == [b"AB"]

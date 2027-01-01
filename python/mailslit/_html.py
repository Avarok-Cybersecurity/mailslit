"""HTML with the header block: as it was stored, and prepared for other programs."""

from __future__ import annotations

import base64
import codecs
import re
from typing import TYPE_CHECKING

from .exceptions import MimetypeFailureError

if TYPE_CHECKING:
    pass

_HTML = re.compile(rb"<html(?:\s[^>]*)?>")
_BODY = re.compile(rb"<body[^>]*>")
_COMMENT = re.compile(rb"<!--.*?-->", re.DOTALL)
_DECLARED = re.compile(
    rb"""<\s*(?:meta|\?xml)[^>]+(?:charset|encoding)\s*=\s*["']?([^\s"'/>;]+)""", re.I
)
_MARKS = (
    (codecs.BOM_UTF8, "utf-8"),
    (codecs.BOM_UTF32_LE, "utf-32-le"),
    (codecs.BOM_UTF32_BE, "utf-32-be"),
    (codecs.BOM_UTF16_LE, "utf-16-le"),
    (codecs.BOM_UTF16_BE, "utf-16-be"),
)
_TYPES = {
    "png": "image/png", "gif": "image/gif", "bmp": "image/bmp", "jpg": "image/jpeg",
    "jpeg": "image/jpeg", "svg": "image/svg+xml", "tif": "image/tif", "tiff": "image/tif",
}  # fmt: skip


def decoded(html):
    """The text of an HTML body, by its mark, by what it says of itself, or by what fits."""
    for mark, name in _MARKS:
        if html.startswith(mark):
            return html[len(mark) :].decode(name, "replace")
    found = _DECLARED.search(html[:4096])
    for name in (found and found[1].decode("ascii", "replace"), "utf-8", "windows-1252"):
        try:
            if name:
                return html.decode(name)
        except (UnicodeDecodeError, LookupError):
            continue
    return html.decode("windows-1252", "replace")


def completed(html):
    """The same HTML inside of the tags ``html`` and ``body``."""
    bare = _COMMENT.sub(b"", html)
    if re.search(rb"<html[\s>]", bare, re.I):
        return html
    if not re.search(rb"<body[\s>]", bare, re.I):
        html = b"<body>" + html + b"</body>"
    return b"<html>" + html + b"</html>"


def injected(html, block):
    """The block as the first thing in the body, if there is a body to be found."""
    return _BODY.sub(lambda found: found[0] + block, completed(html), count=1)


def picture_address(attachment):
    """A picture as an address that contains it."""
    kind = attachment.mimetype
    if not kind:
        ending = (attachment.name or "").rpartition(".")[2].lower()
        if ending not in _TYPES:
            raise MimetypeFailureError("Could not get the mimetype to use for htmlBodyPrepared.")
        kind = _TYPES[ending]
    return f"data:{kind};base64,{base64.b64encode(attachment.data).decode('ascii')}"


def _escaped(text):
    return text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def prepared(html, attachments):
    """HTML in one form, with the pictures of the message. Few programs need it: loaded late."""
    from . import _html_writer

    return _html_writer.prepared(html, attachments)


def with_charset(html, charset):
    from . import _html_writer

    return _html_writer.with_charset(html, charset)

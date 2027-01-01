"""HTML with the header block: as it was stored, and prepared for other programs."""

from __future__ import annotations

import base64
import codecs
import re
from html.parser import HTMLParser
from typing import TYPE_CHECKING

from .exceptions import MimetypeFailureError

if TYPE_CHECKING:
    from ._attachment_base import AttachmentBase

_HTML = re.compile(rb"<html(?:\s[^>]*)?>")
_BODY = re.compile(rb"<body[^>]*>")
_COMMENT = re.compile(rb"<!--.*?-->", re.DOTALL)
_DECLARED = re.compile(
    rb"""<\s*(?:meta|\?xml)[^>]+(?:charset|encoding)\s*=\s*["']?([^\s"'/>;]+)""", re.I
)
_CHARSET = re.compile(r"(charset\s*=\s*)[^\s;]+", re.I)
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
_EMPTY = {
    "area", "base", "br", "col", "embed", "hr", "img", "input", "keygen", "link", "menuitem",
    "meta", "param", "source", "track", "wbr", "basefont", "bgsound", "command", "frame", "image",
    "isindex", "nextid", "spacer",
}  # fmt: skip

#: Attributes that are lists of words.
_LIST = {"class", "accesskey", "dropzone"}
_LISTS = {
    "a": _LIST | {"rel", "rev"}, "link": _LIST | {"rel", "rev"}, "td": _LIST | {"headers"},
    "th": _LIST | {"headers"}, "form": _LIST | {"accept-charset"}, "object": _LIST | {"archive"},
}  # fmt: skip

#: Conditions of Outlook outside of comments, such as ``<![if !vml]>``. Versions of Python differ
#: in what they take them for, so they become ``<?if !vml?>`` before; browsers ignore both.
_CONDITION = re.compile(r"(<!--.*?-->)|<!\[([^\]>]*)\]>", re.DOTALL)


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


def _quoted(value):
    """A value in quotes; the kind that it does not contain, if there is one."""
    value = _escaped(value)
    if '"' not in value:
        return f'"{value}"'
    return f"'{value}'" if "'" not in value else '"{}"'.format(value.replace('"', "&quot;"))


class _Writer(HTMLParser):
    """Writes HTML in one form: each element closed, each attribute in quotes, no references."""

    def __init__(self, pictures) -> None:
        super().__init__(convert_charrefs=True)
        self.out: list[str] = []
        #: Where in ``out`` the first tags ``html`` and ``head`` are.
        self.places: dict[str, int] = {}
        self.names_type = False
        self._text: list[str] = []
        self._open: list[str] = []
        self._pictures = pictures

    def _end_text(self):
        text, self._text = "".join(self._text), []
        if self._open and self._open[-1] in ("script", "style"):
            self.out.append(text)
        elif text:
            blank = not text.strip(" \t\r\n\f") and "pre" not in self._open
            self.out.append(("\n" if "\n" in text else " ") if blank else _escaped(text))

    def _close(self, tag):
        """Closes the element and everything that is open inside of it."""
        while self._open:
            last = self._open.pop()
            self.out.append(f"</{last}>")
            if last == tag:
                break

    def _attributes(self, tag, attrs):
        values = {name: value or "" for name, value in attrs}
        for name in values.keys() & _LISTS.get(tag, _LIST):
            values[name] = " ".join(values[name].split())
        source = values.get("src", "")
        if tag == "img" and source.startswith("cid:") and source[4:] in self._pictures:
            values["src"] = picture_address(self._pictures[source[4:]])
        if tag == "meta":
            self.names_type |= values.get("http-equiv") == "Content-Type"
            if "charset" in values:
                values["charset"] = "utf-8"
            elif "content" in values:
                values["content"] = _CHARSET.sub(r"\1utf-8", values["content"])
        return "".join(f" {name}={_quoted(values[name])}" for name in sorted(values))

    def handle_starttag(self, tag, attrs):
        self._end_text()
        self.places.setdefault(tag, len(self.out))
        attributes = self._attributes(tag, attrs)
        if tag in _EMPTY:
            self.out.append(f"<{tag}{attributes}/>")
        else:
            self.out.append(f"<{tag}{attributes}>")
            self._open.append(tag)

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if tag not in _EMPTY:
            self._close(tag)

    def handle_endtag(self, tag):
        self._end_text()
        if tag in self._open:
            self._close(tag)

    def handle_data(self, data):
        self._text.append(data)

    def _as_it_is(self, text):
        self._end_text()
        self.out.append(text)

    def handle_comment(self, data):
        self._as_it_is(f"<!--{data}-->")

    def handle_decl(self, decl):
        self._as_it_is(f"<!{decl}>\n")

    def unknown_decl(self, data):
        self._as_it_is(f"<![{data}]]>")

    def handle_pi(self, data):
        self._as_it_is(f"<?{data}>")

    def write(self, html):
        self.feed(_CONDITION.sub(lambda found: found[1] or f"<?{found[2]}?>", html))
        self.close()
        self._end_text()
        self._close(None)


def prepared(html, attachments):
    """HTML in one form, with the pictures of the message inside of it."""
    pictures: dict[str, AttachmentBase] = {}
    for attachment in attachments:
        if attachment.cid and attachment._is_file:
            pictures.setdefault(attachment.cid, attachment)
    writer = _Writer(pictures)
    writer.write(decoded(html))
    return "".join(writer.out).encode("utf-8", "replace")


def with_charset(html, charset):
    """Says in the head of prepared HTML which encoding it is in."""
    writer = _Writer({})
    writer.write(html.decode("utf-8"))
    if writer.names_type:
        return html
    attributes = [("content", f"text/html; charset={charset}"), ("http-equiv", "Content-Type")]
    meta = "<meta{}/>".format("".join(f" {name}={_quoted(value)}" for name, value in attributes))
    if "head" in writer.places:
        writer.out.insert(writer.places["head"] + 1, meta)
    elif "html" in writer.places:
        writer.out.insert(writer.places["html"] + 1, f"<head>{meta}</head>")
    return "".join(writer.out).encode()

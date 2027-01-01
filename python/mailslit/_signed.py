"""Signed messages: one attachment that holds the whole mail as MIME."""

from __future__ import annotations

from functools import cached_property
from typing import TYPE_CHECKING

from . import _codecs, _mailslit
from ._message import MessageBase
from .attachments import Attachment, SignedAttachment
from .enums import DeencapType, ErrorBehavior
from .exceptions import StandardViolationError

if TYPE_CHECKING:
    from email.message import Message
    from typing import Any

    from .attachments import AttachmentBase

_BEFORE = (("&", "&amp;"), ("<", "&lt;"), (">", "&gt;"), ('"', "&quot;"), ("'", "&#x27;"))


class MessageSignedBase(MessageBase):
    """A message with a signature, and its content inside the attachment that carries it."""

    @cached_property
    def rawAttachments(self) -> tuple[AttachmentBase, ...]:
        return self._raw_attachments

    @cached_property
    def _parts(self):
        """The leaves of the mail, those of the outer levels first."""
        mails = [a.data for a in self.rawAttachments if isinstance(a, Attachment)]
        tolerant = self.errorBehavior & ErrorBehavior.STANDARDS_VIOLATION
        if not tolerant and (len(mails) != 1 or len(self.rawAttachments) != 1):
            raise StandardViolationError(
                "Signed messages without exactly 1 (regular) attachment constitute a violation "
                "of the standard."
            )
        return [Part(mail, *row) for mail in mails[:1] for row in _mailslit.mime_parts(mail)]

    def _start(self) -> None:
        super()._start()
        if not self.attachmentsDelayed:
            self.attachments  # noqa: B018

    @cached_property
    def attachments(self) -> tuple[AttachmentBase | SignedAttachment, ...]:
        return tuple(SignedAttachment(self, part) for part in self._parts if part.name is not None)

    def _inline(self, kind):
        return [
            part for part in self._parts if part.type == kind and part.disposition != "attachment"
        ]

    @cached_property
    def signedBody(self) -> str | None:
        parts = self._inline("text/plain")
        if not parts:
            return None
        charset = parts[-1].charset or "us-ascii"
        raw = parts[-1].content
        text = _codecs.named_text(raw, charset)
        return str(raw, "us-ascii", "replace") if text is None else text

    @cached_property
    def signedHtmlBody(self) -> bytes | None:
        parts = self._inline("text/html")
        return parts[-1].content if parts else b""

    @cached_property
    def body(self) -> str | None:
        for text in (self._text(0x1000), self.signedBody):
            if text is not None:
                return text
        return self._from_rtf(DeencapType.PLAIN)

    @cached_property
    def htmlBody(self) -> bytes | None:
        html = self._stream(0x1013, 0x0102)
        if html is not None:
            return html
        if self.signedHtmlBody:
            return self.signedHtmlBody
        if self.compressedRtf is not None:
            return self._from_rtf(DeencapType.HTML)
        if not self.body:
            return None
        text = self.body
        for character, name in _BEFORE:
            text = text.replace(character, name)
        text = text.replace("\r", "").replace("\n", "<br />")
        return f"<html><body>{text}</body></head>".encode("utf-8", "replace")


class Part:
    """A part of a mail without parts of its own."""

    def __init__(self, mail, type, disposition, charset, name, content, place) -> None:
        self.type = type
        self.disposition = disposition
        self.charset = charset
        self._mail = mail
        self._name = name
        self._content = content
        self._place = place

    @cached_property
    def message(self) -> Message:
        """The part, read by Python's package."""
        from email import message_from_bytes, policy

        start, end = self._place
        return message_from_bytes(self._mail[start:end], policy=policy.default)

    @cached_property
    def content(self) -> bytes:
        if self._content is not None:
            return self._content
        message: Any = self.message
        if message.is_multipart():  # An attached mail: a message inside the message.
            return b"".join(inner.as_bytes() for inner in message.get_payload())
        return message.get_payload(decode=True) or b""

    @cached_property
    def name(self) -> str | None:
        """The name of the file with its encoded words decoded."""
        name = self._name
        if isinstance(name, tuple):
            raw, charset = name
            try:
                name = raw.decode(charset or "us-ascii", "replace").strip()
            except LookupError:
                name = raw.decode("latin-1").strip()
        return None if name is None else _mailslit.header_field(f"X: {name}", "X")

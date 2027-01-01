"""Signed messages: one attachment that holds the whole mail as MIME."""

from __future__ import annotations

from functools import cached_property
from typing import TYPE_CHECKING

from . import _codecs, _mailslit
from ._message import MessageBase
from .attachments import Attachment, SignedAttachment
from .enums import DeencapType, ErrorBehavior
from .exceptions import LimitExceededError, StandardViolationError

if TYPE_CHECKING:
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
        from email import message_from_bytes

        mails = [a.data for a in self.rawAttachments if isinstance(a, Attachment)]
        tolerant = self.errorBehavior & ErrorBehavior.STANDARDS_VIOLATION
        if not tolerant and (len(mails) != 1 or len(self.rawAttachments) != 1):
            raise StandardViolationError(
                "Signed messages without exactly 1 (regular) attachment constitute a violation "
                "of the standard."
            )
        try:
            level, leaves = [message_from_bytes(mail) for mail in mails[:1]], []
        except RecursionError:
            raise LimitExceededError(
                "too much for this reader: parts of a mail inside parts"
            ) from None
        while level:
            inner = []
            for part in level:
                if part.get_content_maintype() == "multipart" and part.is_multipart():
                    inner += part.get_payload()
                else:
                    leaves.append(part)
            level = inner
        return leaves

    def _start(self) -> None:
        super()._start()
        if not self.attachmentsDelayed:
            self.attachments  # noqa: B018

    @cached_property
    def attachments(self) -> tuple[AttachmentBase | SignedAttachment, ...]:
        found = []
        for part in self._parts:
            name = part.get_filename()
            if name is not None:
                found.append(SignedAttachment(self, part, _content(part), _header_text(name)))
        return tuple(found)

    def _inline(self, kind):
        return [
            part
            for part in self._parts
            if part.get_content_type() == kind and part.get_content_disposition() != "attachment"
        ]

    @cached_property
    def signedBody(self) -> str | None:
        parts = self._inline("text/plain")
        if not parts:
            return None
        charset = parts[-1].get_content_charset("us-ascii")
        raw = _content(parts[-1])
        text = _codecs.named_text(raw, charset)
        return str(raw, "us-ascii", "replace") if text is None else text

    @cached_property
    def signedHtmlBody(self) -> bytes | None:
        parts = self._inline("text/html")
        return _content(parts[-1]) if parts else b""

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


def _content(part):
    if part.is_multipart():  # An attached mail: a message inside the message.
        return b"".join(inner.as_bytes() for inner in part.get_payload())
    return part.get_payload(decode=True) or b""


def _header_text(value):
    """A value of a MIME header with its encoded words decoded."""
    return _mailslit.header_field(f"X: {value}", "X")

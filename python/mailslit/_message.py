"""A message: people, dates and bodies."""

from __future__ import annotations

from enum import IntEnum
from functools import cached_property
from typing import TYPE_CHECKING

from . import _mailslit
from ._bodies import Saveable
from ._common import CommonFields
from .enums import BodyTypes, DeencapType, ErrorBehavior, RecipientType
from .exceptions import DeencapMalformedData, StandardViolationError
from .recipient import Recipient

if TYPE_CHECKING:
    import datetime
    from email.message import Message as EmailMessage
    from typing import Any


class MessageBase(Saveable, CommonFields):
    """What mails, posts, appointments and the other items have in common."""

    recipientTypeClass: type[IntEnum] = RecipientType

    def _start(self) -> None:
        self.recipients  # noqa: B018
        super()._start()

    @property
    def recipientSeparator(self) -> str:
        return self.kwargs.get("recipientSeparator", ";")

    @cached_property
    def recipients(self) -> tuple[Recipient, ...]:
        tolerant = self.errorBehavior & ErrorBehavior.STANDARDS_VIOLATION
        found = []
        for number, name in self._children("__recip_version1.0_#"):
            path = (*self._path, name)
            kind = (self._decode, self._string_type, self.recipientTypeClass)
            recipient = Recipient(self._shared, number, path, *kind)
            if recipient._properties is None and not tolerant:
                raise StandardViolationError("Recipients MUST have a property stream.")
            found.append(recipient)
        return tuple(found)

    @cached_property
    def subject(self) -> str | None:
        return self._text(0x0037)

    @cached_property
    def sender(self) -> str | None:
        return _mailslit.sender(self.headerText, self._text(0x0C1A), self._text(0x5D01))

    def _addressees(self, field, number):
        some = [r.formatted for r in self.recipients if r.type == number]
        return _mailslit.addressees(self.headerText, field, self.recipientSeparator, some)

    @cached_property
    def to(self) -> str | None:
        return self._addressees("To", 1)

    @cached_property
    def cc(self) -> str | None:
        return self._addressees("Cc", 2)

    @cached_property
    def bcc(self) -> str | None:
        return self._addressees("Bcc", 3)

    @property
    def _flags(self):
        return self._fixed(0x0E07, 0x0003, 0)

    @property
    def isRead(self) -> bool:
        return bool(self._flags & 1)

    @property
    def isSent(self) -> bool:
        return not self._flags & 8

    @cached_property
    def date(self) -> datetime.datetime | None:
        return self._fixed(0x0039, 0x0040) if self.isSent else None

    @cached_property
    def receivedTime(self) -> datetime.datetime | None:
        return self._fixed(0x0E06, 0x0040)

    @property
    def parsedDate(self) -> tuple[Any, ...] | None:
        from email.utils import parsedate

        date = self.header["Date"]
        return None if date is None else parsedate(date)

    @cached_property
    def messageId(self) -> str | None:
        found = self.headerText and _mailslit.header_field(self.headerText, "Message-Id")
        return self._text(0x1035) if found is None or not self.headerText else found

    @cached_property
    def inReplyTo(self) -> str | None:
        return self._text(0x1042)

    @cached_property
    def headerText(self) -> str | None:
        return self._text(0x007D)

    @property
    def headerInit(self) -> bool:
        return "header" in self.__dict__

    @cached_property
    def header(self) -> EmailMessage:
        """The internet headers: those that arrived, or some made from the properties."""
        from email.message import Message as EmailMessage
        from email.parser import HeaderParser
        from email.utils import format_datetime

        if self.headerText:
            first, _, rest = self.headerText.partition("\n")
            known = first.startswith("Microsoft Mail Internet Headers Version 2.0")
            return HeaderParser().parsestr(rest if known else self.headerText)
        header = EmailMessage()
        if self.date is not None:
            header["Date"] = format_datetime(self.date)
        for name, value in (
            ("From", self.sender),
            ("To", self.to),
            ("Cc", self.cc),
            ("Bcc", self.bcc),
            ("Message-Id", self.messageId),
            ("Authentication-Results", None),
        ):
            # A header is one line; a name with a line break in it would start another.
            header[name] = " ".join((value or "").splitlines())
        return header

    @property
    def headerDict(self) -> dict[str, Any]:
        header = self.header
        return {name: header[name] for name in header if name.lower() != "received"}

    @property
    def detectedBodies(self) -> BodyTypes:
        found = BodyTypes.NONE
        if self._stream(0x1000, self._string_type) is not None:
            found |= BodyTypes.PLAIN
        if self.compressedRtf is not None:
            found |= BodyTypes.RTF
        if self._stream(0x1013, 0x0102) is not None:
            found |= BodyTypes.HTML
        return found

    @cached_property
    def compressedRtf(self) -> bytes | None:
        return self._stream(0x1009, 0x0102)

    @cached_property
    def rtfBody(self) -> bytes | None:
        return _mailslit.rtf_unpack(self.compressedRtf) if self.compressedRtf else None

    @cached_property
    def _unwrapped(self):
        """Whether the RTF wraps HTML, and the HTML or text as UTF-8."""
        if self.rtfBody is None:
            return None
        try:
            return _mailslit.rtf_unwrap(self.rtfBody)
        except DeencapMalformedData:
            if self.errorBehavior & ErrorBehavior.RTFDE_MALFORMED:
                return None
            raise

    def deencapsulateBody(self, rtfBody, bodyType) -> bytes | str | None:
        """The HTML (bytes) or the text (str) that RTF wraps; None when it wraps something else."""
        convert = self.kwargs.get("deencapsulationFunc")
        if convert is not None:
            return convert(rtfBody, bodyType)
        found = self._unwrapped if rtfBody is self.rtfBody else _mailslit.rtf_unwrap(rtfBody)
        is_html = bodyType == DeencapType.HTML
        if found is None or found[0] != is_html:
            return None
        return found[1] if is_html else str(found[1], "utf-8")

    def _from_rtf(self, kind):
        return self.deencapsulateBody(self.rtfBody, kind) if self.rtfBody else None

    @cached_property
    def body(self) -> str | None:
        text = self._text(0x1000)
        return self._from_rtf(DeencapType.PLAIN) if text is None else text

    @cached_property
    def htmlBody(self) -> bytes | None:
        html = self._stream(0x1013, 0x0102)
        if html is None:
            html = self._from_rtf(DeencapType.HTML)
        if html is None and self.body:
            html = _mailslit.html_from_text(self.body)
        return html

"""The header block of a message, and its body with that block in every format."""

from __future__ import annotations

import json
import re
import warnings
from typing import TYPE_CHECKING

from . import _html, _rtf, _save
from ._msg_file import MSGFile
from ._targets import Target
from .exceptions import IncompatibleOptionsError

if TYPE_CHECKING:
    import datetime
    from collections.abc import Callable
    from typing import Any

    from .enums import SaveType

_RULE = "-" * 17
_LATER = {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "\n": "<br/>", "'": "&#x27;"}
_SPACES = re.compile("  +")


def _for_html(value):
    signs = (_LATER.get(c) or (c if ord(c) < 0x80 else f"&#{ord(c)};") for c in value)
    return _SPACES.sub(lambda found: "&nbsp;" * len(found[0]), "".join(signs))


class Saveable(MSGFile):
    """What messages can write: files, and the contents of these files."""

    if TYPE_CHECKING:  # What a message is made of; `MessageBase` reads it.

        @property
        def sender(self) -> str | None: ...
        @property
        def to(self) -> str | None: ...
        @property
        def cc(self) -> str | None: ...
        @property
        def bcc(self) -> str | None: ...
        @property
        def subject(self) -> str | None: ...
        @property
        def date(self) -> datetime.datetime | None: ...
        @property
        def body(self) -> str | None: ...
        @property
        def htmlBody(self) -> bytes | None: ...
        @property
        def rtfBody(self) -> bytes | None: ...
        @property
        def importanceString(self) -> str | None: ...

    @property
    def dateFormat(self) -> str:
        return self.kwargs.get("dateFormat", "%d %B, %Y")

    @property
    def datetimeFormat(self) -> str:
        return self.kwargs.get("datetimeFormat", "%a, %d %b %Y %H:%M:%S %z")

    @property
    def crlf(self) -> str:
        return "\r\n" if "\r\n" in (self.body or "") else "\n"

    def _written_date(self, value):
        return None if value is None else value.strftime(self.datetimeFormat)

    @property
    def headerFormatProperties(self) -> dict[str, dict[str, Any]] | None:
        """The lines of the header block, in groups; None for no such block."""
        return {
            "-basic info-": {
                "From": self.sender,
                "Sent": self._written_date(self.date),
                "To": self.to,
                "Cc": self.cc,
                "Bcc": self.bcc,
                "Subject": self.subject,
            },
            "-importance-": {"Importance": self.importanceString},
        }

    def getInjectableHeader(
        self, prefix: str, joinStr: str, suffix: str, formatter: Callable[[str, str], str]
    ) -> str:
        """The header block in any format: one ``joinStr`` between lines, two between groups."""
        groups = []
        for lines in (self.headerFormatProperties or {}).values():
            group = []
            for name, value in lines.items():
                value, always = value if isinstance(value, tuple) else (value, False)
                if value or always:
                    group.append(formatter(name, str(value or "")))
            if group:
                groups.append(joinStr.join(group))
        return prefix + (joinStr * 2).join(groups) + suffix

    @property
    def htmlInjectableHeader(self) -> str:
        if self.headerFormatProperties is None:
            return ""
        return self.getInjectableHeader(
            '<div id="injectedHeader"><div><p class="MsoNormal">',
            "<br/>",
            "<o:p></o:p></p></div></div>",
            lambda name, value: (
                f"<b>{name}:</b>&nbsp;{_for_html(value.replace(chr(13) + chr(10), chr(10)))}"
            ),
        )

    @property
    def rtfPlainInjectableHeader(self) -> bytes:
        return _rtf.plain_block(self) if self.headerFormatProperties is not None else b""

    @property
    def rtfEncapInjectableHeader(self) -> bytes:
        return _rtf.html_block(self) if self.headerFormatProperties is not None else b""

    @property
    def htmlBodyPrepared(self) -> bytes | None:
        """The HTML in one form, with the pictures of the message inside of it."""
        if not self.htmlBody:
            return self.htmlBody
        from . import _html_writer

        return _html_writer.prepared(self.htmlBody, self.attachments)

    def injectHtmlHeader(self, prepared: bool = False) -> bytes:
        if not self.htmlBody:
            raise AttributeError("Cannot inject the HTML header without an HTML body attribute.")
        html = self.htmlBodyPrepared if prepared else self.htmlBody
        if not html:
            raise AttributeError("Cannot find a prepared HTML body to inject into.")
        return _html.injected(html, self.htmlInjectableHeader.encode("ascii"))

    def injectRtfHeader(self) -> bytes:
        return _rtf.injected(self, self.rtfBody)

    def getSaveBody(self, **_: Any) -> bytes:
        """The content of ``message.txt``."""
        end = self.crlf
        header = ""
        if self.headerFormatProperties is not None:
            header = self.getInjectableHeader(
                "", end, f"{end}{_RULE}{end}{end}", lambda name, value: f"{name}: {value}"
            )
        return (header + (self.body or "")).encode("utf-8", "replace")

    def getSaveHtmlBody(
        self, preparedHtml: bool = False, charset: str | None = "utf-8", **_: Any
    ) -> bytes:
        """The content of ``message.html``."""
        if not self.htmlBody:
            return b""
        if self.headerFormatProperties is None:
            html = (self.htmlBodyPrepared if preparedHtml else self.htmlBody) or b""
        else:
            html = self.injectHtmlHeader(preparedHtml)
        if not (preparedHtml and charset):
            return html
        from . import _html_writer

        return _html_writer.with_charset(html, charset)

    def getSaveRtfBody(self, **_: Any) -> bytes:
        """The content of ``message.rtf``."""
        return self.injectRtfHeader()

    def getSavePdfBody(
        self,
        wkPath: Any = None,
        wkOptions: Any = None,
        wkAllowExternalFiles: bool = False,
        fonts: list[str] | None = None,
        **_: Any,
    ) -> bytes:
        """The content of ``message.pdf``, drawn without another program.

        ``fonts`` are files to use in place of the fonts of the system. The options that begin
        with ``wk`` are for a program that is not used here.
        """
        if wkPath or wkOptions or wkAllowExternalFiles:
            warnings.warn(
                "mailslit draws PDF files itself: wkPath, wkOptions and wkAllowExternalFiles "
                "have no effect, and nothing is loaded from outside",
                stacklevel=2,
            )
        from ._pdf import draw

        return draw(self, fonts)

    def _json_values(self) -> dict[str, Any]:
        return {
            "from": self.sender,
            "to": self.to,
            "cc": self.cc,
            "bcc": self.bcc,
            "subject": self.subject,
            "date": self._written_date(self.date),
            "body": self.body,
        }

    def getJson(self) -> str:
        return json.dumps(self._json_values())

    def _header_file(self):
        if self.headerText:
            return self.headerText.encode("utf-8", "replace")
        names = ("From", "To", "Cc", "Bcc", "Subject", "Date", "Message-ID")
        values = {**dict(self.header.items()), "Subject": str(self.subject)}
        found = {name.lower(): value for name, value in values.items()}
        return "".join(f"{n}: {found.get(n.lower()) or ''}\n" for n in names).encode()

    @property
    def defaultFolderName(self) -> str:
        return _save.default_folder_name(self)

    def save(self, **options: Any) -> tuple[SaveType, str | None]:
        """Writes the message and its attachments into a new folder, and tells where."""
        if options.get("raw") and options.get("zip"):
            raise IncompatibleOptionsError("The options `raw` and `zip` are incompatible.")
        with Target(options) as target:
            return self._save_to(target, options)

    def _save_to(self, target, options):
        return _save.save_message(self, target, options)

    def saveRaw(self, path: Any) -> None:
        """Writes ``raw.zip`` with every stream of the message into this folder."""
        from . import _raw

        _raw.save(self, path)

    def asEmailMessage(self) -> Any:
        """The message as one of Python's package ``email``."""
        from ._email import as_email

        return as_email(self)

    def dump(self) -> None:
        """Prints the message."""
        print(type(self).__name__)
        print(f"Subject: {self.subject}")
        if self.date is not None:
            print(f"Date: {self._written_date(self.date)}")
        print("Body:")
        print(self.body)

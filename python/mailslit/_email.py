"""A message as one of Python's package ``email``."""

from __future__ import annotations

import contextlib
import email.policy
from email.message import EmailMessage

_LAST = ("to", "cc", "bcc")


def _line(value):
    return " ".join(str(value or "").splitlines())


def as_email(message):
    policy = email.policy.default
    mail = EmailMessage(policy)
    header = message.header
    for name in dict.fromkeys(header.keys()):
        if name.lower() not in (
            "content-type",
            "mime-version",
            "content-transfer-encoding",
            *_LAST,
        ):
            for value in header.get_all(name):
                with contextlib.suppress(ValueError):  # A second From, or a name that is none.
                    mail[name] = _line(value)
    if not message.headerText:
        # After the sender, where programs look for it.
        mail["Subject"] = _line(message.subject)
    for name in ("To", "Cc", "Bcc"):
        mail[name] = _line(getattr(message, name.lower()))
    _fill(mail, message)
    return mail


def _fill(mail, message):
    mail.make_mixed()
    related = EmailMessage(mail.policy)
    related.make_related()
    texts = EmailMessage(mail.policy)
    texts.make_alternative()
    if message.body is not None:
        texts.add_alternative(
            message.body, subtype="plain", charset="utf-8", cte="quoted-printable"
        )
    if message.htmlBodyPrepared is not None:
        html = message.htmlBodyPrepared.decode("utf-8")
        texts.add_alternative(html, subtype="html", charset="utf-8", cte="quoted-printable")
    related.attach(texts)
    for attachment in message.attachments:
        _attach(related, attachment)
    mail.attach(related)


def _attach(related, attachment):
    try:
        data = attachment.data
    except NotImplementedError:
        return
    if data is None:
        return
    if hasattr(data, "asEmailMessage"):
        related.attach(as_email(data))
        return
    kind, _, subkind = (attachment.mimetype or "").partition(";")[0].strip().partition("/")
    if not (kind.isalnum() and subkind) or kind in ("multipart", "message"):
        kind, subkind = "application", "octet-stream"
    part = EmailMessage(related.policy)
    part.set_content(data, maintype=kind, subtype=_line(subkind), cid=_line(attachment.cid) or None)
    place = "inline" if attachment.hidden else "attachment"
    part.add_header("Content-Disposition", place, filename=_line(attachment.getFilename()))
    related.attach(part)

"""Saving: what is written, in which order, and under which names."""

from __future__ import annotations

import json
import os
from typing import TYPE_CHECKING

from ._targets import Target, checked, cleaned, shortened
from .enums import SaveType
from .exceptions import DataNotFoundError, IncompatibleOptionsError

if TYPE_CHECKING:
    from typing import Any

_FORMATS = ("json", "raw", "html", "rtf", "attachmentsOnly", "pdf")
_MISSING = {
    "txt": "Plain text body could not be found.",
    "html": "Could not find the htmlBody.",
    "rtf": "Could not find the rtfBody.",
    "pdf": "Count not find the htmlBody to convert to pdf.",
}
_ATTRIBUTES = {"txt": "body", "html": "htmlBody", "rtf": "rtfBody", "pdf": "htmlBody"}
_FOLDER_NAME = 40
_FILE_NAME = 256


def _body_kind(message, options):
    """The extension of the body file; None for no such file."""
    asked = [name for name in _FORMATS if options.get(name)]
    fallback = options.get("allowFallback")
    if "rtf" in asked and not fallback and message.rtfBody is None:
        raise DataNotFoundError(_MISSING["rtf"])
    if len(asked) > 1:
        raise IncompatibleOptionsError(
            "Only one of the following options may be used at a time: json, raw, html, rtf, "
            "attachmentsOnly, pdf."
        )
    asked = asked[0] if asked else "txt"
    if asked == "attachmentsOnly":
        return None
    source = "txt" if asked in ("json", "raw") else asked
    tries = [source]
    if fallback:
        order = ("html", "rtf", "txt")
        tries += order[order.index(source) + 1 :] if source in order else ("html", "rtf", "txt")
    for kind in tries:
        if getattr(message, _ATTRIBUTES[kind]) is not None:
            return asked if kind == source else kind
    if options.get("skipBodyNotFound"):
        return asked if asked in ("json", "raw") else "txt"
    if fallback:
        raise DataNotFoundError("Could not find a valid body using current options.")
    raise DataNotFoundError(_MISSING[source])


def _folder_name(message, options):
    name = options.get("customFilename")
    if name:
        name = cleaned(checked(name))
    elif options.get("useMsgFilename"):
        source = message._shared.filename
        if not source:
            raise ValueError(
                ":param useMsgFilename: is only available if you are using an MSG file on the "
                "disk or have provided a filename."
            )
        name = cleaned(os.path.splitext(os.path.basename(source))[0])
    else:
        name = message.defaultFolderName
    return name[: options.get("maxNameLength", _FOLDER_NAME)].strip()


def default_folder_name(message):
    date = message.parsedDate
    date = "00-00-00_0000" if date is None else "{:04}-{:02}-{:02}_{:02}{:02}".format(*date)
    subject = cleaned(message.subject) if message.subject else "[No subject]"
    return f"{date} {subject}".rstrip()


def save_message(message, target, options):
    kind = _body_kind(message, options)
    folder = target.inner(_folder_name(message, options))
    found = SaveType.FOLDER, str(folder.path)
    if kind == "raw":
        message.saveRaw(folder.path)
        return found
    if kind is not None:
        folder.reserved.add(f"message.{kind}")
    if options.get("saveHeader"):
        folder.put("header.txt", message._header_file())
    # A name for the folder is not one for the files.
    inner = {name: value for name, value in options.items() if name != "customFilename"}
    saved = None if options.get("skipAttachments") else _save_all(message, folder, inner)
    if kind is not None:
        folder.put(f"message.{kind}", _body_file(message, kind, options, saved, folder.allowance))
    return found


def _save_all(message, folder, options):
    paths = []
    for attachment in message.attachments:
        if not (options.get("skipHidden") and attachment.hidden):
            kind, path = attachment._save_to(folder, options)
            if kind != SaveType.NONE:
                paths.append(path)
    return paths


def _body_file(message, kind, options, saved, allowance):
    if kind == "html":
        prepared = options.get("preparedHtml", False)
        return message.getSaveHtmlBody(prepared, options.get("charset", "utf-8"))
    if kind == "rtf":
        return message.getSaveRtfBody()
    if kind == "pdf":
        return message.getSavePdfBody(**options, _allowance=allowance)
    if kind == "json":
        values = json.loads(message.getJson())
        if saved is not None:
            values["attachments"] = saved
        return json.dumps(values).encode()
    return message.getSaveBody()


def save_file(target, attachment, data, options, name=None):
    """Writes one attachment."""
    custom = options.get("customFilename")
    name = cleaned(checked(custom) if custom else name or attachment.getFilename(**options))
    name = shortened(name, options.get("maxNameLength", _FILE_NAME))
    return SaveType.FILE, target.add(name, data, bool(options.get("overwriteExisting")))


def save_embedded(target, attachment, options):
    """Writes an embedded message: as a folder of its own, or as a file."""
    if options.get("skipEmbedded"):
        return SaveType.NONE, None
    message = attachment.data
    if options.get("extractEmbedded"):
        if not (options.get("customFilename") or attachment.name):
            options = {**options, "customFilename": f"{message.defaultFolderName}.msg"}
        return save_file(target, attachment, message.exportBytes(), options)
    return message._save_to(target, options)


class SavedAttachment:
    """How attachments are saved. Each kind tells by ``_save_to`` what it writes."""

    _NOT_SAVED = ""

    def save(self, **options: Any) -> tuple[SaveType, str | None]:
        """Writes the attachment and tells where. The name that it carries is made safe first."""
        with Target(options) as target:
            return self._save_to(target, options)

    def _save_to(self, target, options):
        if options.get("skipNotImplemented"):
            return SaveType.NONE, None
        raise NotImplementedError(self._NOT_SAVED)

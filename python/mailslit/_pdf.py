"""The message as a PDF file."""

from __future__ import annotations

import warnings

from . import _html, _mailslit


class MissingFontWarning(UserWarning):
    """Characters for which no font was found: empty boxes stand in their places."""


def _script(character):
    """The writing that a character belongs to, by its name in Unicode."""
    import unicodedata

    if unicodedata.category(character)[0] != "L":
        return "symbols and emoji"
    word = unicodedata.name(character, "other").partition(" ")[0].partition("-")[0]
    return {"CJK": "Chinese", "HIRAGANA": "Japanese", "KATAKANA": "Japanese"}.get(
        word, word.capitalize()
    )


def draw(message, fonts=None):
    pictures = {}
    for attachment in message.attachments:
        if attachment.cid and attachment._is_file:
            pictures.setdefault(f"cid:{attachment.cid}", attachment.data)
    date = message.date
    html = _html.decoded(message.htmlBody) if message.htmlBody else ""
    fonts = None if fonts is None else [str(font) for font in fonts]
    created = date.strftime("%Y%m%d%H%M%S") if date and date.year >= 1970 else None
    header = "" if message.headerFormatProperties is None else message.htmlInjectableHeader
    file, missing = _mailslit.html_to_pdf(html, header, pictures, fonts, message.subject, created)
    if missing:
        scripts = ", ".join(sorted({_script(character) for character in missing}))
        warnings.warn(
            f"no font was found for {len(missing)} characters ({scripts}): the PDF file shows "
            "empty boxes in their places. `fonts=[...]` names font files to use.",
            MissingFontWarning,
            stacklevel=4,
        )
    return file

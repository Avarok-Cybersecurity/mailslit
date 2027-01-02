"""The message as a PDF file."""

from __future__ import annotations

import warnings

from . import _html, _mailslit


class MissingFontWarning(UserWarning):
    """Characters for which no font was found: empty boxes stand in their places."""


class PictureTooLargeWarning(UserWarning):
    """Pictures that were left out of a PDF file: words stand in their places."""

    def __init__(self, count) -> None:
        super().__init__(
            f"left out of the PDF file: {count} picture{'s' * (count != 1)} with more pixels than "
            "a mail may hold, or than the data of the picture can"
        )
        #: How many different pictures.
        self.count = count


class Allowance:
    """How many pixels the pictures of a mail may unpack, with those of all mails in it."""

    def __init__(self) -> None:
        self.left = _mailslit.picture_allowance()


def _script(character):
    """The writing that a character belongs to, by its name in Unicode."""
    import unicodedata

    if unicodedata.category(character)[0] != "L":
        return "symbols and emoji"
    word = unicodedata.name(character, "other").partition(" ")[0].partition("-")[0]
    return {"CJK": "Chinese", "HIRAGANA": "Japanese", "KATAKANA": "Japanese"}.get(
        word, word.capitalize()
    )


def draw(message, fonts, allowance):
    pictures = {}
    for attachment in message.attachments:
        if attachment.cid and attachment._is_file:
            pictures.setdefault(f"cid:{attachment.cid}", attachment.data)
    date = message.date
    html = _html.decoded(message.htmlBody) if message.htmlBody else ""
    fonts = None if fonts is None else [str(font) for font in fonts]
    created = date.strftime("%Y%m%d%H%M%S") if date and date.year >= 1970 else None
    header = "" if message.headerFormatProperties is None else message.htmlInjectableHeader
    file, missing, too_large, allowance.left = _mailslit.html_to_pdf(
        html, header, pictures, fonts, message.subject, created, allowance.left
    )
    if too_large:
        warnings.warn(PictureTooLargeWarning(too_large), stacklevel=4)
    if missing:
        scripts = ", ".join(sorted({_script(character) for character in missing}))
        warnings.warn(
            f"no font was found for {len(missing)} characters ({scripts}): the PDF file shows "
            "empty boxes in their places. `fonts=[...]` names font files to use.",
            MissingFontWarning,
            stacklevel=4,
        )
    return file

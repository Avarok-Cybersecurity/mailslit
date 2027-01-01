"""The widths of the standard fonts in a PDF file are those of free fonts made to the same measures.

python pdf_widths.py LIBERATION_DIRECTORY PDF
"""

import pathlib
import sys

import pypdf
from fontTools.ttLib import TTFont

FILES = {
    "Helvetica": "LiberationSans-Regular",
    "Helvetica-Bold": "LiberationSans-Bold",
    "Helvetica-Oblique": "LiberationSans-Italic",
    "Helvetica-BoldOblique": "LiberationSans-BoldItalic",
    "Times-Roman": "LiberationSerif-Regular",
    "Times-Bold": "LiberationSerif-Bold",
    "Times-Italic": "LiberationSerif-Italic",
    "Times-BoldItalic": "LiberationSerif-BoldItalic",
    "Courier": "LiberationMono-Regular",
}
# The macron and the middle dot are narrower in the standard fonts than in the free ones.
OTHER = {0xAF, 0xB7}
INVISIBLE = {0x7F, 0xAD}


def main(directory, document):
    fonts = pypdf.PdfReader(document).pages[0]["/Resources"]["/Font"]
    checked = 0
    for font in (entry.get_object() for entry in fonts.values()):
        name = font["/BaseFont"][1:] if "/BaseFont" in font else ""
        if name not in FILES:
            continue
        file = TTFont(pathlib.Path(directory) / f"{FILES[name]}.ttf")
        glyphs, units = file.getBestCmap(), file["head"].unitsPerEm
        for code in range(32, 256):
            character = bytes([code]).decode("cp1252", "ignore")
            if (
                not character
                or ord(character) not in glyphs
                or code in OTHER
                or code in (0x7F, 0xAD)
            ):
                continue
            theirs = file["hmtx"][glyphs[ord(character)]][0] * 1000 / units
            ours = font["/Widths"][code - 1]
            if abs(theirs - ours) > 1:
                sys.exit(f"{name}: {character!r} has {ours}, not {theirs:.0f}")
            checked += 1
    print(f"{checked} widths are right")
    sys.exit(0 if checked > 1500 else "too few fonts were found")


if __name__ == "__main__":
    main(*sys.argv[1:])

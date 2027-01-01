"""Draws the two small fonts of crates/pdf-pages/tests/data: squares, as TrueType and as OpenType.

pip install fonttools==4.69.1; python scripts/gen-font-fixtures.py
"""

import pathlib

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/pdf-pages/tests/data"
ORDER = [".notdef", "A", "B", "face"]
WIDTHS = {".notdef": 500, "A": 600, "B": 600, "face": 700}


def square(pen, left, bottom, size):
    pen.moveTo((left, bottom))
    for point in [(left, bottom + size), (left + size, bottom + size), (left + size, bottom)]:
        pen.lineTo(point)
    pen.closePath()


def build(compact):
    font = FontBuilder(1000, isTTF=not compact)
    font.setupGlyphOrder(ORDER)
    font.setupCharacterMap({0x41: "A", 0x42: "B", 0x1F600: "face"})
    glyphs = {}
    for name in ORDER:
        pen = T2CharStringPen(WIDTHS[name], None) if compact else TTGlyphPen(glyphs)
        if name == "A":
            square(pen, 50, 0, 500)
        elif name == "B" and compact:
            square(pen, 50, 0, 200)
            square(pen, 50, 300, 200)
        elif name == "B":
            pen.addComponent("A", (0.4, 0, 0, 0.4, 0, 0))
            pen.addComponent("A", (0.4, 0, 0, 0.4, 0, 300))
        elif name == "face":
            square(pen, 100, 100, 500)
        glyphs[name] = pen.getCharString() if compact else pen.glyph()
    if compact:
        font.setupCFF("Squares", {"FullName": "Squares"}, glyphs, {})
    else:
        font.setupGlyf(glyphs)
    font.setupHorizontalMetrics({name: (width, 50) for name, width in WIDTHS.items()})
    font.setupHorizontalHeader(ascent=800, descent=-200)
    font.setupNameTable({"familyName": "Squares", "styleName": "Regular"})
    font.setupOS2()
    font.setupPost()
    font.font["head"].created = font.font["head"].modified = 0
    font.font.recalcTimestamp = False
    font.save(OUT / ("squares.otf" if compact else "squares.ttf"))


if __name__ == "__main__":
    build(False)
    build(True)

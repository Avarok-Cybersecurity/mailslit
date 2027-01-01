"""Draws the sample page with three readers and measures whether bold is bold and italic is slanted.

The standard fonts are named in the file and not embedded: what is seen depends on the reader.
"""

import pathlib
import subprocess
import sys
import tempfile

import pypdfium2
from PIL import Image

WORD = "Hamburgefonts"
SCALE = 4
NAMES = ["regular", "bold", "italic", "bold italic"]


def drawings(path, folder):
    yield "PDFium", pypdfium2.PdfDocument(path)[0].render(scale=SCALE).to_pil()
    dots = str(72 * SCALE)
    subprocess.run(["pdftoppm", "-r", dots, "-png", path, f"{folder}/poppler"], check=True)
    yield "Poppler", Image.open(next(pathlib.Path(folder).glob("poppler*.png")))
    target = f"{folder}/mupdf.png"
    subprocess.run(["mutool", "draw", "-r", dots, "-o", target, path, "1"], check=True)
    yield "MuPDF", Image.open(target)


def places(path):
    """The boxes of the sample word, from the top: four styles of each of three designs."""
    page = pypdfium2.PdfDocument(path)[0]
    text, height = page.get_textpage(), page.get_height()
    search, boxes = text.search(WORD), []
    while found := search.get_next():
        sides = [text.get_charbox(found[0] + at) for at in range(found[1])]
        left, right = min(side[0] for side in sides), max(side[2] for side in sides)
        bottom, top = min(side[1] for side in sides), max(side[3] for side in sides)
        boxes.append(
            [SCALE * side for side in (left - 1, height - top, right + 1, height - bottom)]
        )
    return sorted(boxes, key=lambda box: box[1])


def rows(picture, box):
    part = picture.convert("L").crop([round(side) for side in box])
    width, height = part.size
    data = part.tobytes()
    return [[255 - dot for dot in data[row * width : (row + 1) * width]] for row in range(height)]


def slant(part):
    """The shift per row, in hundredths, with which upright strokes come to stand in one column."""

    def sharpness(shift):
        columns = {}
        for row, dots in enumerate(part):
            for column, dark in enumerate(dots):
                at = column + row * shift // 100
                columns[at] = columns.get(at, 0) + dark
        return sum(dark * dark for dark in columns.values())

    return max(range(-10, 40, 2), key=sharpness)


def main():
    path, faults = sys.argv[1], []
    boxes = places(path)
    assert len(boxes) == 12, f"{len(boxes)} sample lines"
    with tempfile.TemporaryDirectory() as folder:
        for reader, picture in drawings(path, folder):
            for design, first in (("Helvetica", 0), ("Times", 4), ("Courier", 8)):
                parts = [rows(picture, box) for box in boxes[first : first + 4]]
                ink = [sum(map(sum, part)) for part in parts]
                slants = [slant(part) for part in parts]
                print(
                    f"{reader} {design}: ink {[round(i / ink[0], 2) for i in ink]} slant {slants}"
                )
                for at in range(4):
                    if at % 2 and ink[at] < 1.15 * ink[at - 1]:
                        faults.append(f"{reader}: {design} {NAMES[at]} is not bold")
                    if (slants[at] > 8) != (at > 1):
                        faults.append(f"{reader}: {design} {NAMES[at]} has the slant {slants[at]}")
    print("\n".join(faults))
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()

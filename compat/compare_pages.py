"""Compares the pages of two outputs of pages.py and puts them next to each other as pictures.

    python compare_pages.py THEIRS OURS PICTURES

The two are not meant to be equal: wkhtmltopdf is a browser, mailslit has a small layout of its
own. This counts how far they are apart. It fails when mailslit cannot draw a mail that the other
one draws, or when letters are missing in a mail that is not named here.
"""

import collections
import json
import pathlib
import statistics
import sys

import pypdfium2
import pypdfium2.raw as pdfium
from PIL import Image

WIDTH = 620
SHOWN_PAGES = 3
#: Mails in which letters are missing, and why.
OTHER_LETTERS = {
    "HTMLBodyBinary_CP1251.msg": "wkhtmltopdf reads another code page than the mail has",
    "tst_unicode.msg": "text in the code page that the RTF names",
    "attachment_msg_inlineImg.msg": "an arrow of the font Wingdings, which is a letter without it",
}


def words_of(page):
    """Every word of a page with its left edge as a part of the width of the page."""
    text, wide = page.get_textpage(), page.get_width()
    word, left = "", 0.0
    for at in range(text.count_chars()):
        sign = chr(pdfium.FPDFText_GetUnicode(text, at))
        if sign.isalnum():
            left = left if word else text.get_charbox(at)[0] / wide
            word += sign
        elif word:
            yield word, left
            word = ""
    if word:
        yield word, left


def pictures_of(page):
    kinds = [pdfium.FPDF_PAGEOBJ_IMAGE]
    return sum(1 for _ in page.get_objects(filter=kinds))


def read(path):
    with pypdfium2.PdfDocument(path) as document:
        pages = list(document)
        words = [word for page in pages for word in words_of(page)]
        return {"pages": len(pages), "words": words, "pictures": sum(map(pictures_of, pages))}


def missing(left, right):
    """Characters of the words in ``left`` that ``right`` does not have."""
    rest = collections.Counter("".join(word for word, _ in left))
    rest.subtract("".join(word for word, _ in right))
    return sum(count for count in rest.values() if count > 0)


def shift(left, right):
    """The median distance of the left edges of the words that both have once."""
    sides = []
    for words in (left, right):
        count = collections.Counter(word for word, _ in words)
        sides.append({word: at for word, at in words if count[word] == 1})
    both = sides[0].keys() & sides[1].keys()
    found = [abs(sides[0][word] - sides[1][word]) for word in both]
    return round(100 * statistics.median(found), 1) if found else 0.0


def drawn(path):
    with pypdfium2.PdfDocument(path) as document:
        for page in list(document)[:SHOWN_PAGES]:
            yield page.render(scale=WIDTH / page.get_width()).to_pil().convert("RGB")


def side_by_side(theirs, ours, target):
    columns = [list(drawn(theirs)), list(drawn(ours))]
    high = max(sum(page.height + 8 for page in column) for column in columns)
    sheet = Image.new("RGB", (2 * WIDTH + 24, high), (90, 90, 90))
    for number, column in enumerate(columns):
        top = 0
        for page in column:
            sheet.paste(page, (number * (WIDTH + 24), top))
            top += page.height + 8
    sheet.save(target)


def main(theirs, ours, pictures):
    theirs, ours, pictures = map(pathlib.Path, (theirs, ours, pictures))
    pictures.mkdir()
    rows, faults = [], []
    before = {row["mail"]: row for row in json.loads((theirs / "rows.json").read_text())}
    for row in json.loads((ours / "rows.json").read_text()):
        mail, other = row["mail"], before.get(row["mail"], {"error": "no HTML"})
        if "error" in row and "error" in other:
            continue
        if "error" in row:
            faults.append(f"{mail}: {row['error']}")
            continue
        if "error" in other:
            rows.append({"mail": mail, "theirs": other["error"]})
            continue
        left, right = read(theirs / f"{mail}.pdf"), read(ours / f"{mail}.pdf")
        rows.append(
            {
                "mail": mail,
                "pages": [left["pages"], right["pages"]],
                "signs": sum(len(word) for word, _ in left["words"]),
                "missing": missing(left["words"], right["words"]),
                "more": missing(right["words"], left["words"]),
                "pictures": [left["pictures"], right["pictures"]],
                "shift": shift(left["words"], right["words"]),
                "ms": [other["ms"], row["ms"]],
            }
        )
        side_by_side(theirs / f"{mail}.pdf", ours / f"{mail}.pdf", pictures / f"{mail}.png")
    (pictures / "rows.json").write_text(json.dumps(rows, indent=1))
    faults += [
        f"{row['mail']}: {row['missing']} letters are missing"
        for row in rows
        if row.get("missing") and not row["mail"].endswith(tuple(OTHER_LETTERS))
    ]
    return report(rows, faults)


def report(rows, faults):
    both = [row for row in rows if "pages" in row]
    for name, test in (
        ("the same number of pages", lambda row: row["pages"][0] == row["pages"][1]),
        ("every letter and digit", lambda row: not row["missing"]),
        ("the same number of pictures", lambda row: row["pictures"][0] == row["pictures"][1]),
        ("words within 2 % of the width", lambda row: row["shift"] <= 2),
        ("words within 10 % of the width", lambda row: row["shift"] <= 10),
    ):
        print(f"{sum(map(test, both))} of {len(both)}: {name}")
    print(f"only mailslit: {len(rows) - len(both)}")
    for side, name in enumerate(("wkhtmltopdf", "mailslit")):
        times = sorted(row["ms"][side] for row in both)
        print(f"{name}: {sum(times):.0f} ms in all, slowest {times[-1]:.0f} ms")
    by_distance = sorted(both, key=lambda row: (row["missing"], row["shift"]), reverse=True)
    for row in by_distance[:25]:
        print(json.dumps(row))
    print("\n".join(faults))
    return bool(faults) or not both


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))

"""Opens PDF files with independent readers: qpdf, Poppler, MuPDF, PDFium and pypdf.

    python pdf_readers.py [--text FILE] PDF...

Each reader has to find no fault and has to draw something on every page that holds text. With
--text, each line of that file has to be in the text that the readers give for the first document.
"""

import argparse
import logging
import pathlib
import re
import subprocess
import sys
import tempfile
import unicodedata

import pypdf
import pypdfium2


def run(*command):
    done = subprocess.run(command, capture_output=True, text=True, timeout=120, check=False)
    return done.returncode, done.stdout, done.stderr.strip()


def faults(path):
    """What the programs complain about, one line each."""
    for command in (["qpdf", "--check", path], ["pdfinfo", path], ["pdftotext", path, "-"]):
        code, _, complaint = run(*command)
        if code or complaint:
            yield f"{command[0]}: {code} {complaint[:200]}"
    with tempfile.TemporaryDirectory() as directory:
        code, _, complaint = run("mutool", "draw", "-r", "40", "-o", f"{directory}/%d.png", path)
        # Ubuntu builds the program without colour profiles, and it says so each time.
        complaint = complaint.replace("warning: ICC support is not available", "")
        if code or "error" in complaint or "warning" in complaint:
            yield f"mutool: {code} {complaint[:200]}"
    document = pypdfium2.PdfDocument(path)
    for number, page in enumerate(document):
        if (
            page.get_textpage().count_chars()
            and page.render(scale=0.5).to_pil().getextrema() == ((255, 255),) * 3
        ):
            yield f"PDFium: page {number + 1} is empty"


def texts(path):
    yield "Poppler", run("pdftotext", "-layout", path, "-")[1]
    yield "MuPDF", run("mutool", "draw", "-F", "txt", path)[1]
    document = pypdfium2.PdfDocument(path)
    yield "PDFium", "\n".join(page.get_textpage().get_text_range() for page in document)
    yield (
        "pypdf",
        "\n".join(page.extract_text() for page in pypdf.PdfReader(path, strict=True).pages),
    )


def simple(text):
    """Without spaces and marks of direction, and with letters and their accents in one form."""
    text = unicodedata.normalize("NFC", text)
    return "".join(c for c in text if not c.isspace() and unicodedata.category(c) != "Cf")


# Arabic draws lam and alef as one sign; readers disagree on which of the two they name first.
PAIR = re.compile("\u0644\u0627|\u0627\u0644")


def orders(reader, line):
    """The orders in which a reader may give a line: as it is read, and, if it runs from right to
    left, for some also with its words as they stand on the page, each word being right."""
    if not any(unicodedata.bidirectional(c) in ("R", "AL") for c in line):
        return {simple(line)}
    words = [PAIR.sub("&", simple(word)) for word in re.sub(r"[()]", "", line).split()]
    logical = "".join(words)
    return {logical, *(["".join(reversed(words))] if reader in ("MuPDF", "pypdf") else [])}


def finds(reader, text, line):
    bare = PAIR.sub("&", re.sub(r"[()]", "", text))
    return any(order in text or order in bare for order in orders(reader, line))


def leftward(text):
    """What a reader gave for the lines that run from right to left, for the report of a fault."""
    found = (line for line in text.splitlines() if re.search("[\u0590-\u06ff\ufb1d-\ufefc]", line))
    return " | ".join(ascii(line) for line in found)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--text", type=pathlib.Path)
    parser.add_argument("files", nargs="+")
    arguments = parser.parse_args()
    complaints = []
    logging.getLogger("pypdf").setLevel(logging.ERROR)
    for path in arguments.files:
        complaints += [f"{pathlib.Path(path).name}: {fault}" for fault in faults(path)]
    if arguments.text:
        lines = arguments.text.read_text("utf-8").splitlines()
        for reader, text in texts(arguments.files[0]):
            found = simple(text)
            missing = [line for line in lines if not finds(reader, found, line)]
            print(f"{reader}: {len(lines) - len(missing)} of {len(lines)} lines found")
            complaints += [f"{reader} does not find {line!r}" for line in missing]
            complaints += [f"{reader} has {leftward(text)}"] * bool(missing)
    print("\n".join(complaints[:40]))
    print(f"{len(arguments.files)} files, {len(complaints)} faults")
    sys.exit(1 if complaints else 0)


if __name__ == "__main__":
    main()

"""Draws the HTML of every mail of a directory as PDF, with one of the two packages.

    python pages.py extract_msg|mailslit DIRECTORY OUTPUT

extract-msg gives the HTML to wkhtmltopdf. It removes all addresses from the network before that,
and mailslit has no code for the network, so nothing is fetched on either side.
"""

import importlib
import json
import logging
import pathlib
import sys
import time
import warnings


def main(package, directory, output):
    warnings.simplefilter("ignore")
    logging.disable()
    package, output = importlib.import_module(package), pathlib.Path(output)
    output.mkdir()
    rows = []
    for path in sorted(pathlib.Path(directory).iterdir()):
        row = {"mail": path.name}
        try:
            with package.openMsg(str(path)) as item:
                if not getattr(item, "htmlBody", None):
                    continue
                start = time.perf_counter()
                data = item.getSavePdfBody(preparedHtml=True)
                row["ms"] = round(1000 * (time.perf_counter() - start), 2)
            (output / f"{path.name}.pdf").write_bytes(data)
            row["bytes"] = len(data)
        except Exception as error:
            row["error"] = type(error).__name__
        rows.append(row)
    (output / "rows.json").write_text(json.dumps(rows, indent=1))


if __name__ == "__main__":
    main(*sys.argv[1:])

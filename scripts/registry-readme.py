"""Makes the links of the README absolute, for PyPI, which does not know the repository.

python scripts/registry-readme.py COMMIT          rewrites README.md in place, in a release build
python scripts/registry-readme.py --check         every relative link names a file that is here
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPOSITORY = "Avarok-Cybersecurity/mailslit"
LINK = re.compile(r'(\]\(|src="|srcset=")(?!https?://|#)([^)"#]+)')


def absolute(text, commit):
    def replaced(found):
        before, path = found.groups()
        if before == "](":
            return f"{before}https://github.com/{REPOSITORY}/blob/{commit}/{path}"
        return f"{before}https://raw.githubusercontent.com/{REPOSITORY}/{commit}/{path}"

    return LINK.sub(replaced, text)


def main(argument):
    readme = ROOT / "README.md"
    text = readme.read_text("utf-8")
    paths = [found.group(2) for found in LINK.finditer(text)]
    missing = [path for path in paths if not (ROOT / path).exists()]
    if missing or not paths:
        sys.exit(f"README.md links to files that are not here: {missing}")
    if argument != "--check":
        readme.write_text(absolute(text, argument), "utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:])

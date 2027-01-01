"""Downloads the mails of corpus.json: test files of public projects, at fixed commits.

    python fetch.py DIRECTORY

They belong to those projects and are never committed here. Every file is checked against its hash.
"""

import hashlib
import json
import pathlib
import sys
import urllib.parse
import urllib.request

HERE = pathlib.Path(__file__).resolve().parent


def download(repository, commit, path):
    quoted = urllib.parse.quote(path)
    url = f"https://raw.githubusercontent.com/{repository}/{commit}/{quoted}"
    with urllib.request.urlopen(url, timeout=60) as answer:
        return answer.read()


def main(directory):
    target, count = pathlib.Path(directory), 0
    target.mkdir(parents=True, exist_ok=True)
    for source in json.loads((HERE / "corpus.json").read_text("utf-8")):
        repository = source["repository"]
        for path, blob in source["files"]:
            data = download(repository, source["commit"], path)
            if hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest() != blob:
                sys.exit(f"{repository}/{path} is not the file that it was")
            name = f"{repository}/{path}".replace("/", "__")
            (target / name).write_bytes(data)
            count += 1
    print(f"{count} mails")


if __name__ == "__main__":
    main(*sys.argv[1:])

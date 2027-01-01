"""Compares two outputs of saved.py file by file, and names every difference.

    python compare_saved.py THEIRS OURS

Fails when a difference is not one of those below, which docs/COMPAT.md explains.
"""

import collections
import json
import sys

from compare import CODE_PAGE, SAME_ERROR

HTML = ("html", "prepared html", "any body")
WINDOWS_1252 = ("apache__poi__test-data__hsmf__HTMLBodyBinary_CP1251.msg",)


def is_without_names(theirs, ours):
    """Whether only the streams with the names of the properties differ, which are empty there."""
    if not (theirs and ours and "streams" in theirs and "streams" in ours):
        return False
    left, right = theirs["streams"], ours["streams"]
    different = {name for name in left.keys() | right.keys() if left.get(name) != right.get(name)}
    return all(n.startswith("__nameid") and not left.get(n, {}).get("bytes") for n in different)


def reason(mail, way, theirs, ours):
    """Why this difference is there, or None."""
    if theirs and "error" in theirs:
        return f"extract-msg raises {theirs['error']}, mailslit saves"
    if way == "messages as files" and is_without_names(theirs, ours):
        return "[MS-OXMSG] 2.2.3: an attached message keeps the names of its properties"
    if way in HTML and mail.startswith(CODE_PAGE):
        return "text in the code page that the RTF names"
    if way == "prepared html" and mail in WINDOWS_1252:
        return "prepared HTML in windows-1252 is turned into UTF-8 once, not twice"
    return None


def differences(way, theirs, ours):
    """Name, theirs and ours of every file that is not the same."""
    if "error" in theirs or "error" in ours:
        both = theirs.get("error"), ours.get("error")
        if None in both or (both[0] != both[1] and both not in SAME_ERROR):
            yield "", theirs, ours
        return
    for name in sorted(theirs.keys() | ours.keys()):
        if theirs.get(name) != ours.get(name):
            yield name, theirs.get(name), ours.get(name)


def main(theirs, ours):
    def rows(path):
        with open(path, encoding="utf-8") as lines:
            return {row.pop("file"): row for row in map(json.loads, lines)}

    theirs, ours = rows(theirs), rows(ours)
    reasons, unknown, files = collections.Counter(), [], 0
    for mail in sorted(theirs.keys() | ours.keys()):
        for way in theirs[mail]:
            left, right = theirs[mail][way], ours[mail][way]
            files += 1 if "error" in left else len(left)
            for name, one, other in differences(way, left, right):
                why = reason(mail, way, one, other)
                if why is None:
                    unknown.append((mail, way, name, one, other))
                else:
                    reasons[why] += 1
    equal = files - sum(reasons.values()) - len(unknown)
    print(f"{len(theirs)} mails, {files} files and errors, {equal} equal")
    for why, count in reasons.most_common():
        print(f"  {count} x {why}")
    for mail, way, name, one, other in unknown:
        print(f"UNKNOWN {mail} [{way}] {name}")
        print(f"  extract-msg {str(one)[:300]}\n  mailslit    {str(other)[:300]}")
    return bool(unknown) or not files


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))

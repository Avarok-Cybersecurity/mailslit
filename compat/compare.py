"""Compares two outputs of dump.py value by value, and names every difference.

    python compare.py THEIRS OURS

Fails when a difference is not one of those below, which docs/COMPAT.md explains.
"""

import collections
import json
import sys

#: Errors of packages below extract-msg, and what stands for them in mailslit.
SAME_ERROR = {
    ("OleFileError", "InvalidFileFormatError"),
    ("StandardViolationError", "InvalidFileFormatError"),
    ("Exception", "DeencapMalformedData"),
    ("MalformedRtf", "DeencapMalformedData"),
    ("MalformedEncapsulatedRtf", "DeencapMalformedData"),
}

#: Values that differ in any file, each with the reason.
NAMED = {
    "noteX": "[MS-OXONOTE] 2.2.1: PidLidNoteX is 8B04",
    "noteY": "[MS-OXONOTE] 2.2.1: PidLidNoteY is 8B05",
}
#: A message whose RTF names another code page for its HTML than extract-msg takes.
CODE_PAGE = "bbottema__outlook-message-parser__src__test__resources__test-messages__tst_unicode.msg"


def reason(place, theirs, ours):
    """Why this difference is there, or None."""
    name = place.rpartition(".")[2]
    error = theirs.get("error") if isinstance(theirs, dict) else None
    mine = ours.get("error") if isinstance(ours, dict) else None
    if error and mine:
        is_same = (error, mine) in SAME_ERROR or name == "entryID"
        return "the same error" if is_same else None
    if error:
        return f"extract-msg raises, mailslit reads ({name})"
    if name == "detectedBodies" and ".data" in place:
        return "bodies of an attached message"
    if name.startswith("htmlBody") and place.startswith(CODE_PAGE):
        return "text in the code page that the RTF names"
    if ".entryID." in place:
        return "[MS-OXCDATA] 2.2.5.3: the address of a recipient can be a personal contact"
    return NAMED.get(name)


def walk(theirs, ours, place, found):
    if isinstance(theirs, dict) and isinstance(ours, dict):
        if "error" in theirs or "error" in ours or "sha256" in theirs:
            if theirs != ours:
                found.append((place, theirs, ours))
            return 1
        # More attributes than extract-msg has are no difference, fewer are one.
        is_item = ".fields" in place
        absent = "(no such attribute)" if is_item else None
        return sum(
            walk(theirs.get(key), ours.get(key, absent), f"{place}.{key}", found)
            for key in (theirs.keys() if is_item else theirs.keys() | ours.keys())
        )
    if isinstance(theirs, list) and isinstance(ours, list) and len(theirs) == len(ours):
        pairs = enumerate(zip(theirs, ours))
        return sum(walk(a, b, f"{place}[{i}]", found) for i, (a, b) in pairs)
    if theirs != ours:
        found.append((place, theirs, ours))
    return 1


def main(theirs, ours):
    def rows(path):
        with open(path, encoding="utf-8") as lines:
            return {row.pop("file"): row for row in map(json.loads, lines)}

    theirs, ours = rows(theirs), rows(ours)
    found, values = [], 0
    for name in sorted(theirs.keys() | ours.keys()):
        values += walk(theirs.get(name), ours.get(name), name, found)
    reasons, unknown = collections.Counter(), []
    for difference in found:
        why = reason(*difference)
        if why is None:
            unknown.append(difference)
        else:
            reasons[why] += 1
    print(f"{len(theirs)} files, {values} values, {values - len(found)} equal")
    for why, count in reasons.most_common():
        print(f"  {count} x {why}")
    for place, left, right in unknown:
        print(f"UNKNOWN {place}\n  extract-msg {str(left)[:300]}\n  mailslit    {str(right)[:300]}")
    return bool(unknown) or not values


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))

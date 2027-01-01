"""Writes crates/mailslit/data/*.bin: what each byte or pair of bytes means in a Windows code page.

The mappings are facts about the code pages; they are read out of CPython's codecs, so the Rust core
and Python decode alike. Usage: python3 scripts/gen-codepages.py [--check]
"""

import pathlib
import struct
import sys

DATA = pathlib.Path(__file__).parent.parent / "crates/mailslit/data"
# Code page number -> CPython codec. The order is the order in the file.
SINGLE = {
    437: "cp437",
    737: "cp737",
    775: "cp775",
    850: "cp850",
    852: "cp852",
    855: "cp855",
    857: "cp857",
    860: "cp860",
    861: "cp861",
    862: "cp862",
    863: "cp863",
    865: "cp865",
    866: "cp866",
    869: "cp869",
    874: "cp874",
    1250: "cp1250",
    1251: "cp1251",
    1252: "cp1252",
    1253: "cp1253",
    1254: "cp1254",
    1255: "cp1255",
    1256: "cp1256",
    1257: "cp1257",
    1258: "cp1258",
    10000: "mac_roman",
    20866: "koi8_r",
    21866: "koi8_u",
    28591: "iso8859_1",
    28592: "iso8859_2",
    28593: "iso8859_3",
    28594: "iso8859_4",
    28595: "iso8859_5",
    28596: "iso8859_6",
    28597: "iso8859_7",
    28598: "iso8859_8",
    28599: "iso8859_9",
    28603: "iso8859_13",
    28605: "iso8859_15",
}
DOUBLE = {932: "cp932", 936: "gbk", 949: "cp949", 950: "cp950"}
LEADS, TRAILS = range(0x81, 0xFF), range(0x40, 0xFF)


def unit(raw: bytes, codec: str) -> int:
    """The character as a number; 0 when the bytes mean nothing, or are not one character."""
    try:
        text = raw.decode(codec)
    except UnicodeDecodeError:
        return 0
    return ord(text) if len(text) == 1 and ord(text) < 0x10000 else 0


def pack(units: list) -> bytes:
    return struct.pack(f"<{len(units)}H", *units)


def high_half(codec: str) -> bytes:
    return pack([unit(bytes([b]), codec) for b in range(0x80, 0x100)])


def main() -> int:
    for codec in [*SINGLE.values(), *DOUBLE.values()]:
        low = [b for b in range(0x80) if unit(bytes([b]), codec) != b and b != 0]
        # The low half is ASCII everywhere, or this library would read it wrongly.
        if low:
            raise SystemExit(f"{codec}: {low} are not ASCII")
    files = {"single.bin": b"".join(high_half(c) for c in SINGLE.values())}
    for number, codec in DOUBLE.items():
        grid = [unit(bytes([lead, trail]), codec) for lead in LEADS for trail in TRAILS]
        files[f"cp{number}.bin"] = high_half(codec) + pack(grid)
    stale = 0
    for name, content in files.items():
        path = DATA / name
        if "--check" in sys.argv:
            stale += not path.exists() or path.read_bytes() != content
        else:
            path.write_bytes(content)
            print(name, len(content))
    if stale:
        print(f"{stale} table(s) differ from CPython's codecs", file=sys.stderr)
    return min(stale, 1)


if __name__ == "__main__":
    raise SystemExit(main())

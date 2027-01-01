#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""List the streams of a compound file, to compare files without comparing their sector layout.

Original work, written from [MS-CFB]. Standard library only. For well-formed files; it checks nothing.
"""
import struct

MAGIC = bytes.fromhex("d0cf11e0a1b11ae1")
FREE = 0xFFFFFFFA  # this value and above is not a sector number


def read_entries(data):
    """Map every path, "" for the root, to [CLSID as hex, state bits, creation time, modification time]."""
    return read_cfb(data, lambda entry, _: [entry[80:96].hex(), *struct.unpack_from("<IQQ", entry, 96)])


def read_cfb(data, show=None):
    """Map "storage/stream" to its bytes, and "storage/" to None for every storage; or to show(entry, bytes)."""
    show = show or (lambda _, content: content)
    size = 1 << struct.unpack_from("<H", data, 30)[0]
    first_dir, _, cutoff, first_mini, _, first_difat = struct.unpack_from("<6I", data, 48)

    def sector(number):
        return data[(number + 1) * size:(number + 2) * size]

    def numbers(blob):
        return struct.unpack("<%dI" % (len(blob) // 4), blob)

    difat = list(struct.unpack_from("<109I", data, 76))
    while first_difat < FREE:
        part = numbers(sector(first_difat))
        difat += part[:-1]
        first_difat = part[-1]
    fat = [n for s in difat if s < FREE for n in numbers(sector(s))]

    def chain(start, table, piece):
        out = []
        while start < FREE:
            out.append(piece(start))
            start = table[start]
        return b"".join(out)

    folder = chain(first_dir, fat, sector)
    mini_fat = numbers(chain(first_mini, fat, sector))
    entries = [folder[i:i + 128] for i in range(0, len(folder), 128)]
    mini = chain(struct.unpack_from("<I", entries[0], 116)[0], fat, sector)
    found = {}

    def walk(number, where):
        if number >= len(entries):
            return
        entry = entries[number]
        left, right, child = struct.unpack_from("<3I", entry, 68)
        start, length = struct.unpack_from("<IQ", entry, 116)
        name = where + entry[:struct.unpack_from("<H", entry, 64)[0] - 2].decode("utf-16-le")
        walk(left, where)
        if entry[66] == 1:
            found[name + "/"] = show(entry, None)
            walk(child, name + "/")
        elif length < cutoff:
            found[name] = show(entry, chain(start, mini_fat, lambda n: mini[n * 64:n * 64 + 64])[:length])
        else:
            found[name] = show(entry, chain(start, fat, sector)[:length])
        walk(right, where)

    if show(entries[0], None) is not None:
        found[""] = show(entries[0], None)
    walk(struct.unpack_from("<I", entries[0], 76)[0], "")
    return found

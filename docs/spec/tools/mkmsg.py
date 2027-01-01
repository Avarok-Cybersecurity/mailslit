#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Build Outlook .msg files from a JSON recipe.

Original work, written from [MS-OXMSG] (layout inside the container) and [MS-OXRTFCP]
(compressed RTF header) only; mkcfb.py writes the container. Standard library only.

    python3 mkmsg.py recipe.json out.msg        # or "-" for stdin / stdout

Recipe (every key is optional):
  props        list of [tag, value] or [tag, value, flags]; tag is 8 hex digits, "0037001F"
  named        list of {"guid", "id" or "name", "type", "value"}; numbered from 0x8000
  recipients   list of {"props": [...]}
  attachments  list of {"props": [...], "msg": recipe}   (msg = embedded message)
               or {"props": [...], "storage": {"clsid": "...", "streams": {name: value, ...}}}: 3701000D is a storage
               of another program; clsid is optional, a name may contain "/", a value is as for 0102, null is an empty storage
  raw          map of extra streams, "storage/stream" -> base64
  omit         list of stream or storage paths to leave out
  nameid       false leaves out the named property storage
  rtf_mode     "mela" (stored, default) or "lzfu" (compressed form, literals only)

Values by property type:
  001F, 001E, 101F, 101E  text or list of text ("001E" uses "codepage" of the recipe, or cp1252)
  0102, 1102              {"b64": ...}, {"text": ...} (UTF-8), {"rtf": ...} (wrapped by rtf_mode)
  0040                    "YYYY-MM-DDTHH:MM:SS[.ffffff]Z" or a raw 64-bit integer
  000B                    true / false;  0048: GUID text;  0005, 0004, 0007: number;  others: integer
"""
import base64
import datetime
import json
import struct
import sys
import uuid
import zlib

from mkcfb import pad, write_cfb

PS_MAPI = uuid.UUID("00020328-0000-0000-C000-000000000046")
PS_PUBLIC = uuid.UUID("00020329-0000-0000-C000-000000000046")


def wrap_rtf(rtf, mode):
    """[MS-OXRTFCP] 2.1.3.1: COMPSIZE, RAWSIZE, COMPTYPE, CRC."""
    if mode == "mela":
        return struct.pack("<II4sI", len(rtf) + 12, len(rtf), b"MELA", 0) + rtf
    body, at = b"", 207
    for i in range(0, len(rtf) + 1, 8):
        part = rtf[i:i + 8]
        at = (207 + i + len(part)) % 4096
        if len(part) == 8:
            body += b"\0" + part
        else:
            body += bytes([1 << len(part)]) + part + struct.pack(">H", at << 4)
    crc = zlib.crc32(body, 0xFFFFFFFF) ^ 0xFFFFFFFF
    return struct.pack("<II4sI", len(body) + 12, len(rtf), b"LZFu", crc) + body


def filetime(value):
    if isinstance(value, int):
        return value
    when = datetime.datetime.fromisoformat(value.replace("Z", "+00:00"))
    delta = when - datetime.datetime(1601, 1, 1, tzinfo=datetime.timezone.utc)
    return (delta.days * 86400 + delta.seconds) * 10**7 + delta.microseconds * 10


FIXED = {"0002": "<h6x", "0003": "<i4x", "0004": "<f4x", "0005": "<d", "0006": "<q", "0007": "<d",
         "000A": "<I4x", "000B": "<?7x", "0014": "<q", "0040": "<Q"}


def encode(kind, value, recipe):
    if kind == "001F":
        return value.encode("utf-16-le", "surrogatepass"), 2
    if kind == "001E":
        return value.encode(recipe.get("codepage", "cp1252")), 1
    if kind == "0048":
        return uuid.UUID(value).bytes_le, 0
    if "rtf" in value:
        return wrap_rtf(value["rtf"].encode("latin-1"), recipe.get("rtf_mode", "mela")), 0
    if "text" in value:
        return value["text"].encode("utf-8"), 0
    return base64.b64decode(value["b64"]), 0


def add_props(tree, base, props, header, recipe):
    table = header
    for tag, value, *rest in props:
        tag = tag.upper()
        kind, flags, name = tag[4:], rest[0] if rest else 6, base + "__substg1.0_" + tag
        row = struct.pack("<II", int(tag, 16), flags)
        if kind in FIXED:
            value = filetime(value) if kind == "0040" else value
            table += row + struct.pack(FIXED[kind], value)
        elif kind == "000D":
            table += row + struct.pack("<II", 0xFFFFFFFF, 1)
        elif int(kind, 16) & 0x1000:
            single = "%04X" % (int(kind, 16) & 0xFFF)
            if single in FIXED:
                if single == "0040":
                    value = [filetime(v) for v in value]
                blob = b"".join(struct.pack(FIXED[single].replace("6x", "").replace("4x", ""), v)
                                for v in value)
            else:
                blob = b""
                for i, item in enumerate(value):
                    data, nul = encode(single, item, recipe)
                    blob += struct.pack("<I", len(data) + nul) + bytes(4 * (single == "0102"))
                    tree[name + "-%08X" % i] = data + bytes(nul)
            tree[name] = blob
            table += row + struct.pack("<II", len(blob), 0)
        else:
            data, nul = encode(kind, value, recipe)
            tree[name] = data
            table += row + struct.pack("<II", len(data) + nul, 0)
    tree[base + "__properties_version1.0"] = table


def add_names(tree, names):
    guids, entries, strings, buckets = [], b"", b"", {}
    for number, item in enumerate(names):
        guid = uuid.UUID(item["guid"])
        if guid in (PS_MAPI, PS_PUBLIC):
            slot = 1 if guid == PS_MAPI else 2
        else:
            if guid not in guids:
                guids.append(guid)
            slot = guids.index(guid) + 3
        text = "name" in item
        ident = check = item.get("id", 0)
        if text:
            raw = item["name"].encode("utf-16-le")
            ident, check = len(strings), zlib.crc32(item["name"].lower().encode("utf-16-le"))
            strings += pad(struct.pack("<I", len(raw)) + raw, 4)
        info = struct.pack("<HH", slot << 1 | text, number)
        entries += struct.pack("<I", ident) + info
        bucket = 0x1000 + (check ^ (slot << 1 | text)) % 0x1F
        buckets[bucket] = buckets.get(bucket, b"") + struct.pack("<I", check) + info
    base = "__nameid_version1.0/__substg1.0_"
    tree[base + "00020102"] = b"".join(g.bytes_le for g in guids)
    tree[base + "00030102"], tree[base + "00040102"] = entries, strings
    for bucket, blob in buckets.items():
        tree[base + "%04X0102" % bucket] = blob


def collect_names(recipe, names):
    """Named properties of embedded messages share the top level map ([MS-OXMSG] 2.2.3)."""
    props = list(recipe.get("props", []))
    for item in recipe.get("named", []):
        key = {k: item[k] for k in ("guid", "id", "name") if k in item}
        if key not in names:
            names.append(key)
        props.append(["%04X%s" % (0x8000 + names.index(key), item["type"]), item["value"]])
    return props


def add_storage(tree, base, storage, recipe, clsids):
    tree[base] = None
    for name, value in storage.get("streams", {}).items():
        tree[base + "/" + name] = value if value is None else encode("0102", value, recipe)[0]
    if "clsid" in storage:
        clsids[base] = storage["clsid"]


def add_message(tree, base, recipe, names, clsids):
    people, files = recipe.get("recipients", []), recipe.get("attachments", [])
    header = struct.pack("<8xIIII", len(people), len(files), len(people), len(files))
    add_props(tree, base, collect_names(recipe, names), header + bytes(0 if base else 8), recipe)
    for i, item in enumerate(people):
        add_props(tree, base + "__recip_version1.0_#%08X/" % i, item.get("props", []), bytes(8), recipe)
    for i, item in enumerate(files):
        where = base + "__attach_version1.0_#%08X/" % i
        props = collect_names(item, names)
        if "msg" in item:
            props.append(["3701000D", None])
            add_message(tree, where + "__substg1.0_3701000D/", item["msg"], names, clsids)
        if "storage" in item:
            props.append(["3701000D", None])
            add_storage(tree, where + "__substg1.0_3701000D", item["storage"], recipe, clsids)
        add_props(tree, where, props, bytes(8), recipe)
    for path, blob in recipe.get("raw", {}).items():
        tree[base + path] = base64.b64decode(blob)
    for path in recipe.get("omit", []):
        for key in [k for k in tree if k == base + path or k.startswith(base + path + "/")]:
            del tree[key]


def build(recipe):
    """Return the bytes of a .msg file for a recipe (a dict as described above)."""
    tree, names, clsids = {}, [], {}
    add_message(tree, "", recipe, names, clsids)
    if recipe.get("nameid", True):
        add_names(tree, names)
        for path in recipe.get("omit", []):
            tree.pop(path, None)
    return write_cfb(tree, clsids)


def main(argv):
    if len(argv) != 3:
        sys.exit("usage: mkmsg.py recipe.json out.msg")
    with (sys.stdin if argv[1] == "-" else open(argv[1], encoding="utf-8")) as source:
        data = build(json.load(source))
    with (sys.stdout.buffer if argv[2] == "-" else open(argv[2], "wb")) as target:
        target.write(data)


if __name__ == "__main__":
    main(sys.argv)

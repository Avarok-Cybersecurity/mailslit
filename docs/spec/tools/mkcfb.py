# SPDX-License-Identifier: MIT OR Apache-2.0
"""Write a [MS-CFB] version 3 compound file from {"storage/stream": bytes}.

Original work, written from [MS-CFB] only. Standard library only. A value of None makes an
empty storage. clsids maps storage paths to class ids. The result is limited to 109 FAT sectors (about 7 MB).
"""
import struct
import uuid

MSG_CLSID = uuid.UUID("00020D0B-0000-0000-C000-000000000046")
FREE, END, FATSECT, NOSTREAM = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD, 0xFFFFFFFF
SECTOR, MINI, CUTOFF = 512, 64, 4096


class Node:
    def __init__(self, name, kind, data=b""):
        self.name, self.kind, self.data = name, kind, data
        self.kids, self.start, self.size = [], 0, len(data)
        self.left = self.right = self.child = NOSTREAM
        self.black, self.clsid = 1, bytes(16)


def sort_key(node):
    return (len(node.name.encode("utf-16-le")), node.name.upper())


def build_tree(nodes, index, depth=0):
    """Balanced sibling tree; only the deepest, possibly incomplete, level is red."""
    if not nodes:
        return NOSTREAM
    mid = len(nodes) // 2
    node = nodes[mid]
    node.depth = depth
    node.left = build_tree(nodes[:mid], index, depth + 1)
    node.right = build_tree(nodes[mid + 1:], index, depth + 1)
    return index[id(node)]


def chain(fat, count):
    first = len(fat)
    fat.extend(range(first + 1, first + count))
    fat.append(END)
    return first


def pad(data, unit):
    return data + b"\0" * (-len(data) % unit)


def write_cfb(tree, clsids=None):
    root = Node("Root Entry", 5)
    root.clsid = MSG_CLSID.bytes_le
    for path, data in tree.items():
        here = root
        parts = path.split("/")
        for part in parts[:-1]:
            found = next((k for k in here.kids if k.name == part), None)
            if found is None:
                found = Node(part, 1)
                here.kids.append(found)
            here = found
        if data is not None:
            here.kids.append(Node(parts[-1], 2, data))
        elif not any(k.name == parts[-1] for k in here.kids):
            here.kids.append(Node(parts[-1], 1))
    for path, clsid in (clsids or {}).items():
        here = root
        for part in path.split("/"):
            here = next(k for k in here.kids if k.name == part)
        here.clsid = uuid.UUID(clsid).bytes_le
    order = []

    def number(node):
        order.append(node)
        for kid in node.kids:
            number(kid)

    number(root)
    index = {id(n): i for i, n in enumerate(order)}
    for node in order:
        kids = sorted(node.kids, key=sort_key)
        node.child = build_tree(kids, index)
        if len(kids) > 1:
            deepest = max(k.depth for k in kids)
            for kid in kids:
                kid.black = int(kid.depth != deepest)
    fat, sectors, minifat, mini = [], [], [], b""
    for node in order:
        if node.kind != 2:
            continue
        if not node.data:
            node.start = END
        elif len(node.data) < CUTOFF:
            node.start = chain(minifat, -(-len(node.data) // MINI))
            mini += pad(node.data, MINI)
        else:
            node.start = chain(fat, -(-len(node.data) // SECTOR))
            sectors.append(pad(node.data, SECTOR))
    root.start, root.size = END, len(mini)

    def put(blob):
        if not blob:
            return END, 0
        blob = pad(blob, SECTOR)
        sectors.append(blob)
        return chain(fat, len(blob) // SECTOR), len(blob) // SECTOR

    root.start = put(mini)[0]
    table = struct.pack("<%dI" % len(minifat), *minifat)
    minifat_at, minifat_n = put(table + b"\xff" * (-len(table) % SECTOR))
    rows = b""
    for node in order:
        name = (node.name + "\0").encode("utf-16-le")
        rows += struct.pack("<64sHBBIII16sIQQIQ", name, len(name), node.kind, node.black,
                            node.left, node.right, node.child, node.clsid, 0, 0, 0,
                            node.start if node.kind != 1 else 0, node.size)
    blank = struct.pack("<64sHBBIII16sIQQIQ", b"", 0, 0, 0, FREE, FREE, FREE, b"", 0, 0, 0, 0, 0)
    rows += blank * (-(len(rows) // 128) % 4)
    directory_at = put(rows)[0]
    count = 0
    while count * (SECTOR // 4) < len(fat) + count:
        count += 1
    if count > 109:
        raise ValueError("file too large for this small writer")
    fat_at = len(fat)
    fat += [FATSECT] * count
    fat += [FREE] * (count * 128 - len(fat))
    sectors.append(struct.pack("<%dI" % len(fat), *fat))
    difat = [fat_at + i for i in range(count)] + [FREE] * (109 - count)
    header = struct.pack("<8s16sHHHHH6sIIIIIIIII109I", bytes.fromhex("d0cf11e0a1b11ae1"), b"",
                         0x3E, 3, 0xFFFE, 9, 6, b"", 0, count, directory_at, 0, CUTOFF,
                         minifat_at, minifat_n, END, 0, *difat)
    return header + b"".join(sectors)

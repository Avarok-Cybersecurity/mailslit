# 10: Writing `.msg` files

A message that was read can be written again, as it is, and a compound file can be put together by hand with `OleWriter`. There is **no**
way to build a message from a subject, a body and attachments, and no way to save changed attributes. Cases: `write-export`,
`write-olewriter`; also `save-embedded` and `cli-attachments-011` (`extractEmbedded`).

## 1. `MSGFile.export` and `exportBytes`

| Method | Result |
|---|---|
| `export(path, allowBadEmbed=False)` | `None`. `path`: str, path object, or an object with `write()`, which gets bytes. An existing file is replaced |
| `exportBytes(allowBadEmbed=False)` | the same file as `bytes` |

- Both exist on every class, also on those that cannot be saved (`write-export-010`).
- The data come from the source file. Attributes that were changed on the object are not in the result.
- Errors of the system stay as they are: `FileNotFoundError` for a missing folder, `TypeError("expected str, bytes or os.PathLike
  object, not NoneType")` for `None`.

What the result contains:

| | Message of the file | Embedded message |
|---|---|---|
| streams and storages | **all** of them with the same bytes, also unknown ones | everything below its `3701000D` storage, moved to the root |
| class id of the root | that of the source | that of the `3701000D` storage, also when it is zero |
| times and state bits of storages | kept | kept |
| state bits and times of the root | 0 | 0, whatever the `3701000D` storage has |
| times of streams | 0 | 0 |
| `__properties_version1.0` | unchanged | 8 zero bytes inserted after the first 24, because the header of a top-level message is 32 bytes long ([MS-OXMSG] 2.4.1.1) |
| `__nameid_version1.0` | unchanged | see the defect |

- **Defect:** the exported embedded message gets a `__nameid_version1.0` with the streams of the outer file, but **every one of them is
  empty** (`write-export-006`; the same in 53 of 53 embedded messages of real files). All named properties of the result are unreachable: for an appointment
  place and times are gone. By [MS-OXMSG] 2.2.3 the outer file's mapping holds for its embedded messages, so copying the streams with
  their content is right.
- `allowBadEmbed=True` adds one thing that could be observed: when an embedded message has no `340D0003`
  (`PidTagStoreSupportMask`), an entry `340D0003`, flags 2, value `00040000` (strings are Unicode) is put at the end of the property
  stream. It is added even if the message has 001E strings. At the root it changes nothing (`write-export-008`, `-009`).
- The result can be opened again with equal attributes, apart from the defect.

`save(extractEmbedded=True)` and `--extract-embedded` write the same bytes as `export()` of the embedded message; names: 06.

## 2. `OleWriter(rootClsid=…)`

`extract_msg.OleWriter` is a list of storages and streams in memory, written as a compound file ([MS-CFB]). The default root class id is
`{00020D0B-0000-0000-C000-000000000046}`; the argument is 16 bytes and is not checked until writing.

| Method | Effect |
|---|---|
| `addEntry(path, data=None, storage=False, **kwargs)` | adds a stream, or a storage; missing parents are made. No `data` is an empty stream. `kwargs`: those of `editEntry` |
| `editEntry(path, **kwargs)` | sets `data`, `clsid`, `creationTime`, `modifiedTime`, `stateBits`. `None` and unknown names are ignored |
| `deleteEntry(path)` | with everything below |
| `renameEntry(path, newName)` | `newName` is the last part only; the entry stays where it is |
| `getEntry(path)` | a **copy**, `DirectoryEntry` with `name`, `type` (enum `DirectoryEntryType`), `data`, `clsid`, `creationTime`, `modifiedTime`, `stateBits` and the tree fields (`color`, `id`, `leftSiblingID`, `rightSiblingID`, `childID`, `startingSectorLocation`), which are not filled before writing |
| `listItems(streams=True, storages=False)` | list of paths, each a list of str, sorted by code point |
| `walk()` | iterator of `(path, storages, streams)` like `os.walk`, root first with `[]`; names sorted without regard to case |
| `fromMsg(msg, allowBadEmbed=False)` | adds what section 1 describes and takes over the root class id. Entries of other names stay; one that exists raises |
| `fromOleFile(ole, rootPath=[])`, `addOleEntry(path, entry, data=None)` | the same from an object of the olefile package. Depends on that package; not recorded |
| `write(path)` | file, path object or object with `write()`; may be called again and gives the same bytes |

Paths: text with `/` or `\` between the parts (leading and trailing ones are ignored), or a list or tuple of parts. Comparison
ignores case; the first spelling is kept.

`data`: bytes, or an object that `bytes()` accepts. So an int gives that many zero bytes and a list of ints its bytes; text is refused.

| Situation | Error |
|---|---|
| empty path, `[]` | `OSError("Path cannot be empty.")` |
| `!` or `:` in a part | `ValueError('Illegal character ("!" or ":") found in MSG path.')` |
| part longer than 31 characters | `ValueError("MSG path components cannot excede 31 characters in lengths (got 32).")` |
| the entry exists | `OSError("Cannot add an entry that already exists.")` |
| something below a stream | `OSError("Attempted to access children of a stream.")` |
| missing entry (`editEntry`, `deleteEntry`, `renameEntry`, `getEntry`) | `OSError("Entry not found: q")` |
| data for a storage | `TypeError("Cannot set the data of a storage object.")` |
| data of a wrong type | `ValueError("Data must be a bytes instance or convertable to bytes if set.")` |
| `clsid` | `ValueError("CLSID must be bytes.")`, `ValueError("CLSID must be 16 bytes.")` |
| times on a stream | `ValueError("Modification of creation time cannot be done on a stream.")`, `… modified time …` |
| time outside 8 bytes | `ValueError("Creation time must be a positive 8 byte int.")` |
| `stateBits` outside 4 bytes | `ValueError("State bits must be a positive 4 byte int.")`; allowed on streams |
| `renameEntry`: name taken, also in another case, also by itself | `OSError("An entry with the new name already exists.")` |
| … `/ \ ! :` in it | `ValueError("Invalid character(s) in new name. Must not contain the following characters: \\//!:")` |
| … longer than 31 | `ValueError("New name must be less than 32 characters.")` |
| … not text | `ValueError("New name must be a string.")` |

**Defect:** an empty new name is accepted; `write()` then raises `ValueError("Directory entry must have a name.")`, and an incomplete file stays behind.

## 3. The file written

Version 3, minor version 3E, sectors of 512 and 64 bytes, limit 4096: streams shorter than that are in the mini stream
(4095 is, 4096 is not). Siblings are in a red-black tree, ordered by length of the name, then by capital letters ([MS-CFB] 2.6.4).
Files with more than 109 FAT sectors get DIFAT sectors (checked with 8,000,000 bytes).

The order of sectors and of directory entries is not part of the interface. Cases compare the streams (`{"cfb": …}`), and where `entries`
is true also class id, state bits and times of every entry.

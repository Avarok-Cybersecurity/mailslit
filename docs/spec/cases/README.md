# Cases

Expected values come from running extract-msg 0.60.2 with RTFDE 0.1.2.2 on Python 3.12.16. JSON arrays, one case per line.

## `rtf-*.json`: RTF to HTML or text

`rtf` is the input; encode it as latin-1 to get the bytes. Either `type` (`html` or `text`) with `out` (the `.html` or `.text`
result as UTF-8 text), or `out_b64` if the result is not valid UTF-8, or `error` (exception class) with `message`.
The input goes straight to the de-encapsulator, without the cut after the last `}` that the message class makes.
The group is the prefix of `id`; `04-rtf-html.md` names them.

## `msg-*.json`: whole messages

`recipe` is the input of `tools/mkmsg.py` (`build(recipe)` gives the bytes of the file). `options`, if present, are the keyword arguments of
`openMsg`; `errorBehavior` as an integer. `about` is a note and may be empty. `expect` is either `{"error", "message"}` raised by
`openMsg`, or the attributes read from the result:
- an attribute that is missing from `expect` is None or does not exist on the class;
- `{"error", "message"}` in place of a value: reading the attribute raises;
- `{"bytes": text}` is UTF-8 bytes, `{"b64": ...}` other bytes; `{"enum", "value"}` an enum member; `{"datetime"}` and `{"NullDate"}` ISO text;
- `attachments[].data` of an embedded message is a nested object; `getFilename()` is the result of the call;
  five random characters are written `?????`;
- `named` is a list of `[name, guid, getNamedProp(name, guid)]`.

## `save-*`, `format-*`, `items-*`, `write-*`, `ole-*`: calls on a message

Run by `tools/runcase.py`, which compares (`runcase.py MODULE FILE...`) or records (`--record`). Each case starts in a new empty directory.
`recipe` and `options` as above. `file`: the message is written under this name to another directory and opened by its path; otherwise `openMsg` gets bytes.
`before`: files that exist at the start. `calls`: `[attribute path]` reads, `[path, {keywords}, positional...]` calls. Arguments: `{"Path": ...}`, `{"ZipFile": name, "mode": ...}`,
`{"BytesIO": 1}`. `expect.returns` has one value per call, then the content of each `BytesIO`. `expect.files` is every file afterwards; a name
with `/` at the end is an empty folder.
- Without `recipe` the calls go to a new `OleWriter(**options)`. `{"b64": ...}` is a bytes argument, `{"Msg": recipe}` an opened message. With `"entries": true` a written
  compound file also has `entries`: path (empty for the root) to class id, state bits, creation and modification time.
- `$CWD` stands for the directory of the case, also inside files. Files outside of it begin with `$CWD/../../`.
- Files and bytes: text; `{"b64"}`; `{"len", "sha256"}` from 4000 bytes on; `{"zip": [[name, content], ...]}` in order; `{"cfb": {stream: content}}` for compound files.
- `{"tuple": [...]}`, `{"list"}`, `{"dict": [[key, value], ...]}`, `{"enum"}`, `{"flags", "value"}`, `{"datetime"}`, `{"timedelta": seconds}`; `{"object": class, attribute: value, ...}` for structures.
- `{"error", "message"}`: raised. System error numbers are written `?`. The message of system errors was taken on macOS.

| File | Topic |
|---|---|
| `save-folders`, `save-names` | names of folders and files, hostile names, collisions |
| `save-options` | formats, missing bodies, other options |
| `save-embedded`, `save-zip` | embedded and signed messages; archives |
| `format-text` | header lines, `message.txt`, `header.txt`, JSON |
| `format-html`, `format-prepared`, `format-rtf` | injection of the header block; prepared HTML |
| `format-raw`, `format-email` | members of `raw.zip`; `asEmailMessage()` (`{"email": text}`, boundaries numbered) |
| `items-properties-calendar`, `items-properties-other` | every property of each item class set at once; text values are the attribute names |
| `items-absent` | the same attributes with nothing set |
| `items-enums` | numbers that are no member |
| `items-structures` | recurrence, time zone, entry ids, card, report tag |
| `items-calendar`, `items-other` | header lines, JSON and text of each class; class-specific rules |
| `write-export` | `export()` and `exportBytes()` |
| `write-olewriter` | `OleWriter` |
| `ole-attachments` | attachments with a storage of another program (11), without Pillow |

`insecureFeatures` in `options` is an integer, like `errorBehavior`. In a recipe an attachment can have `"storage": {"clsid": "...", "streams": {name: value}}`: the storage
`3701000D` gets this class id (all zeros if left out) and these streams; a value is written as for type 0102, `null` is an empty storage, a name may contain `/`.

## `cli-*.json`: the command line

Run by `tools/runcli.py`, which compares (`runcli.py "python3 -m MODULE" FILE...`) or records (`--record`), with `HOME` in an empty folder, `TZ=Europe/Berlin`,
`COLUMNS=80`. `files`: a recipe or text for each file that exists at the start. `args`: the arguments. `stdin`: the file that is fed to standard input.
`env`: extra variables. `expect`: `exit`, `stdout`, `stderr`, and `files` (new or changed, as above).
`<traceback>` stands for a Python traceback, `<time>` for the time of a log record, `<bytes of the file>` for the printed bytes of the input.
The order of files found by a wildcard is that of the directory.

| File | Topic |
|---|---|
| `cli-input` | arguments, wildcards, standard input, files that fail |
| `cli-output` | `--out`, `--out-name`, `--zip`, `--dump-stdout`, `--progress` |
| `cli-format`, `cli-attachments` | formats; attachments |
| `cli-logging` | `-v`, `--file-logging`, `--log`, `--config` |

**Time zone:** the run used `TZ=Europe/Berlin`. `date`, `receivedTime`, `createdAt` and the built `Date` header depend on it.

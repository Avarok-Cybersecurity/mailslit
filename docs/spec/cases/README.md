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

**Time zone:** the run used `TZ=Europe/Berlin`. `date`, `receivedTime`, `createdAt` and the built `Date` header depend on it.

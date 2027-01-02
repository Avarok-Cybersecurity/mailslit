# Design

mailslit reads one kind of file, Outlook's `.msg`, and saves what is in it. A mail in it is a small file system (a compound
file) whose files hold the properties of the message. The bodies can be plain text, HTML, or RTF that
was made from HTML and has to be turned back.

| Note | What it covers |
|---|---|
| [01-interface.md](design/01-interface.md) | why the Python API is extract-msg's, and what was left out |
| [02-architecture.md](design/02-architecture.md) | the crates, the package, and what each layer knows |
| [03-speed.md](design/03-speed.md) | where the time went and what was done about it |
| [04-proof.md](design/04-proof.md) | how equal results and harmless failure are checked |
| [05-bench.md](design/05-bench.md) | how the benchmarks are measured |

Rules the code keeps:

- **The file is not trusted.** Strangers send it. No number in it is believed before it was compared with
  the length of the file; no chain is followed longer than the file is; depth and size have limits.
- **No panic.** A damaged file is an error in Rust and an exception in Python.
- **No `unsafe`.** The workspace forbids it. The connection to Python is `pyo3`'s.
- **No I/O in the core.** It gets bytes and gives values: `no_std` with `alloc`, and nothing from the
  host inside WebAssembly. The Python package opens the files.
- **Names of attachments are never used as paths.** One function makes a safe name out of them, and one place writes files.
- **No dependencies** of the crate; four crates inside the Python wheel, all of them for `pyo3`.

## Fuzzing

`fuzz/` holds six cargo-fuzz targets. Each runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `container`: what was read can be written, and reads the same again.
- `html`: HTML set on pages, with the pictures written into it, gives a complete PDF.
- `message`: everything in a file is read, and its size stays in proportion.
- `mime`: the parts of a mail do not overlap and lie where they say.
- `pdf`: any picture and font put into a document gives a complete PDF; pictures take what they unpack from the allowance, once each.
- `rtf`: packed and plain RTF and mail headers give text of bounded length.

Without a target: the command line, and the Python and JavaScript layers.

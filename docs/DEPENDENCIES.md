# Dependencies

Counted on 1 January 2027 for 64-bit Linux, on all levels.

| | packages besides itself |
|---|---:|
| the crate `mailslit` | 0 |
| the Python package `mailslit`: other Python packages | 0 |
| the Python package `mailslit`: Rust crates compiled into the wheel | 4 |
| extract-msg 0.60.2 | 21 |

Count them: `pip install extract-msg==0.60.2` in an empty environment and `pip list`;
`cargo tree -p mailslit-py -e normal,no-proc-macro` here.

extract-msg's 21 are beautifulsoup4, cffi, colorclass, compressed-rtf, cryptography, easygui, ebcdic,
lark, msoffcrypto-tool, olefile, oletools, pcodedmp, pycparser, pyparsing, red-black-tree-mod, RTFDE,
soupsieve, tinycss2, typing-extensions, tzlocal and webencodings. Native libraries inside them, such
as the OpenSSL in cryptography, are not counted.

Every package in an installation is a place where somebody else's mistake or stolen account can
reach you. Each one that stays has a reason:

| Crate | What it does here | Why it stays | `unsafe`, build script | Published by |
|---|---|---|---|---|
| [`pyo3`](https://crates.io/crates/pyo3) | The connection between Rust and Python | A connection to C needs `unsafe`; this one is used and watched by many | yes, yes | The PyO3 project |
| [`pyo3-ffi`](https://crates.io/crates/pyo3-ffi) | Python's C functions, for `pyo3` | part of `pyo3` | yes, yes | The PyO3 project |
| [`libc`](https://crates.io/crates/libc) | C types, for `pyo3-ffi` | needed by `pyo3` | yes, yes | The Rust project |
| [`once_cell`](https://crates.io/crates/once_cell) | Values that are set once, for `pyo3` | needed by `pyo3` | yes, no | Aleksey Kladov, author of rust-analyzer |

Whoever builds the Python package from its source instead of using a wheel also runs nine crates at
build time that do not end up in the result: `heck`, `proc-macro2`, `pyo3-build-config`,
`pyo3-macros`, `pyo3-macros-backend`, `quote`, `syn`, `target-lexicon` and `unicode-ident`, besides
the build tool `maturin`.

What was written here instead: the compound file, the properties, compressed RTF, getting HTML out of
RTF, the tables of code pages, the MIME reader for signed mails, the layout of HTML on pages, and the PDF writer with
its readers for fonts and pictures. extract-msg needs the program wkhtmltopdf for PDF files, which brings a browser engine
of its own; it is not among the 21.

`generateRtf()` of a picture that was pasted into a mail uses Pillow if you have installed it. Nothing else does, and the
package does not ask for it.

Releases are published from [`release.yml`](../.github/workflows/release.yml) by trusted publishing:
PyPI and crates.io accept them from that workflow alone, without a stored token. An exact pin
(`mailslit==0.2.1`) means that no later version reaches you before you choose it. The crates in a wheel are
those of `Cargo.lock` at its tag.

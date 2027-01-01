# Contributing to mailslit

Thanks for helping. Mails that are read wrongly, benchmark results from other machines, and fixes
are all welcome.

## Ground rules

- **Clean room.** mailslit is an independent implementation. Do not copy, paraphrase or consult the
  source code of extract-msg, RTFDE or any other copyleft project when writing code here. Their
  public documentation and black-box behaviour are fine. If you have read their source recently, say
  so in the pull request and limit yourself to tests and documentation.
- **No real mail.** Never attach or commit a message that somebody sent. Write a recipe for
  `docs/spec/tools/mkmsg.py` that shows the same fault; `scripts/gen-fixtures.py` has examples.
- **No `unsafe`.** The workspace forbids it; CI checks it.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once (break the
  code, watch the test go red, restore), and the pull request says how.
- **Compatibility.** Values are those of extract-msg 0.60.2. A deliberate difference needs a row in
  `docs/COMPAT.md` and an entry in `tests/differences.py` or `compat/compare.py`.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked
bash scripts/guards.sh

python3 -m venv .venv && . .venv/bin/activate
pip install maturin==1.17.0 pytest==9.2.0 ruff==0.17.8 mypy==2.5.0
maturin develop --release
ruff check . && ruff format --check . && mypy python/mailslit
pytest
```

`docs/design/04-proof.md` lists the other checks. If you claim a speed-up, include the JSON lines of
`bench/drive.py` from before and after, run on the same idle machine.

## Licence

mailslit is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly state
otherwise, any contribution intentionally submitted for inclusion in mailslit by you, as defined in
the Apache-2.0 licence, shall be dual licensed as above, without any additional terms or conditions.

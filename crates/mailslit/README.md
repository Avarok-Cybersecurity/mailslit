# mailslit

Reads Outlook `.msg` files: people, dates, plain, HTML and RTF bodies, the HTML that Outlook hides inside
RTF, attachments, messages inside messages, named properties.

```toml
[dependencies]
mailslit = "=0.2.0"
```

```rust,no_run
use mailslit::{msg::MessageFile, Limits};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = MessageFile::open(std::fs::read("offer.msg")?, &Limits::default())?;
    let message = file.message()?;
    println!("{:?} {:?}", message.sender()?, message.subject()?);
    for attachment in message.attachments()? {
        println!("{:?} {:?}", attachment.name()?, attachment.data()?.map(|data| data.len()));
    }
    Ok(())
}
```

- No dependencies, no `unsafe`, `no_std` with `alloc`, runs in WebAssembly, Rust 1.82 or newer.
- Made for files that strangers send: a damaged file is an error, never a panic, and `Limits` bounds size and depth.
- It reads signed mails (`mime`) and writes compound files. It does not check signatures or clean HTML.
- Names of attachments come from the sender. Never use one as a path.
- The lower layers are public too: `cfb::Container` for any compound file, `rtf::decompress` and `rtf::unwrap` for RTF.
- The feature `cjk`, on by default, adds 190 KB of tables for the Chinese, Japanese and Korean code pages.

The same reader is the Python package [`mailslit`](https://pypi.org/project/mailslit/), which has the API of
extract-msg, saves mails as PDF, HTML, text or JSON, and has a command line. Benchmarks, proof and known limits are in the
[repository](https://github.com/Avarok-Cybersecurity/mailslit).

Licensed under either of Apache License, Version 2.0 or MIT license at your option.

//! One mail, read inside WebAssembly; the caller compares the result with the native one.

use mailslit::msg::{Message, MessageFile, Role};
use mailslit::{Limits, Result};
use std::fmt::Write;

const MAIL: &[u8] = include_bytes!("../../../crates/mailslit/tests/data/full.msg");

/// Everything that a viewer shows, in one text.
pub fn summary() -> Result<String> {
    let file = MessageFile::open(MAIL, &Limits::default())?;
    let mut out = String::new();
    describe(&file.message()?, &mut out)?;
    Ok(out)
}

fn describe(message: &Message<'_, &[u8]>, out: &mut String) -> Result<()> {
    let people = (message.sender()?, message.addressees(Role::To)?, message.addressees(Role::Cc)?);
    let html = message.html()?.map(|html| String::from_utf8_lossy(&html).into_owned());
    let _ = writeln!(out, "{:?}\n{people:?}\n{:?}\n{html:?}", message.subject()?, message.sent());
    for attachment in message.attachments()? {
        let data = attachment.data()?.map(|data| data.len());
        let _ = writeln!(out, "{:?} {data:?}", attachment.name()?);
        if let Some(inner) = attachment.message()? {
            describe(&inner, out)?;
        }
    }
    Ok(())
}

/// The address of the text in the high half, its length in the low half; 0 on an error.
#[no_mangle]
pub extern "C" fn read_mail() -> u64 {
    let Ok(text) = summary() else { return 0 };
    let text: &'static str = Box::leak(text.into_boxed_str());
    ((text.as_ptr() as u64) << 32) | text.len() as u64
}

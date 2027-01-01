//! What comes out of messages that `scripts/gen-fixtures.py` made.

use mailslit::msg::{MessageFile, PropertyNameKind, Role};
use mailslit::{Error, Limits};
use std::borrow::Cow;

const FULL: &[u8] = include_bytes!("data/full.msg");
const ANSI: &[u8] = include_bytes!("data/ansi.msg");
const TEXT: &[u8] = include_bytes!("data/text-in-rtf.msg");

fn open(bytes: &[u8]) -> MessageFile<&[u8]> {
    MessageFile::open(bytes, &Limits::default()).unwrap()
}

#[test]
fn people_dates_and_identifiers() {
    let file = open(FULL);
    let message = file.message().unwrap();
    assert_eq!(message.class().unwrap(), "IPM.Note");
    assert_eq!(message.subject().unwrap().unwrap(), "Re: café");
    assert_eq!(message.sender().unwrap().unwrap(), "Zoe <zoe@example.org>");
    let to = |role| message.addressees(role).unwrap();
    assert_eq!(to(Role::To).unwrap(), "Ada <ada@example.org>");
    assert_eq!(to(Role::Cc).unwrap(), "Bob <bob@example.org>");
    assert_eq!(to(Role::Bcc), None);
    assert_eq!(message.sent().unwrap().to_unix(), (1_709_209_800, 0));
    assert_eq!(message.received().unwrap().to_unix(), (1_709_209_805, 0));
    assert!(message.is_read());
    assert_eq!(message.message_id().unwrap().unwrap(), "<1@example.org>");
    assert_eq!(message.in_reply_to().unwrap().unwrap(), "<0@example.org>");
}

#[test]
fn html_comes_out_of_rtf() {
    let file = open(FULL);
    let html = file.message().unwrap().html().unwrap().unwrap();
    assert_eq!(std::str::from_utf8(&html).unwrap(), "<p>Привет, ☃<b>world</b></p>");
}

#[test]
fn text_comes_out_of_rtf_and_html_is_made_from_it() {
    let file = open(TEXT);
    let message = file.message().unwrap();
    assert_eq!(message.body().unwrap().unwrap(), "a\nb");
    let html = message.html().unwrap().unwrap();
    assert!(std::str::from_utf8(&html).unwrap().starts_with("<html><body>a<br"));
}

#[test]
fn eight_bit_texts_and_encoded_words() {
    let file = open(ANSI);
    let message = file.message().unwrap();
    assert_eq!(message.subject().unwrap().unwrap(), "Привет");
    assert_eq!(message.body().unwrap().unwrap(), "да <b>");
    assert_eq!(message.sender().unwrap().unwrap(), "Á <a@example.org>");
    assert_eq!(message.addressees(Role::To).unwrap().unwrap(), "b@example.org");
}

#[test]
fn attachments_and_the_message_inside() {
    let file = open(FULL);
    let attachments = file.message().unwrap().attachments().unwrap();
    let [first, second] = &attachments[..] else { panic!("{} attachments", attachments.len()) };
    // A name is handed out as it is; the documentation says not to use it as a path.
    assert_eq!(first.name().unwrap().unwrap(), "../../etc/passwd");
    assert_eq!(first.mime_type().unwrap().unwrap(), "text/plain");
    assert_eq!(first.content_id().unwrap().unwrap(), "one@two");
    let data = first.data().unwrap().unwrap();
    assert!(data.len() == 9000 && data.iter().all(|&b| b == b'x'));
    assert!(matches!(data, Cow::Borrowed(_)), "a stream in one piece is not copied");
    assert!(first.message().unwrap().is_none());

    assert!(second.data().unwrap().is_none());
    let inner = second.message().unwrap().unwrap();
    assert_eq!(inner.subject().unwrap().unwrap(), "the inner one");
    assert_eq!(&*inner.attachments().unwrap()[0].data().unwrap().unwrap(), b"deep");
}

#[test]
fn named_properties_have_their_names() {
    let file = open(FULL);
    let names = file.named_properties().unwrap();
    let found: Vec<_> = names.iter().map(|name| (name.id, name.name.clone())).collect();
    assert_eq!(found[0], (0x8000, PropertyNameKind::Number(0x8554)));
    assert_eq!(found[1], (0x8001, PropertyNameKind::Text("x-spam".into())));
    assert_eq!(file.message().unwrap().text(0x8000).unwrap().unwrap(), "16.0");
}

#[test]
fn limits_hold() {
    let small = |limits: Limits| MessageFile::open(FULL, &limits);
    let none = Limits { entries: 3, ..Limits::default() };
    assert_eq!(small(none).unwrap_err(), Error::LimitExceeded("entries in the directory"));
    let flat = small(Limits { embedded_depth: 0, ..Limits::default() }).unwrap();
    let inner = flat.message().unwrap().attachments().unwrap()[1].message().unwrap_err();
    assert_eq!(inner, Error::LimitExceeded("messages inside messages"));
    let short = small(Limits { rtf_bytes: 64, ..Limits::default() }).unwrap();
    assert_eq!(short.message().unwrap().html(), Err(Error::LimitExceeded("bytes of RTF")));
}

#[test]
fn other_files_are_refused() {
    let refuse = |bytes: &[u8]| MessageFile::open(bytes, &Limits::default()).unwrap_err();
    assert_eq!(refuse(b""), Error::NotACompoundFile);
    assert_eq!(refuse(b"From: a@example.org\n\n"), Error::NotACompoundFile);
    assert_eq!(refuse(&FULL[..100]), Error::Truncated);
}

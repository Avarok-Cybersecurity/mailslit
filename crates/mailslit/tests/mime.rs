//! Mails in parts. What Python's package says about 8,000 random mails is compared in
//! `tests/test_mime.py`.

use mailslit::mime::{parts, FileName};
use mailslit::Error;
use std::time::Instant;

const MAIL: &[u8] = b"From: a@b.example\r\n\
Content-Type: multipart/signed; protocol=\"application/pkcs7-signature\";\r\n boundary=\"outer b\"\r\n\
\r\n\
This is for readers without MIME.\r\n\
--outer b\r\n\
Content-Type: multipart/alternative; boundary=in\r\n\
\r\n\
--in\r\n\
\r\n\
plain\r\n\
--in\r\n\
Content-Type: TEXT/HTML; charset=\"UTF-8\"\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
<p>=C3=A9=\r\n</p>\r\n\
--in--\r\n\
--outer b\r\n\
Content-Type: application/pkcs7-signature; name*0*=utf-8''sm%C3; name*1*=%A9me.p7s\r\n\
Content-Disposition: attachment; filename=\"smime; \\\"x\\\".p7s\"\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
SGVs\r\nbG8h\r\n\
--outer b--\r\n";

#[test]
fn a_signed_mail_is_read() {
    let found = parts(MAIL).unwrap();
    let types: Vec<_> = found.iter().map(|part| part.content_type()).collect();
    // The signature stands in the outer level, so it comes before the two bodies.
    assert_eq!(types, ["application/pkcs7-signature", "text/plain", "text/html"]);
    let [signature, plain, html] = &found[..] else { panic!("{types:?}") };
    assert_eq!(signature.file_name(), Some(FileName::Text("smime; \"x\".p7s".into())));
    assert_eq!(signature.disposition().as_deref(), Some("attachment"));
    assert_eq!(signature.content(), &b"Hello!"[..]);
    assert_eq!(plain.content(), &b"plain"[..]);
    assert_eq!((plain.charset(), plain.file_name()), (None, None));
    assert_eq!(html.charset().as_deref(), Some("utf-8"));
    assert_eq!(html.content(), "<p>é</p>".as_bytes());
    assert!(html.raw().starts_with(b"Content-Type: TEXT/HTML"));
    assert_eq!(&MAIL[html.start()..html.start() + html.raw().len()], html.raw());
}

#[test]
fn hostile_mails_take_no_time() {
    let open = |i: usize| format!("Content-Type: multipart/mixed; boundary=b{i}\n\n--b{i}\n");
    let deep: String = (0..3000).map(open).collect();
    assert!(matches!(parts(deep.as_bytes()), Err(Error::LimitExceeded(_))));

    let head = "Content-Type: multipart/mixed; boundary=b\n";
    let many = [head, "\n", &"--b\n\nx\n".repeat(200_000)].concat();
    let quotes = ["Content-Type: a/b; ", &"x=\";".repeat(500_000), "\n\nx"].concat();
    let pieces = ["Content-Type: a/b; ", &"name*1=x;".repeat(200_000), "\n\nx"].concat();
    let header = ["Content-Type: a/b;\n", &" x=y;\n".repeat(300_000), "\nx"].concat();
    let soft =
        ["Content-Transfer-Encoding: quoted-printable\n\n", &"=\r".repeat(1_000_000)].concat();
    for mail in [many, quotes, pieces, header, soft] {
        let started = Instant::now();
        for part in parts(mail.as_bytes()).unwrap() {
            let _ = (part.content(), part.file_name(), part.charset(), part.disposition());
        }
        assert!(started.elapsed().as_secs() < 10, "{}", &mail[..40]);
    }
}

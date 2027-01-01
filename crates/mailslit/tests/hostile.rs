//! Files that somebody made to do harm: damaged ones, endless ones, and small ones that want a lot.

mod common;

use common::read_file;
use mailslit::rtf::{unwrap, Wrapped};
use mailslit::{Error, Limits};
use std::time::{Duration, Instant};

const FILES: [&[u8]; 3] = [
    include_bytes!("data/full.msg"),
    include_bytes!("data/ansi.msg"),
    include_bytes!("data/text-in-rtf.msg"),
];

/// Random numbers that are the same in every run (xorshift).
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

/// Reads, and checks that the result is in proportion to the file.
fn read(bytes: &[u8]) {
    if let Ok(total) = read_file(bytes, &Limits::default()) {
        // Streams overlap at most 4 times, RTF unpacks to 8.5 times its size, and everything is asked
        // for about ten times.
        assert!(total <= bytes.len() * 400, "{total} bytes out of {}", bytes.len());
    }
}

#[test]
fn a_file_can_end_anywhere() {
    for file in FILES {
        (0..file.len()).step_by(61).for_each(|end| read(&file[..end]));
    }
}

#[test]
fn every_number_of_the_container_can_be_wrong() {
    for file in FILES {
        let mut copy = file.to_vec();
        // The header, and every 4-byte number of the tables and the directory.
        for at in (24..copy.len() - 4).step_by(4) {
            let saved: [u8; 4] = copy[at..at + 4].try_into().unwrap();
            for value in [0, 1, 0x7FFF_FFFF, 0xFFFF_FFFA, 0xFFFF_FFFE, 0xFFFF_FFFF_u32] {
                copy[at..at + 4].copy_from_slice(&value.to_le_bytes());
                read(&copy);
            }
            copy[at..at + 4].copy_from_slice(&saved);
        }
    }
}

#[test]
fn random_damage() {
    let mut random = Random(0x2545_F491_4F6C_DD1D);
    for round in 0..6000 {
        let mut copy = FILES[round % FILES.len()].to_vec();
        for _ in 0..=random.below(12) {
            let (at, value) = (random.below(copy.len()), random.below(256) as u8);
            copy[at] = value;
        }
        read(&copy);
    }
}

/// The header's first list sector, and one sector that says it is followed by itself.
#[test]
fn chains_in_a_circle_end() {
    let mut file = FILES[0].to_vec();
    let fat = 512 * (1 + u32::from_le_bytes(file[76..80].try_into().unwrap()) as usize);
    for sector in 0..128_u32 {
        let at = fat + sector as usize * 4;
        file[at..at + 4].copy_from_slice(&sector.to_le_bytes());
    }
    assert_eq!(read_file(&file, &Limits::default()), Err(Error::EndlessChain));
}

/// Every stream says that it is nearly as long as the file, so together they want forty times as much.
#[test]
fn small_files_cannot_claim_the_same_bytes_again_and_again() {
    let mut file = FILES[0].to_vec();
    let len = (file.len() as u32 - 512).to_le_bytes();
    let directory = 512 * (1 + u32::from_le_bytes(file[48..52].try_into().unwrap()) as usize);
    for entry in (directory..file.len() - 127).step_by(128) {
        if file[entry + 66] == 2 {
            file[entry + 120..entry + 124].copy_from_slice(&len);
        }
    }
    let refused = Error::LimitExceeded("bytes in streams, which the file is too short for");
    assert_eq!(read_file(&file, &Limits::default()), Err(refused));
}

fn html(body: &[u8]) -> Vec<u8> {
    let mut rtf = b"{\\rtf1\\ansi\\fromhtml1 ".to_vec();
    rtf.extend_from_slice(body);
    rtf
}

#[test]
fn deep_groups_are_refused_and_not_followed() {
    let deep = html(&b"{".repeat(3_000_000));
    let limit = Err(Error::LimitExceeded("groups inside groups in RTF"));
    assert_eq!(unwrap(&deep, &Limits::default()), limit);
    let fine = html(&b"{".repeat(4000));
    assert_eq!(unwrap(&fine, &Limits::default()), Ok(Some(Wrapped::Html(String::new()))));
}

/// Each of these repeated: the time has to grow with the length, not with its square.
#[test]
fn repetition_takes_no_more_than_linear_time() {
    let mut fonts = b"{\\fonttbl".to_vec();
    (0..60_000)
        .for_each(|n| fonts.extend_from_slice(format!("{{\\f{n}\\fcharset204 x;}}").as_bytes()));
    fonts.extend_from_slice(b"}");
    fonts.extend_from_slice(&b"\\f59999\\'e9".repeat(200_000));
    let mut rtf = vec![html(&fonts)];
    for piece in [
        &b"\\u9731?"[..],
        b"\\htmlrtf\\htmlrtf0 ",
        b"{\\*\\htmltag0 <p>}",
        b"\\'81\\f1",
        b"\\uc9\\u1 ",
        b"\\bin0 ",
        b"{}",
        b"\\",
        b"\\u-10240 ",
        b"\\par\n",
    ] {
        rtf.push(html(&piece.repeat(2_000_000 / piece.len())));
    }
    for rtf in &rtf {
        let started = Instant::now();
        let _ = unwrap(rtf, &Limits::default());
        let (took, start) = (started.elapsed(), String::from_utf8_lossy(&rtf[20..50]).into_owned());
        // Two megabytes take milliseconds; the square of their length would take hours.
        assert!(took < Duration::from_secs(20), "{took:?} for {start}");
    }
}

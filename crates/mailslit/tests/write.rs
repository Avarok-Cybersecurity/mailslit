//! Files that were written and read again.

use mailslit::cfb::{write, Container, EntryId, EntryKind, NewEntry};
use mailslit::{Error, Limits};

fn stream<'a>(name: &'a str, parent: usize, data: &'a [u8]) -> NewEntry<'a> {
    NewEntry { name, parent, data: Some(data), ..Default::default() }
}

fn storage(name: &str, parent: usize) -> NewEntry<'_> {
    NewEntry { name, parent, ..Default::default() }
}

#[test]
fn streams_of_every_size_come_back() {
    let sizes = [0, 1, 63, 64, 65, 4095, 4096, 4097, 100_000, 8_000_000];
    let bytes: Vec<u8> = (0..8_000_000_u32).map(|i| ((i * 7) >> 3) as u8).collect();
    let names: Vec<String> = sizes.iter().map(|size| format!("s{size}")).collect();
    let mut entries = vec![storage("", 0), storage("inner", 0)];
    entries.extend(names.iter().zip(sizes).map(|(name, size)| stream(name, 1, &bytes[..size])));
    let file = write(&entries).unwrap();
    assert_eq!(file.len() % 512, 0);
    let read = Container::open(&file, &Limits::default()).unwrap();
    let inner = read.find(EntryId::ROOT, "INNER").unwrap();
    for (name, size) in names.iter().zip(sizes) {
        let id = read.find(inner, name).unwrap();
        assert_eq!(read.stream(id).unwrap(), &bytes[..size], "{name}");
    }
}

#[test]
fn what_a_storage_carries_comes_back() {
    let about = NewEntry {
        name: "a",
        class_id: *b"0123456789abcdef",
        state_bits: 7,
        created: u64::MAX,
        modified: 1,
        ..Default::default()
    };
    let root = NewEntry { class_id: [9; 16], ..Default::default() };
    let file = write(&[root, about]).unwrap();
    let read = Container::open(&file, &Limits::default()).unwrap();
    assert_eq!(read.entry(EntryId::ROOT).class_id, [9; 16]);
    let a = read.entry(read.find(EntryId::ROOT, "a").unwrap());
    assert_eq!(a.kind, EntryKind::Storage);
    assert_eq!((a.class_id, a.state_bits), (*b"0123456789abcdef", 7));
    assert_eq!((a.created, a.modified), (u64::MAX, 1));
}

/// Every way down a red-black tree meets as many black entries, and no two red ones in a row.
fn black_height(file: &[u8], directory: usize, at: u32, red_above: bool) -> u32 {
    if at == u32::MAX {
        return 1;
    }
    let raw = &file[directory + at as usize * 128..];
    let link = |i: usize| u32::from_le_bytes(raw[i..i + 4].try_into().unwrap());
    let red = raw[67] == 0;
    assert!(!(red && red_above), "two red entries in a row");
    let (left, right) = (link(68), link(72));
    let left = black_height(file, directory, left, red);
    assert_eq!(left, black_height(file, directory, right, red));
    left + u32::from(!red)
}

#[test]
fn siblings_form_a_red_black_tree() {
    for count in 0..140 {
        let names: Vec<String> = (0..count).map(|i| format!("n{i}")).collect();
        let mut entries = vec![storage("", 0)];
        entries.extend(names.iter().map(|name| stream(name, 0, b"x")));
        let file = write(&entries).unwrap();
        let read = Container::open(&file, &Limits::default()).unwrap();
        assert_eq!(read.entry(EntryId::ROOT).children.len(), count);
        let long = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap());
        let directory = (long(48) as usize + 1) * 512;
        black_height(&file, directory, long(directory + 76), false);
    }
}

#[test]
fn what_no_file_can_hold_is_refused() {
    let bad: [&[NewEntry<'_>]; 8] = [
        &[],
        &[stream("", 0, b"")],
        &[storage("", 0), stream("", 0, b"")],
        &[storage("", 0), stream("a/b", 0, b"")],
        &[storage("", 0), stream("nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn", 0, b"")],
        &[storage("", 0), stream("a", 0, b""), stream("b", 1, b"")],
        &[storage("", 0), storage("a", 1)],
        &[storage("", 0), stream("a", 0, b""), storage("A", 0)],
    ];
    for entries in bad {
        assert!(matches!(write(entries), Err(Error::BadContainer(_))), "{entries:?}");
    }
}

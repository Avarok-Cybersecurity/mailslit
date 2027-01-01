//! What was read can be written, and reads the same again.
#![no_main]

use libfuzzer_sys::fuzz_target;
use mailslit::cfb::{write, Container, EntryId, EntryKind, NewEntry};
use mailslit::Limits;

fuzz_target!(|data: &[u8]| {
    let limits = Limits::default();
    let Ok(read) = Container::open(data, &limits) else { return };
    // Every entry, with the place of its storage in this list, and the bytes of a stream.
    let mut found = vec![(EntryId::ROOT, 0, None)];
    let mut at = 0;
    while at < found.len() {
        for &id in &read.entry(found[at].0).children {
            if read.entry(id).kind == EntryKind::Storage {
                found.push((id, at, None));
            } else if let Ok(bytes) = read.stream(id) {
                found.push((id, at, Some(bytes)));
            }
        }
        at += 1;
    }
    let entries: Vec<NewEntry<'_>> = found
        .iter()
        .map(|(id, parent, data)| {
            let entry = read.entry(*id);
            NewEntry {
                name: &entry.name,
                parent: *parent,
                data: data.as_deref(),
                class_id: entry.class_id,
                state_bits: entry.state_bits,
                created: entry.created,
                modified: entry.modified,
            }
        })
        .collect();
    // Names that are there twice or that hold a slash are refused.
    let Ok(file) = write(&entries) else { return };
    let again = Container::open(&file, &limits).expect("what was written can be read");
    for entry in &entries[1..] {
        if entry.parent == 0 {
            let id = again.find(EntryId::ROOT, entry.name).expect("its name is found");
            match entry.data {
                Some(data) => assert_eq!(again.stream(id).expect("it can be read"), data),
                None => assert_eq!(again.entry(id).class_id, entry.class_id),
            }
        }
    }
    let used = again.entries().filter(|(_, entry)| entry.kind != EntryKind::Free).count();
    assert_eq!(used, entries.len());
});

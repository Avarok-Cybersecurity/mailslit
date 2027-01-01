//! Canonical Huffman codes: the lengths decide the codes.

use alloc::collections::BinaryHeap;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// The codes for these lengths, turned around because deflate writes them from the highest bit on.
pub(super) fn codes(lengths: &[u8]) -> Vec<u16> {
    let mut next = first_codes(lengths);
    lengths
        .iter()
        .map(|&length| {
            if length == 0 {
                return 0;
            }
            let code = next[usize::from(length)];
            next[usize::from(length)] += 1;
            (code.reverse_bits() >> (32 - u32::from(length))) as u16
        })
        .collect()
}

fn first_codes(lengths: &[u8]) -> [u32; 17] {
    let mut count = [0u32; 17];
    for &length in lengths.iter().filter(|length| **length > 0) {
        count[usize::from(length)] += 1;
    }
    let mut next = [0u32; 17];
    for bits in 1..16 {
        next[bits + 1] = (next[bits] + count[bits]) << 1;
    }
    next
}

/// The best lengths for these counts, none longer than `limit`.
pub(super) fn lengths(counts: &[u32], limit: u8) -> Vec<u8> {
    let mut counts = counts.to_vec();
    loop {
        let lengths = unlimited(&counts);
        if lengths.iter().all(|&length| length <= limit) {
            return lengths;
        }
        // Flatter counts give shorter codes.
        for count in counts.iter_mut().filter(|count| **count > 0) {
            *count = *count / 4 + 1;
        }
    }
}

fn unlimited(counts: &[u32]) -> Vec<u8> {
    let mut parents = alloc::vec![0usize; counts.len()];
    let mut heap: BinaryHeap<_> = counts
        .iter()
        .enumerate()
        .filter(|(_, &count)| count > 0)
        .map(|(at, &count)| Reverse((count, at)))
        .collect();
    let mut lengths = alloc::vec![0u8; counts.len()];
    if heap.len() == 1 {
        if let Some(Reverse((_, only))) = heap.pop() {
            lengths[only] = 1;
        }
        return lengths;
    }
    while let Some(Reverse((first, left))) = heap.pop() {
        let Some(Reverse((second, right))) = heap.pop() else { break };
        let node = parents.len();
        parents.push(0);
        parents[left] = node;
        parents[right] = node;
        heap.push(Reverse((first + second, node)));
    }
    let mut depths = alloc::vec![0u8; parents.len()];
    for at in (0..parents.len()).rev() {
        if parents[at] > 0 {
            depths[at] = depths[parents[at]].saturating_add(1);
        }
    }
    lengths.copy_from_slice(&depths[..counts.len()]);
    lengths
}

/// From the next 15 bits to the symbol and the length of its code.
pub(super) struct Decoder(Vec<(u16, u8)>);

impl Decoder {
    /// `None` if the lengths ask for more codes than there are.
    pub fn new(lengths: &[u8]) -> Option<Self> {
        let room: u32 = lengths
            .iter()
            .filter(|length| **length > 0)
            .map(|&length| 1 << (15 - u32::from(length)))
            .sum();
        if room > 1 << 15 {
            return None;
        }
        let mut table = alloc::vec![(0, 0); 1 << 15];
        for (symbol, (&length, code)) in lengths.iter().zip(codes(lengths)).enumerate() {
            if length > 0 {
                for slot in table.iter_mut().skip(usize::from(code)).step_by(1 << length) {
                    *slot = (symbol as u16, length);
                }
            }
        }
        Some(Decoder(table))
    }

    /// The symbol, or `None` for bits that are no code.
    pub fn read(&self, bits: &mut super::bits::Reader<'_>) -> Option<usize> {
        let (symbol, length) = self.0[bits.peek()];
        if length == 0 {
            return None;
        }
        bits.take(u32::from(length))?;
        Some(usize::from(symbol))
    }
}

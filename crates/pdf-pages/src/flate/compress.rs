//! Writing deflate: matches found over chains of equal beginnings, each block with its own codes.

use super::bits::Writer;
use super::codes::{slot, DISTANCE_BASE, DISTANCE_BITS, LENGTH_BASE, LENGTH_BITS, ORDER};
use super::huffman::{codes, lengths};
use alloc::vec::Vec;

const WINDOW: usize = 32768;
const LONGEST: usize = 258;
const TRIES: usize = 48;
const BLOCK: usize = 1 << 15;
const NONE: u32 = u32::MAX;

/// A byte (`distance` 0, the byte in `value`) or a match of `value` bytes.
#[derive(Clone, Copy)]
struct Token {
    value: u16,
    distance: u16,
}

pub(crate) fn deflate(data: &[u8]) -> Vec<u8> {
    let mut out = Writer::default();
    let tokens = tokens(data);
    let mut blocks = tokens.chunks(BLOCK).peekable();
    if blocks.peek().is_none() {
        block(&mut out, &[], true);
    }
    while let Some(part) = blocks.next() {
        block(&mut out, part, blocks.peek().is_none());
    }
    out.finish()
}

struct Chains<'a> {
    data: &'a [u8],
    heads: Vec<u32>,
    before: Vec<u32>,
}

impl Chains<'_> {
    fn hash(&self, at: usize) -> Option<usize> {
        let bytes = self.data.get(at..at + 3)?;
        let value = u32::from(bytes[0]) | u32::from(bytes[1]) << 8 | u32::from(bytes[2]) << 16;
        Some((value.wrapping_mul(0x9e37_79b1) >> 17) as usize)
    }

    fn add(&mut self, at: usize) {
        if let Some(hash) = self.hash(at) {
            self.before[at % WINDOW] = core::mem::replace(&mut self.heads[hash], at as u32);
        }
    }

    /// The longest earlier copy of what stands here: its length and how far back it is.
    fn find(&self, at: usize) -> (usize, usize) {
        let mut best = (0, 0);
        let Some(hash) = self.hash(at) else { return best };
        let here = &self.data[at..self.data.len().min(at + LONGEST)];
        let mut from = self.heads[hash];
        for _ in 0..TRIES {
            let start = from as usize;
            if from == NONE || start >= at || at - start > WINDOW - LONGEST {
                break;
            }
            let length = here.iter().zip(&self.data[start..]).take_while(|(a, b)| a == b).count();
            if length > best.0 {
                best = (length, at - start);
                if length == here.len() {
                    break;
                }
            }
            let earlier = self.before[start % WINDOW];
            if earlier != NONE && earlier as usize >= start {
                break;
            }
            from = earlier;
        }
        best
    }
}

fn tokens(data: &[u8]) -> Vec<Token> {
    let mut chains =
        Chains { data, heads: alloc::vec![NONE; 1 << 15], before: alloc::vec![NONE; WINDOW] };
    let (mut tokens, mut at) = (Vec::new(), 0);
    while at < data.len() {
        let (length, distance) = chains.find(at);
        chains.add(at);
        // A longer match that begins one byte later is worth one plain byte.
        if length >= 3 && (length >= 32 || chains.find(at + 1).0 <= length) {
            tokens.push(Token { value: length as u16, distance: distance as u16 });
            for inside in at + 1..at + length {
                chains.add(inside);
            }
            at += length;
        } else {
            tokens.push(Token { value: u16::from(data[at]), distance: 0 });
            at += 1;
        }
    }
    tokens
}

fn block(out: &mut Writer, tokens: &[Token], last: bool) {
    let (mut literals, mut distances) = ([0u32; 286], [0u32; 30]);
    literals[256] = 1;
    for token in tokens {
        if token.distance == 0 {
            literals[usize::from(token.value)] += 1;
        } else {
            literals[257 + slot(&LENGTH_BASE, token.value)] += 1;
            distances[slot(&DISTANCE_BASE, token.distance)] += 1;
        }
    }
    // Some readers refuse a block with a single literal code or with no code for distances.
    literals[0] = literals[0].max(1);
    if distances.iter().all(|&count| count == 0) {
        distances[0] = 1;
    }
    let (literal_lengths, distance_lengths) = (lengths(&literals, 15), lengths(&distances, 15));
    out.put(u32::from(last), 1);
    out.put(2, 2);
    header(out, &literal_lengths, &distance_lengths);
    let (literal_codes, distance_codes) = (codes(&literal_lengths), codes(&distance_lengths));
    let literal = |out: &mut Writer, at: usize| {
        out.put(u32::from(literal_codes[at]), u32::from(literal_lengths[at]))
    };
    for token in tokens {
        if token.distance == 0 {
            literal(out, usize::from(token.value));
            continue;
        }
        let at = slot(&LENGTH_BASE, token.value);
        literal(out, 257 + at);
        out.put(u32::from(token.value - LENGTH_BASE[at]), u32::from(LENGTH_BITS[at]));
        let at = slot(&DISTANCE_BASE, token.distance);
        out.put(u32::from(distance_codes[at]), u32::from(distance_lengths[at]));
        out.put(u32::from(token.distance - DISTANCE_BASE[at]), u32::from(DISTANCE_BITS[at]));
    }
    literal(out, 256);
}

/// The lengths of both codes, themselves written with a code. Runs of zeros are shortened.
fn header(out: &mut Writer, literals: &[u8], distances: &[u8]) {
    let mut parts: Vec<(u8, u8, u8)> = Vec::new();
    let all: Vec<u8> = literals.iter().chain(distances).copied().collect();
    let mut at = 0;
    while at < all.len() {
        let run = all[at..].iter().take_while(|&&length| length == all[at]).count();
        let (part, taken) = match (all[at], run) {
            (0, 11..) => ((18, run.min(138) as u8 - 11, 7), run.min(138)),
            (0, 3..) => ((17, run as u8 - 3, 3), run),
            (length, _) => ((length, 0, 0), 1),
        };
        parts.push(part);
        at += taken;
    }
    let mut counts = [0u32; 19];
    parts.iter().for_each(|part| counts[usize::from(part.0)] += 1);
    let sizes = lengths(&counts, 7);
    let codes = codes(&sizes);
    let count = ORDER.iter().rposition(|&at| sizes[at] > 0).map_or(4, |at| (at + 1).max(4));
    out.put(literals.len() as u32 - 257, 5);
    out.put(distances.len() as u32 - 1, 5);
    out.put(count as u32 - 4, 4);
    for &at in &ORDER[..count] {
        out.put(u32::from(sizes[at]), 3);
    }
    for (symbol, extra, bits) in parts {
        out.put(u32::from(codes[usize::from(symbol)]), u32::from(sizes[usize::from(symbol)]));
        out.put(u32::from(extra), u32::from(bits));
    }
}

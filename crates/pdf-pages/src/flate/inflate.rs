//! Reading deflate. It ends at the limit, at the last block or at the first damage.

use super::bits::Reader;
use super::codes::{fixed_lengths, DISTANCE_BASE, DISTANCE_BITS, LENGTH_BASE, LENGTH_BITS, ORDER};
use super::huffman::Decoder;
use alloc::vec::Vec;

pub(crate) fn inflate(data: &[u8], limit: usize) -> Vec<u8> {
    // Growing step by step would need three times the memory at the last step.
    let most = limit.min(data.len().saturating_mul(super::MOST_OF_DEFLATE));
    let (mut bits, mut out) = (Reader::new(data), Vec::with_capacity(most));
    while let Some(last) = block(&mut bits, &mut out, limit) {
        if last || out.len() >= limit {
            break;
        }
    }
    out.truncate(limit);
    out
}

/// Whether this was the last block; `None` if it was damaged.
fn block(bits: &mut Reader<'_>, out: &mut Vec<u8>, limit: usize) -> Option<bool> {
    let last = bits.get(1)? == 1;
    match bits.get(2)? {
        0 => stored(bits, out)?,
        1 => {
            let (literals, distances) = fixed_lengths();
            coded(bits, out, limit, &Decoder::new(&literals)?, &Decoder::new(&distances)?)?;
        }
        2 => {
            let (literals, distances) = dynamic(bits)?;
            coded(bits, out, limit, &literals, &distances)?;
        }
        _ => return None,
    }
    Some(last)
}

fn stored(bits: &mut Reader<'_>, out: &mut Vec<u8>) -> Option<()> {
    let &[a, b, c, d] = bits.bytes(4)? else { return None };
    let length = u16::from_le_bytes([a, b]);
    if length != !u16::from_le_bytes([c, d]) {
        return None;
    }
    out.extend_from_slice(bits.bytes(usize::from(length))?);
    Some(())
}

fn dynamic(bits: &mut Reader<'_>) -> Option<(Decoder, Decoder)> {
    let (literals, distances, count) = (bits.get(5)? + 257, bits.get(5)? + 1, bits.get(4)? + 4);
    let mut lengths = [0u8; 19];
    for &at in &ORDER[..count] {
        lengths[at] = bits.get(3)? as u8;
    }
    let decoder = Decoder::new(&lengths)?;
    let mut lengths = Vec::with_capacity(literals + distances);
    while lengths.len() < literals + distances {
        let (value, times) = match decoder.read(bits)? {
            16 => (*lengths.last()?, bits.get(2)? + 3),
            17 => (0, bits.get(3)? + 3),
            18 => (0, bits.get(7)? + 11),
            length => (length as u8, 1),
        };
        lengths.extend(core::iter::repeat_n(value, times));
    }
    Some((
        Decoder::new(&lengths[..literals])?,
        Decoder::new(&lengths[literals..literals + distances])?,
    ))
}

fn coded(
    bits: &mut Reader<'_>,
    out: &mut Vec<u8>,
    limit: usize,
    literals: &Decoder,
    distances: &Decoder,
) -> Option<()> {
    while out.len() < limit {
        let symbol = literals.read(bits)?;
        if symbol < 256 {
            out.push(symbol as u8);
            continue;
        }
        if symbol == 256 {
            break;
        }
        let at = symbol - 257;
        let length = usize::from(*LENGTH_BASE.get(at)?) + bits.get(u32::from(LENGTH_BITS[at]))?;
        let at = distances.read(bits)?;
        let distance =
            usize::from(*DISTANCE_BASE.get(at)?) + bits.get(u32::from(DISTANCE_BITS[at]))?;
        let start = out.len().checked_sub(distance)?;
        for from in start..start + length {
            out.push(out[from]);
        }
    }
    Some(())
}

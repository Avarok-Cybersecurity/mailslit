//! The zlib format (RFC 1950) and the deflate format (RFC 1951), in both directions.

mod bits;
mod codes;
mod compress;
mod huffman;
mod inflate;

use alloc::vec::Vec;

pub(crate) use compress::deflate;
pub(crate) use inflate::inflate;

/// No byte of deflate (RFC 1951) becomes more: 258 for two bits.
pub(crate) const MOST_OF_DEFLATE: usize = 1032;

/// Compresses into the zlib format.
pub(crate) fn zlib(data: &[u8]) -> Vec<u8> {
    let mut out = alloc::vec![0x78, 0x9c];
    out.extend(deflate(data));
    out.extend(adler32(data).to_be_bytes());
    out
}

/// Reads the zlib format, up to `limit` bytes. Damaged data gives what was readable before the damage.
pub(crate) fn unzlib(data: &[u8], limit: usize) -> Vec<u8> {
    inflate(data.get(2..).unwrap_or_default(), limit)
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for part in data.chunks(5552) {
        for &byte in part {
            a += u32::from(byte);
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(length: usize, letters: u32) -> Vec<u8> {
        let mut state = 7u32;
        (0..length)
            .map(|_| {
                state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((state >> 16) % letters) as u8
            })
            .collect()
    }

    #[test]
    fn everything_comes_back() {
        for length in [0, 1, 2, 3, 258, 259, 4000, 70_000, 200_000] {
            for letters in [1, 2, 5, 60, 256] {
                let data = sample(length, letters);
                assert_eq!(unzlib(&zlib(&data), length + 1), data, "{length} {letters}");
            }
        }
    }

    #[test]
    fn repeated_text_gets_small() {
        let text = b"The quick brown fox jumps over the lazy dog. ".repeat(400);
        assert!(zlib(&text).len() < 200);
    }

    #[test]
    fn a_file_of_another_program_is_read() {
        // zlib.compress(b"hello hello hello hello") of Python, and a stored block.
        let packed = [120, 156, 203, 72, 205, 201, 201, 87, 200, 64, 39, 1, 104, 3, 8, 177];
        assert_eq!(unzlib(&packed, 100), b"hello hello hello hello");
        assert_eq!(packed[packed.len() - 4..], adler32(b"hello hello hello hello").to_be_bytes());
        assert_eq!(inflate(&[1, 3, 0, 252, 255, 97, 98, 99], 100), b"abc");
    }

    #[test]
    fn growth_stops_at_the_limit() {
        let packed = zlib(&alloc::vec![0; 1_000_000]);
        assert!(packed.len() < 2000);
        assert_eq!(unzlib(&packed, 5000).len(), 5000);
    }

    #[test]
    fn damaged_data_ends() {
        let packed = zlib(&sample(5000, 30));
        for cut in 0..packed.len().min(300) {
            let mut broken = packed.clone();
            broken[cut] ^= 0x55;
            assert!(unzlib(&broken, 100_000).len() <= 100_000);
            assert!(unzlib(&packed[..cut], 100_000).len() <= 5000);
        }
    }
}

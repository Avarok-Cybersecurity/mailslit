//! Bits, the lowest one first.

use alloc::vec::Vec;

#[derive(Default)]
pub(super) struct Writer {
    out: Vec<u8>,
    held: u64,
    count: u32,
}

impl Writer {
    pub fn put(&mut self, value: u32, bits: u32) {
        self.held |= u64::from(value) << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.out.push(self.held as u8);
            self.held >>= 8;
            self.count -= 8;
        }
    }

    pub fn finish(mut self) -> Vec<u8> {
        if self.count > 0 {
            self.out.push(self.held as u8);
        }
        self.out
    }
}

pub(super) struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    held: u64,
    count: u32,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, at: 0, held: 0, count: 0 }
    }

    fn fill(&mut self) {
        while self.count <= 56 {
            let Some(&byte) = self.data.get(self.at) else { return };
            self.held |= u64::from(byte) << self.count;
            self.at += 1;
            self.count += 8;
        }
    }

    /// The next 15 bits without taking them; missing ones are 0.
    pub fn peek(&mut self) -> usize {
        if self.count < 15 {
            self.fill();
        }
        (self.held & 0x7fff) as usize
    }

    /// Takes bits that were seen; `None` if the data ended before them.
    pub fn take(&mut self, bits: u32) -> Option<()> {
        self.count = self.count.checked_sub(bits)?;
        self.held >>= bits;
        Some(())
    }

    pub fn get(&mut self, bits: u32) -> Option<usize> {
        let value = self.peek() & ((1 << bits) - 1);
        self.take(bits)?;
        Some(value)
    }

    /// Bytes from the next whole byte on.
    pub fn bytes(&mut self, length: usize) -> Option<&'a [u8]> {
        let start = self.at - (self.count / 8) as usize;
        let bytes = self.data.get(start..start.checked_add(length)?)?;
        (self.at, self.held, self.count) = (start + length, 0, 0);
        Some(bytes)
    }
}

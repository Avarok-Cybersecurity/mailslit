//! Which shared routines the outline of a glyph calls (Adobe Technical Note 5177).

use super::cff::Index;
use super::data::Bytes;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

/// A glyph that takes longer is damaged or hostile.
const MOST_STEPS: u32 = 200_000;
const DEEPEST: u8 = 10;

pub(super) struct Calls<'a> {
    shared: Index<'a>,
    own: Index<'a>,
    pub shared_used: BTreeSet<usize>,
    pub own_used: BTreeSet<usize>,
    stack: Vec<i32>,
    stems: usize,
    steps: u32,
}

/// What a number of a routine has to be added to.
fn bias(count: usize) -> i32 {
    match count {
        0..=1239 => 107,
        1240..=33899 => 1131,
        _ => 32768,
    }
}

impl<'a> Calls<'a> {
    pub fn new(shared: Index<'a>, own: Index<'a>) -> Self {
        let (shared_used, own_used) = (BTreeSet::new(), BTreeSet::new());
        Calls { shared, own, shared_used, own_used, stack: Vec::new(), stems: 0, steps: 0 }
    }

    /// Notes what the outline calls. `None` if it cannot be followed.
    pub fn follow(&mut self, outline: &[u8]) -> Option<()> {
        self.stack.clear();
        (self.stems, self.steps) = (0, 0);
        self.run(Bytes(outline), 0).map(|_| ())
    }

    fn call(&mut self, shared: bool, depth: u8) -> Option<bool> {
        let index = if shared { self.shared } else { self.own };
        let at = usize::try_from(self.stack.pop()? + bias(index.count)).ok()?;
        let routine = index.get(at)?;
        if shared { &mut self.shared_used } else { &mut self.own_used }.insert(at);
        if depth == DEEPEST {
            return None;
        }
        self.run(Bytes(routine), depth + 1)
    }

    /// Whether the glyph has ended.
    fn run(&mut self, code: Bytes<'_>, depth: u8) -> Option<bool> {
        let mut at = 0;
        while let Some(first) = code.u8(at) {
            at += 1;
            self.steps += 1;
            if self.steps > MOST_STEPS {
                return None;
            }
            match first {
                28 => {
                    self.stack.push(i32::from(code.i16(at)?));
                    at += 2;
                }
                32..=246 => self.stack.push(i32::from(first) - 139),
                247..=250 => {
                    self.stack.push((i32::from(first) - 247) * 256 + i32::from(code.u8(at)?) + 108);
                    at += 1;
                }
                251..=254 => {
                    self.stack
                        .push(-(i32::from(first) - 251) * 256 - i32::from(code.u8(at)?) - 108);
                    at += 1;
                }
                255 => {
                    self.stack.push((code.u32(at)? as i32) >> 16);
                    at += 4;
                }
                10 | 29 => {
                    if self.call(first == 29, depth)? {
                        return Some(true);
                    }
                }
                11 => return Some(false),
                14 => return Some(true),
                1 | 3 | 18 | 23 => {
                    self.stems += self.stack.len() / 2;
                    self.stack.clear();
                }
                19 | 20 => {
                    self.stems += self.stack.len() / 2;
                    self.stack.clear();
                    at += self.stems.div_ceil(8);
                }
                12 => {
                    // Calculations could give the number of a routine; no font in use does that.
                    if !(34..=37).contains(&code.u8(at)?) {
                        return None;
                    }
                    self.stack.clear();
                    at += 1;
                }
                _ => self.stack.clear(),
            }
        }
        Some(false)
    }
}

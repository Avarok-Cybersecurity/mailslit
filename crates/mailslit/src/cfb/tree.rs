//! The order of the children of a storage, and the red-black tree they are linked in ([MS-CFB]
//! 2.6.4).

use core::cmp::Ordering;

/// "No entry here" in the links of the tree.
pub(super) const NONE: u32 = 0xFFFF_FFFF;

/// The links of one entry to others, as they stand in the directory.
#[derive(Debug, Clone, Copy)]
pub(super) struct Node {
    pub left: u32,
    pub right: u32,
    pub child: u32,
    pub black: bool,
}

impl Node {
    pub const ALONE: Self = Self { left: NONE, right: NONE, child: NONE, black: true };
}

/// Short names come before long ones; names of one length compare by their capital letters.
pub(super) fn compare(a: &[u16], b: &[u16]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().map(upper).cmp(b.iter().map(upper)))
}

/// The capital of one UTF-16 unit, if it is one unit long too.
fn upper(unit: &u16) -> u16 {
    let Some(letter) = char::from_u32(u32::from(*unit)) else { return *unit };
    let mut capital = letter.to_uppercase();
    match (capital.next(), capital.next()) {
        (Some(one), None) => u16::try_from(u32::from(one)).unwrap_or(*unit),
        _ => *unit,
    }
}

/// Links the sorted `children` and returns the topmost of them.
///
/// The middle one is on top of both halves, so all levels but the last are full. Black levels above
/// a red last one have the same number of black entries on every way down.
pub(super) fn link(children: &[u32], nodes: &mut [Node]) -> u32 {
    let full_levels = (children.len() + 1).ilog2();
    let mut todo = alloc::vec![(children, 0, None)];
    let mut top = NONE;
    while let Some((part, level, above)) = todo.pop() {
        let Some(&middle) = part.get(part.len() / 2) else { continue };
        match above {
            None => top = middle,
            Some((parent, true)) => nodes[parent as usize].left = middle,
            Some((parent, false)) => nodes[parent as usize].right = middle,
        }
        nodes[middle as usize].black = level < full_levels;
        let (before, after) = part.split_at(part.len() / 2);
        todo.push((before, level + 1, Some((middle, true))));
        todo.push((&after[1..], level + 1, Some((middle, false))));
    }
    top
}

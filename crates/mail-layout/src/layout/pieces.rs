//! The parts of a paragraph between which a line may end, and how many of them fit into a line.

use super::inline::{Paragraph, BOX, BREAK};
use super::Flow;
use crate::text::{bidi, breaks};
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use pdf_pages::Glyph;

/// A part of a line that is never cut, of one look and one direction.
#[derive(Clone)]
pub(super) struct Piece {
    pub run: u32,
    pub level: u8,
    pub space: bool,
    /// Whether a line may begin with it.
    pub opens: bool,
    pub glyphs: Vec<Glyph>,
    pub width: f32,
    pub inset: Option<usize>,
}

/// Longer words are kept in several pieces, so that cutting them stays cheap.
const LONGEST: usize = 200;

impl Piece {
    pub fn is_inset(&self) -> bool {
        self.inset.is_some()
    }
}

impl Flow<'_> {
    /// The pieces of a paragraph, line break by line break.
    pub(super) fn pieces(&mut self, paragraph: &Paragraph) -> Vec<Vec<Piece>> {
        let mut insets = 0;
        let mut lines: Vec<&[(char, u32)]> = paragraph.text.split(|(c, _)| *c == BREAK).collect();
        // A break at the end closes the line and opens no other.
        if lines.len() > 1 && lines.last().is_some_and(|line| line.iter().all(|(c, _)| *c == ' ')) {
            lines.pop();
        }
        lines.into_iter().map(|line| self.line_pieces(paragraph, line, &mut insets)).collect()
    }

    fn line_pieces(
        &mut self,
        paragraph: &Paragraph,
        line: &[(char, u32)],
        insets: &mut usize,
    ) -> Vec<Piece> {
        let letters: Vec<char> = line.iter().map(|(c, _)| *c).collect();
        let leftwards = paragraph.look.leftwards;
        let levels = if leftwards || bidi::is_needed(&letters) {
            bidi::levels(&letters, leftwards)
        } else {
            alloc::vec![0; letters.len()]
        };
        let (mut pieces, mut start) = (Vec::new(), 0);
        let mut word = alloc::string::String::new();
        for end in 1..=line.len() {
            let (before, after) = (end - 1, line.get(end));
            let opens = after.is_some_and(|(c, _)| breaks::between(letters[before], *c));
            let ends = after.is_none_or(|(c, run)| {
                opens
                    || end - start >= LONGEST
                    || *run != line[before].1
                    || levels[end] != levels[before]
                    || (*c == ' ') != (letters[before] == ' ')
                    || *c == BOX
                    || letters[before] == BOX
            });
            if !ends {
                continue;
            }
            let (run, level) = (line[start].1, levels[start]);
            let look = &paragraph.runs[run as usize].look;
            let first = letters[start];
            let mut piece = Piece {
                run,
                level,
                space: first == ' ',
                opens: start > 0 && breaks::between(letters[start - 1], first),
                glyphs: Vec::new(),
                width: 0.0,
                inset: None,
            };
            if first == BOX {
                piece.inset = Some(*insets);
                piece.width = paragraph.insets[*insets].width;
                *insets += 1;
            } else {
                word.clear();
                word.extend(&letters[start..end]);
                piece.glyphs = self.document.glyphs(&word, look.font, level % 2 == 0);
                piece.width = width(&piece.glyphs) * look.size;
            }
            pieces.push(piece);
            start = end;
        }
        pieces
    }
}

pub(super) fn width(glyphs: &[Glyph]) -> f32 {
    glyphs.iter().map(|glyph| glyph.advance).sum()
}

/// Takes the pieces that fit into the line from the front. At least one piece or one glyph is taken.
pub(super) fn cut(pieces: &mut VecDeque<Piece>, room: f32, paragraph: &Paragraph) -> Vec<Piece> {
    let keep = paragraph.runs.first().is_some_and(|run| run.look.no_wrap);
    let (mut used, mut end, mut best) = (0.0, pieces.len(), None);
    for at in 0..pieces.len() {
        let piece = &pieces[at];
        if at > 0 && piece.opens {
            best = Some(at);
        }
        if used + piece.width > room + 0.01 && !piece.space && !keep {
            // Nowhere to break before: then within the word.
            end = best.unwrap_or_else(|| split(pieces, at, room - used, paragraph));
            break;
        }
        used += piece.width;
    }
    let mut line: Vec<Piece> = pieces.drain(..end).collect();
    if !pieces.is_empty() || !paragraph.look.keep_spaces {
        while line.last().is_some_and(|piece| piece.space) {
            line.pop();
        }
    }
    line
}

/// Cuts a piece so that its beginning fits, and gives the number of pieces that stay in the line.
fn split(pieces: &mut VecDeque<Piece>, at: usize, room: f32, paragraph: &Paragraph) -> usize {
    let size = paragraph.runs[pieces[at].run as usize].look.size;
    let piece = &mut pieces[at];
    let forward = piece.level % 2 == 0;
    let (mut used, mut count) = (0.0, 0);
    for step in 0..piece.glyphs.len() {
        let glyph = if forward { step } else { piece.glyphs.len() - 1 - step };
        used += piece.glyphs[glyph].advance * size;
        if used > room && (count > 0 || at > 0) {
            break;
        }
        count += 1;
    }
    if count == 0 || count >= piece.glyphs.len() {
        return if count == 0 { at.max(1) } else { at + 1 };
    }
    let mut rest = piece.clone();
    if forward {
        rest.glyphs.drain(..count);
        piece.glyphs.truncate(count);
    } else {
        let border = piece.glyphs.len() - count;
        piece.glyphs.drain(..border);
        rest.glyphs.truncate(border);
    }
    piece.width = width(&piece.glyphs) * size;
    rest.width = width(&rest.glyphs) * size;
    rest.opens = true;
    pieces.insert(at + 1, rest);
    at + 1
}

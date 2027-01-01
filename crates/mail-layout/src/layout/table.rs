//! Tables: how wide and how high the cells are.

use super::block::sides;
use super::columns::{spread, widths, Column};
use super::grid::{Cell, Grid};
use super::Flow;
use crate::css::{Length, Look, Vertical};
use crate::html::NodeId;
use crate::strip::Item;
use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::vec::Vec;
use pdf_pages::Rect;

impl Flow<'_> {
    fn columns(&mut self, grid: &Grid) -> Vec<Column> {
        let mut columns = alloc::vec![Column::default(); grid.columns];
        let mut order: Vec<&Cell> = grid.cells.iter().collect();
        order.sort_by_key(|cell| cell.columns);
        for cell in order {
            let look = Rc::clone(&self.looks[cell.node]);
            let (least, most) = self.content_widths(cell.node);
            let more = sides(&look, 0.0);
            let asked = match look.width {
                Length::Points(width) if width > 0.0 => Some(width + more),
                _ => None,
            };
            let least =
                if look.no_wrap { asked.unwrap_or(0.0).max(least + more) } else { least + more };
            let most = asked.map_or(most + more, |asked| asked.max(least));
            let under = &mut columns[cell.column..cell.column + cell.columns];
            if let [column] = under {
                column.least = column.least.max(least);
                column.most =
                    if asked.is_some() && !column.fixed { most } else { column.most.max(most) };
                column.most = column.most.max(column.least);
                column.fixed |= asked.is_some();
                if let Length::Part(part) = look.width {
                    column.part = Some(column.part.unwrap_or(0.0).max(part.clamp(0.0, 1.0)));
                }
            } else {
                spread(under, least, most, asked.is_some());
            }
        }
        columns
    }

    fn gaps(look: &Look) -> f32 {
        if look.collapse {
            0.0
        } else {
            look.spacing
        }
    }

    /// The widths of a table between its narrowest and its widest form.
    pub(super) fn table_widths(&mut self, node: NodeId) -> (f32, f32) {
        if let Some(&known) = self.widths.get(&node) {
            return known;
        }
        let (grid, look) = (self.grid(node), Rc::clone(&self.looks[node]));
        let columns = self.columns(&grid);
        let more = Self::gaps(&look) * (grid.columns + 1) as f32 + sides(&look, 0.0);
        let sum = |width: &dyn Fn(&Column) -> f32| columns.iter().map(width).sum::<f32>() + more;
        let widths = (sum(&|column| column.least), sum(&|column| column.most));
        self.widths.insert(node, widths);
        widths
    }

    pub(super) fn table(&mut self, node: NodeId, x: f32, room: f32) {
        let (grid, look) = (self.grid(node), Rc::clone(&self.looks[node]));
        let margins = look.margin.map(|margin| margin.or_zero(room));
        self.margin(margins[0]);
        if grid.cells.is_empty() {
            return self.margin(margins[2]);
        }
        let (least, most) = self.table_widths(node);
        let free = room - margins[1] - margins[3];
        let limit = look.most_width.resolve(room).unwrap_or(f32::MAX);
        let outer = look.width.resolve(room).unwrap_or(most.min(free)).min(limit).max(least);
        let left = match (look.margin[3], look.margin[1]) {
            (Length::Auto, Length::Auto) => ((room - outer) / 2.0).max(0.0),
            (Length::Auto, _) => (room - outer).max(0.0),
            _ => margins[3],
        };
        for &caption in &grid.captions {
            self.block(caption, x + left, outer);
        }
        self.settle();
        let gap = Self::gaps(&look);
        let columns = self.columns(&grid);
        let inner = outer - sides(&look, room) - gap * (grid.columns + 1) as f32;
        let widths = widths(&columns, inner);
        let start = look.border[3].size() + look.padding[3].or_zero(room);
        let mut places = alloc::vec![x + left + start + gap];
        widths.iter().for_each(|width| places.push(places[places.len() - 1] + width + gap));
        let (first, top) = (self.items.len(), self.y);
        self.y += look.border[0].size() + look.padding[0].or_zero(room) + gap;
        self.cells(&grid, &look, &places, gap);
        self.y += look.border[2].size() + look.padding[2].or_zero(room);
        self.y = self.y.max(top + look.height.resolve(0.0).unwrap_or(0.0).min(self.page * 4.0));
        let area = Rect { x: x + left, y: top, width: outer, height: self.y - top };
        self.paint(&look, area, first, [true; 4]);
        self.margin(margins[2]);
    }

    /// Lays out every cell as if it began at the top of a page.
    fn filled(&mut self, grid: &Grid, places: &[f32], gap: f32) -> Vec<Filled> {
        let mut filled = Vec::with_capacity(grid.cells.len());
        for cell in &grid.cells {
            let look = Rc::clone(&self.looks[cell.node]);
            let (from, to) = (places[cell.column], places[cell.column + cell.columns] - gap);
            let room = to - from;
            let edge = |at: usize| look.border[at].size() + look.padding[at].or_zero(room).max(0.0);
            let (above, below, left) = (edge(0), edge(2), from + edge(3));
            let inner = (room - sides(&look, room)).max(1.0);
            let start = self.items.len();
            let content = self.apart(|flow| flow.content(cell.node, left, inner));
            let items = self.items.split_off(start);
            filled.push(Filled { look, items, content, above, below, from, to });
        }
        filled
    }

    fn heights(&self, grid: &Grid, filled: &[Filled], gap: f32) -> Vec<f32> {
        let most = self.page * 4.0;
        let asked = |look: &Look| look.height.resolve(0.0).unwrap_or(0.0).min(most);
        let mut heights: Vec<f32> =
            grid.rows.iter().map(|row| row.map_or(0.0, |row| asked(&self.looks[row]))).collect();
        let height =
            |cell: &Filled| (cell.content + cell.above + cell.below).max(asked(&cell.look));
        for (cell, filled) in grid.cells.iter().zip(filled).filter(|(cell, _)| cell.rows == 1) {
            heights[cell.row] = heights[cell.row].max(height(filled));
        }
        // What a cell of several rows still needs goes to the last of them.
        for (cell, filled) in grid.cells.iter().zip(filled).filter(|(cell, _)| cell.rows > 1) {
            let rows = cell.row..cell.row + cell.rows;
            let covered = heights[rows.clone()].iter().sum::<f32>() + gap * (cell.rows - 1) as f32;
            heights[rows.end - 1] += (height(filled) - covered).max(0.0);
        }
        heights
    }

    fn cells(&mut self, grid: &Grid, table: &Look, places: &[f32], gap: f32) {
        let filled = self.filled(grid, places, gap);
        let heights = self.heights(grid, &filled, gap);
        let mut tops = alloc::vec![self.y];
        heights.iter().for_each(|height| tops.push(tops[tops.len() - 1] + height + gap));
        // For each corner where a cell ends, its look: to find borders that touch.
        let owners: BTreeMap<(usize, usize), Rc<Look>> = grid
            .cells
            .iter()
            .zip(&filled)
            .map(|(cell, filled)| {
                ((cell.row + cell.rows, cell.column + cell.columns), Rc::clone(&filled.look))
            })
            .collect();
        let double = |key: (usize, usize), side: usize| {
            table.collapse && owners.get(&key).is_some_and(|other| other.border[side].size() > 0.0)
        };
        let width = places[places.len() - 1] - places[0] - gap;
        let mut row_done = None;
        for (cell, mut filled) in grid.cells.iter().zip(filled) {
            if row_done != Some(cell.row) {
                row_done = Some(cell.row);
                if let Some(row) = grid.rows[cell.row] {
                    let area =
                        Rect { x: places[0], y: tops[cell.row], width, height: heights[cell.row] };
                    let row = Rc::clone(&self.looks[row]);
                    self.paint(&row, area, self.items.len(), [table.collapse; 4]);
                }
            }
            let (top, bottom) = (tops[cell.row], tops[cell.row + cell.rows] - gap);
            let spare = (bottom - top - filled.content - filled.above - filled.below).max(0.0);
            let down = match filled.look.vertical {
                Vertical::Top => 0.0,
                Vertical::Bottom => spare,
                _ => spare / 2.0,
            };
            filled.items.iter_mut().for_each(|item| item.shift(0.0, top + filled.above + down));
            let start = self.items.len();
            self.items.append(&mut filled.items);
            // Of two borders that touch in a table without gaps one is drawn.
            let shown = [
                !double((cell.row, cell.column + cell.columns), 2),
                true,
                true,
                !double((cell.row + cell.rows, cell.column), 1),
            ];
            let area = Rect {
                x: filled.from,
                y: top,
                width: filled.to - filled.from,
                height: bottom - top,
            };
            self.paint(&filled.look, area, start, shown);
        }
        self.y = tops[tops.len() - 1];
    }
}

/// A cell that is laid out but not yet at its height.
struct Filled {
    look: Rc<Look>,
    items: Vec<Item>,
    content: f32,
    above: f32,
    below: f32,
    from: f32,
    to: f32,
}

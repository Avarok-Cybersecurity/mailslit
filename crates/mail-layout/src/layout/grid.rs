//! Which cell of a table is in which row and in which columns.

use super::Flow;
use crate::css::Display;
use crate::html::{Element, NodeId};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// No table has more columns than this.
const MOST_COLUMNS: usize = 1000;

pub(super) struct Cell {
    pub node: NodeId,
    pub row: usize,
    pub column: usize,
    pub rows: usize,
    pub columns: usize,
}

#[derive(Default)]
pub(super) struct Grid {
    pub rows: Vec<Option<NodeId>>,
    pub columns: usize,
    pub cells: Vec<Cell>,
    pub captions: Vec<NodeId>,
}

fn span(element: &Element, name: &str) -> usize {
    element
        .attribute(name)
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(1)
        .clamp(1, MOST_COLUMNS)
}

impl Flow<'_> {
    pub(super) fn grid(&self, table: NodeId) -> Grid {
        let (mut grid, mut taken) = (Grid::default(), BTreeMap::new());
        if matches!(self.looks[table].display, Display::Row | Display::Cell) {
            self.row(&mut grid, &mut taken, table);
        } else {
            self.rows(&mut grid, &mut taken, table);
        }
        let rows = grid.rows.len();
        grid.cells.iter_mut().for_each(|cell| cell.rows = cell.rows.min(rows - cell.row));
        grid
    }

    fn rows(&self, grid: &mut Grid, taken: &mut BTreeMap<usize, usize>, at: NodeId) {
        for &child in
            self.html.element(at).map(|element| element.children.as_slice()).unwrap_or_default()
        {
            let Some(element) = self.html.element(child) else { continue };
            match self.looks[child].display {
                Display::Rows => self.rows(grid, taken, child),
                Display::Row | Display::Cell => self.row(grid, taken, child),
                Display::None => {}
                _ if element.name == "caption" => grid.captions.push(child),
                // Forms and other elements that stand between a table and its rows.
                _ => self.rows(grid, taken, child),
            }
        }
    }

    /// `taken` holds the columns that cells from above still cover, and up to which row.
    fn row(&self, grid: &mut Grid, taken: &mut BTreeMap<usize, usize>, at: NodeId) {
        let row = grid.rows.len();
        let alone = self.looks[at].display == Display::Cell;
        grid.rows.push((!alone).then_some(at));
        taken.retain(|_, end| *end > row);
        let mut column = 0;
        let children =
            self.html.element(at).map(|element| element.children.as_slice()).unwrap_or_default();
        for &node in if alone { core::slice::from_ref(&at) } else { children } {
            let Some(element) = self.html.element(node) else { continue };
            if self.looks[node].display == Display::None {
                continue;
            }
            while taken.contains_key(&column) {
                column += 1;
            }
            let columns = span(element, "colspan").min(MOST_COLUMNS.saturating_sub(column));
            if columns == 0 {
                break;
            }
            let rows = span(element, "rowspan");
            if rows > 1 {
                taken.extend((column..column + columns).map(|column| (column, row + rows)));
            }
            grid.cells.push(Cell { node, row, column, rows, columns });
            column += columns;
            grid.columns = grid.columns.max(column);
        }
    }
}

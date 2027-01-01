//! How wide the columns of a table become.

use alloc::vec::Vec;

/// What one column needs.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Column {
    /// The longest word.
    pub least: f32,
    /// The longest line.
    pub most: f32,
    /// A width that a cell asks for.
    pub fixed: bool,
    /// A part of the table, from 0 to 1.
    pub part: Option<f32>,
}

/// Gives a need of several columns to them, according to what they have.
pub(super) fn spread(columns: &mut [Column], least: f32, most: f32, fixed: bool) {
    let count = columns.len() as f32;
    let missing = |have: f32, want: f32| (want - have).max(0.0);
    let more_least = missing(columns.iter().map(|column| column.least).sum(), least);
    let more_most = missing(columns.iter().map(|column| column.most).sum(), most);
    let free: f32 = columns.iter().filter(|column| !column.fixed).map(|column| column.most).sum();
    let all_fixed = columns.iter().all(|column| column.fixed);
    for column in columns {
        let share = if all_fixed || free <= 0.0 {
            if all_fixed || !column.fixed {
                1.0 / count
            } else {
                0.0
            }
        } else if column.fixed {
            0.0
        } else {
            column.most / free
        };
        column.least += more_least * share;
        column.most = (column.most + more_most * share).max(column.least);
        column.fixed |= fixed && share > 0.0;
    }
}

/// The widths of the columns in a table whose columns share `room`.
pub(super) fn widths(columns: &[Column], room: f32) -> Vec<f32> {
    // First everyone gets what the longest word needs, and the parts of the whole that were asked for.
    let mut widths: Vec<f32> = columns
        .iter()
        .map(|column| match column.part {
            Some(part) => (part * room).max(column.least),
            None if column.fixed => column.most,
            None => column.least,
        })
        .collect();
    let used: f32 = widths.iter().sum();
    if used > room {
        // Too much was asked for: whoever can gives back.
        let spare: f32 =
            widths.iter().zip(columns).map(|(width, column)| width - column.least).sum();
        if spare > 0.0 {
            let part = ((used - room) / spare).min(1.0);
            widths
                .iter_mut()
                .zip(columns)
                .for_each(|(width, column)| *width -= (*width - column.least) * part);
        }
        return widths;
    }
    let mut rest = room - used;
    let wish = |column: &Column| {
        if column.part.is_some() || column.fixed {
            0.0
        } else {
            column.most - column.least
        }
    };
    let wishes: f32 = columns.iter().map(wish).sum();
    if wishes > 0.0 {
        let part = (rest / wishes).min(1.0);
        widths.iter_mut().zip(columns).for_each(|(width, column)| *width += wish(column) * part);
        rest -= wishes * part;
    }
    if rest > 0.0 && !widths.is_empty() {
        // What is left goes to the columns that asked for nothing, or to all of them.
        let free = |column: &Column| column.part.is_none() && !column.fixed;
        let only_free = columns.iter().any(free);
        let takes = |column: &Column| !only_free || free(column);
        let sum: f32 = widths
            .iter()
            .zip(columns)
            .filter(|(_, column)| takes(column))
            .map(|(width, _)| *width)
            .sum();
        let count = columns.iter().filter(|column| takes(column)).count() as f32;
        for (width, _) in widths.iter_mut().zip(columns).filter(|(_, column)| takes(column)) {
            *width += if sum > 0.0 { rest * *width / sum } else { rest / count };
        }
    }
    widths
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column(least: f32, most: f32) -> Column {
        Column { least, most, ..Column::default() }
    }

    #[test]
    fn columns_share_the_room() {
        let plain = [column(10.0, 50.0), column(10.0, 90.0)];
        assert_eq!(widths(&plain, 140.0), [50.0, 90.0]);
        assert_eq!(widths(&plain, 80.0), [30.0, 50.0]);
        assert_eq!(widths(&plain, 5.0), [10.0, 10.0]);
        let fixed = [Column { fixed: true, ..column(10.0, 30.0) }, column(10.0, 20.0)];
        assert_eq!(widths(&fixed, 100.0), [30.0, 70.0]);
        let parts = [Column { part: Some(0.25), ..column(10.0, 30.0) }, column(10.0, 20.0)];
        assert_eq!(widths(&parts, 100.0), [25.0, 75.0]);
    }

    #[test]
    fn wide_cells_widen_their_columns() {
        let mut columns = [column(10.0, 10.0), column(10.0, 30.0)];
        spread(&mut columns, 20.0, 80.0, false);
        assert_eq!(columns.map(|column| column.most), [20.0, 60.0]);
    }
}

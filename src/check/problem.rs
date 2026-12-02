//! A problem found by the checks.

use crate::diff::formula;
use std::fmt;

/// One problem, at a cell, a tab or a name. Problems sort by the tab's place in the workbook,
/// then row, then column; problems with a missing tab or a name come last.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    tab: usize,
    sheet: String,
    row: u32,
    col: u32,
    pub place: String,
    pub message: String,
}

impl Problem {
    pub(super) fn at(tab: usize, sheet: &str, row: u32, col: u32, message: &str) -> Self {
        Problem {
            tab,
            sheet: sheet.to_owned(),
            row,
            col,
            place: format!("{sheet}!{}", formula::cell_name(row, col)),
            message: message.to_owned(),
        }
    }

    /// A problem with a tab (at its place in the workbook, `usize::MAX` when it is missing) or a
    /// name (`usize::MAX`) as a whole.
    pub(super) fn whole(tab: usize, place: &str, message: &str) -> Self {
        Problem {
            tab,
            sheet: place.to_owned(),
            row: 0,
            col: 0,
            place: place.to_owned(),
            message: message.to_owned(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.place, self.message)
    }
}

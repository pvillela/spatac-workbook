//! A problem found by the checks.

use crate::diff::formula;
use std::fmt;

/// One problem, at a cell, a tab or a name. Problems sort by tab, then row, then column.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Problem {
    sheet: String,
    row: u32,
    col: u32,
    pub place: String,
    pub message: String,
}

impl Problem {
    pub(super) fn at(sheet: &str, row: u32, col: u32, message: &str) -> Self {
        Problem {
            sheet: sheet.to_owned(),
            row,
            col,
            place: format!("{sheet}!{}", formula::cell_name(row, col)),
            message: message.to_owned(),
        }
    }

    /// A problem with a tab or a name as a whole.
    pub(super) fn whole(place: &str, message: &str) -> Self {
        Problem {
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

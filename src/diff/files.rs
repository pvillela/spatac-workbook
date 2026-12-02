//! Comparing two workbook files.

use super::compare::{self, Options, Report};
use super::model;
use std::path::Path;

/// Compares two workbook files.
pub fn diff_files(old: &Path, new: &Path, options: Options) -> Result<Report, String> {
    let a = model::load(old, options.formats)?;
    let b = model::load(new, options.formats)?;
    Ok(compare::compare(&a, &b, options))
}

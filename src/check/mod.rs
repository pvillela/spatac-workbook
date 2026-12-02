//! Integrity checks of a Spatac workbook (design 14.10).
//!
//! [`check`] reads a saved workbook, without recalculating it, and lists every problem it finds:
//!
//! - **Missing formulas**: a formula column with a gap. Each column is found by its defined name,
//!   so the check follows inserted rows. On Schedule_of_Investments, a column that spans the held
//!   and planned blocks is checked block by block, each found by its own name. On Adjustments, a row counts when its Item cell is an
//!   input (unlocked), so a row inserted into a block and given the input look is checked too.
//! - **Names**: any of the workbook's names (as the guide's reference lists them) that is missing,
//!   or one that points at `#REF!`.
//! - **Errors**: a cell whose stored result is an error (`#N/A`, `#REF!`…), as Excel or Calc
//!   last calculated it.
//! - **Validations**: an Adjustments input row without its dropdowns or its amount rule, or whose
//!   amount rule checks another cell than its own.
//! - **Alarms**: a cell that has lost the conditional format that marks it when something is
//!   wrong: a check that disagrees with the figure it is checked against, a count of such
//!   disagreements above 0, a negative amount, or an adjusted amount that differs from the RFS.
//! - **Small planned investments**: a planned new investment between $1 and $1,000.
//! - **Protection**: an unprotected tab (the Spatac tabs and the three RFS tabs), a formula cell
//!   that is unlocked (but in an input cell), or an Adjustments input cell that is locked.
//!
//! Problems are listed in the order of the tabs in the workbook, then of the rows.

mod checks;
mod problem;
mod rules;

pub use checks::check;
pub use problem::Problem;

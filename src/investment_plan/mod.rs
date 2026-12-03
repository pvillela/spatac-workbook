//! Investment Plan extraction.
//!
//! [`extract()`] reads a Spatac workbook and writes the Investment Plan as a workbook of its own,
//! for the Board, the Treasurer and the broker (Reserve Fund Investment Policy s.3.2):
//!
//! - **Cover**: what the plan is, the source file, when it was generated, the base year, lines
//!   to record the meeting that approved it, and where the reasons for changes from the RFS are
//!   recorded.
//! - **Medium_Term_Cashflow**: the cash section and the RFS-versus-Revised comparison. The
//!   investment-balance comparison and notes are dropped.
//! - **Schedule_of_Investments**: held and planned investments with their cash flows by year.
//!
//! Formulas that refer only to these two tabs stay formulas. A formula that refers to any other
//! tab, directly or through a defined name, becomes its cached value. Every sheet is protected
//! without a password, and every cell is locked but the Cover's two lines for the approving
//! meeting. The plan defines only the names its formulas use, each once. A cell of the plan that
//! shows an error, formula or constant, stops the extraction.
//!
//! The plan is a finished document (design 14.2): the two tabs lose the input look (fill and
//! borders) of the source's input cells, every cell keeps its source font, and only the Cover is
//! selected when the file opens.
//!
//! Content is located only through defined names (design section 3.4), so the extraction keeps
//! working when rows or columns move.

mod command_line;
mod cover;
mod extract;
mod fonts;

pub use command_line::{default_output, parse_date, today};
pub use extract::{MTC, SCHEDULE, Summary, extract};

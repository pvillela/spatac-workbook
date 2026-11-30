//! Investment Plan extraction.
//!
//! [`extract`] reads a Spatac workbook and writes the Investment Plan as a workbook of its own,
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
//! meeting.
//!
//! The plan is a finished document (design 14.2): the two tabs lose the input look (fill and
//! borders) of the source's input cells, every cell keeps its source font, and only the Cover is
//! selected when the file opens.
//!
//! Content is located only through defined names (design section 3.4), so the extraction keeps
//! working when rows or columns move.

mod fonts;

use crate::diff::formula::{self, Token};
use crate::diff::model::parse_range;
use crate::diff::protection::unlocked_cells;
use fonts::{FontSpec, cell_fonts};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use umya_spreadsheet::structs::{
    Border, DefinedName, PatternValues, SheetView, VerticalAlignmentValues,
};
use umya_spreadsheet::{CellRawValue, Color, Workbook, Worksheet};

pub const MTC: &str = "Medium_Term_Cashflow";
pub const SCHEDULE: &str = "Schedule_of_Investments";
const KEPT: [&str; 2] = [MTC, SCHEDULE];

/// The defined names the extraction needs.
const REQUIRED: [&str; 7] = [
    "Cfg_BaseYear",
    "MTC_Title",
    "MTC_Years",
    "MTC_CashSection",
    "MTC_ComparisonSection",
    "Inv_Title",
    "Inv_Totals",
];

/// A name's target: its sheet and its rectangle as ((row, col), (row, col)).
#[derive(Clone, Debug)]
struct Target {
    sheet: String,
    start: (u32, u32),
    end: (u32, u32),
    address: String,
}

/// What [`extract`] did, for the command line to report.
#[derive(Debug, Default)]
pub struct Summary {
    pub output: PathBuf,
    pub formulas_kept: usize,
    pub formulas_to_values: usize,
}

/// The output path for a source file `Spatac-<suffix>.xlsx`: `InvestmentPlan-<suffix>.xlsx` in the
/// same directory, so `Spatac-20261123b.xlsx` gives `InvestmentPlan-20261123b.xlsx`. `None` when the
/// source is not named that way.
pub fn default_output(source: &Path) -> Option<PathBuf> {
    let name = source.file_name()?.to_str()?;
    let suffix = name.strip_prefix("Spatac-")?.strip_suffix(".xlsx")?;
    if suffix.is_empty() {
        return None;
    }
    Some(source.with_file_name(format!("InvestmentPlan-{suffix}.xlsx")))
}

/// Extracts the Investment Plan from `source` into `output`.
pub fn extract(source: &Path, output: &Path, generated_on: &str) -> Result<Summary, String> {
    let wb = umya_spreadsheet::reader::xlsx::read(source)
        .map_err(|e| format!("cannot read {}: {e}", source.display()))?;
    let names = defined_names(&wb);
    for n in REQUIRED {
        if !names.contains_key(n) {
            return Err(format!(
                "{} has no defined name {n}; is it a restructured Spatac workbook?",
                source.display()
            ));
        }
    }
    for sheet in KEPT {
        wb.sheet_by_name(sheet)
            .map_err(|_| format!("{} has no {sheet} tab", source.display()))?;
    }

    let fonts = cell_fonts(source, &KEPT)?;
    let unlocked = unlocked_cells(source)?;

    let mut summary = Summary {
        output: output.to_owned(),
        ..Summary::default()
    };
    let mut out = umya_spreadsheet::new_file();
    let placeholder = out.sheet_collection()[0].name().to_owned();

    // Cover.
    let base_year = cell_number(&wb, &names["Cfg_BaseYear"], 0, 0).unwrap_or(0.0);
    let source_name = source
        .file_name()
        .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
    out.add_sheet(cover(&source_name, generated_on, base_year, &fonts.default))
        .map_err(|e| e.to_string())?;

    // The two tabs, trimmed to what the plan needs.
    let mtc_keep = bounds(&[
        &names["MTC_Title"],
        &names["MTC_CashSection"],
        &names["MTC_ComparisonSection"],
    ]);
    let inv_keep = bounds(&[&names["Inv_Title"], &names["Inv_Totals"]]);
    let mut used_names = BTreeSet::new();
    for (sheet, keep) in [(MTC, mtc_keep), (SCHEDULE, inv_keep)] {
        let mut ws = wb.sheet_by_name(sheet).expect("checked above").clone();
        trim(&mut ws, keep);
        convert_formulas(&mut ws, &names, &mut used_names, &mut summary)?;
        restyle(
            &mut ws,
            fonts.cells.get(sheet),
            unlocked.get(sheet),
            &fonts.default,
        );
        lock(&mut ws);
        for view in ws.sheet_views_mut().sheet_view_list_mut() {
            view.set_tab_selected(false);
        }
        out.add_sheet(ws).map_err(|e| e.to_string())?;
    }

    out.remove_sheet_by_name(&placeholder)
        .map_err(|e| e.to_string())?;

    // Names the kept formulas still use, all of which point into the kept tabs.
    for n in used_names {
        let t = &names[&n];
        let mut dn = DefinedName::default();
        dn.set_name(n.clone());
        dn.set_address(t.address.clone());
        out.add_defined_names(dn);
    }
    out.set_active_sheet(0);

    umya_spreadsheet::writer::xlsx::write(&out, output)
        .map_err(|e| format!("cannot write {}: {e}", output.display()))?;
    Ok(summary)
}

fn defined_names(wb: &Workbook) -> BTreeMap<String, Target> {
    let mut out = BTreeMap::new();
    let all = wb
        .defined_names()
        .iter()
        .chain(wb.sheet_collection().iter().flat_map(|s| s.defined_names()));
    for dn in all {
        let address = dn.address();
        let tokens = formula::tokenize(&address);
        let [Token::Ref(r)] = tokens.as_slice() else {
            continue;
        };
        let Some(sheet) = r.sheet.clone() else {
            continue;
        };
        let Some((start, end)) = parse_range(&address) else {
            continue;
        };
        out.insert(
            dn.name().to_owned(),
            Target {
                sheet,
                start,
                end,
                address,
            },
        );
    }
    out
}

/// The rectangle covering every target, as ((row, col), (row, col)).
fn bounds(targets: &[&Target]) -> ((u32, u32), (u32, u32)) {
    let r1 = targets.iter().map(|t| t.start.0).min().unwrap_or(1);
    let c1 = targets.iter().map(|t| t.start.1).min().unwrap_or(1);
    let r2 = targets.iter().map(|t| t.end.0).max().unwrap_or(1);
    let c2 = targets.iter().map(|t| t.end.1).max().unwrap_or(1);
    ((r1.min(1), c1.min(1)), (r2, c2))
}

/// Removes every cell outside `keep`.
fn trim(ws: &mut Worksheet, keep: ((u32, u32), (u32, u32))) {
    let ((r1, c1), (r2, c2)) = keep;
    let outside: Vec<(u32, u32)> = ws
        .cells()
        .iter()
        .map(|c| (c.coordinate().col_num(), c.coordinate().row_num()))
        .filter(|&(c, r)| r < r1 || r > r2 || c < c1 || c > c2)
        .collect();
    for (c, r) in outside {
        ws.remove_cell((c, r));
    }
    ws.comments_mut().retain(|c| {
        let (r, col) = (c.coordinate().row_num(), c.coordinate().col_num());
        (r1..=r2).contains(&r) && (c1..=c2).contains(&col)
    });
}

static IDENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z_][A-Za-z0-9_.]*").expect("valid pattern"));

/// Keeps formulas that stay within the kept tabs; replaces the others by their cached values.
fn convert_formulas(
    ws: &mut Worksheet,
    names: &BTreeMap<String, Target>,
    used: &mut BTreeSet<String>,
    summary: &mut Summary,
) -> Result<(), String> {
    let sheet = ws.name().to_owned();
    let coords: Vec<(u32, u32)> = ws
        .cells()
        .iter()
        .filter(|c| c.is_formula())
        .map(|c| (c.coordinate().col_num(), c.coordinate().row_num()))
        .collect();
    for coord in coords {
        let cell = ws.cell_mut(coord);
        let tokens = formula::tokenize(cell.formula());
        let mut external = false;
        let mut referenced = Vec::new();
        for token in &tokens {
            match token {
                Token::Ref(r) => {
                    if let Some(s) = &r.sheet
                        && !KEPT.contains(&s.as_str())
                    {
                        external = true;
                    }
                }
                Token::Text(text) => {
                    for m in IDENT.find_iter(&strip_strings(text)) {
                        if let Some(t) = names.get(m.as_str()) {
                            if KEPT.contains(&t.sheet.as_str()) {
                                referenced.push(m.as_str().to_owned());
                            } else {
                                external = true;
                            }
                        }
                    }
                }
            }
        }
        if !external {
            used.extend(referenced);
            summary.formulas_kept += 1;
            continue;
        }
        let raw = cell.cell_value().raw_value().clone();
        let value = cell.cell_value_mut();
        match raw {
            CellRawValue::Numeric(n) => {
                value.set_value_number(n);
            }
            CellRawValue::String(s) | CellRawValue::Lazy(s) => {
                value.set_value_string(s.to_string());
            }
            CellRawValue::RichText(r) => {
                value.set_value_string(r.text().into_owned());
            }
            CellRawValue::Bool(b) => {
                value.set_value_bool(b);
            }
            CellRawValue::Error(e) => {
                return Err(format!(
                    "{sheet}!{} holds the error {e}; recalculate and save the workbook first",
                    formula::cell_name(coord.1, coord.0)
                ));
            }
            CellRawValue::Empty => {
                value.set_value_string("");
            }
        }
        summary.formulas_to_values += 1;
    }
    Ok(())
}

/// Blanks out string literals, so that text inside quotes is not taken for a name.
fn strip_strings(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_string = false;
    for c in text.chars() {
        if c == '"' {
            in_string = !in_string;
            out.push(' ');
        } else if in_string {
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// Gives every cell its source font, and takes the input look (fill and borders) off the source's
/// input cells, which are the unlocked ones.
fn restyle(
    ws: &mut Worksheet,
    fonts: Option<&HashMap<(u32, u32), FontSpec>>,
    inputs: Option<&BTreeSet<(u32, u32)>>,
    default: &FontSpec,
) {
    for cell in ws.cells_mut() {
        let at = (cell.coordinate().row_num(), cell.coordinate().col_num());
        let font = fonts.and_then(|f| f.get(&at)).unwrap_or(default);
        let style = cell.style_mut();
        font.apply(style);
        if inputs.is_some_and(|i| i.contains(&at)) {
            style.remove_fill();
            style.remove_borders();
        }
    }
}

/// Locks every cell and protects the sheet without a password.
fn lock(ws: &mut Worksheet) {
    for cell in ws.cells_mut() {
        cell.style_mut().protection_mut().set_locked(true);
    }
    ws.sheet_protection_mut().set_sheet(true);
}

fn cell_number(wb: &Workbook, t: &Target, dr: u32, dc: u32) -> Option<f64> {
    let ws = wb.sheet_by_name(&t.sheet).ok()?;
    ws.cell((t.start.1 + dc, t.start.0 + dr))?.value_number()
}

/// The input look of the source workbook: its `Input` cell style's fill and dotted borders.
const INPUT_FILL: &str = "FFFFF2CC";
const INPUT_BORDER: &str = "FF666666";

fn set_text(ws: &mut Worksheet, font: &FontSpec, at: &str, text: &str, bold: bool) {
    let cell = ws.cell_mut(at);
    cell.set_value_string(text);
    let style = cell.style_mut();
    font.apply(style);
    style.font_mut().set_bold(bold);
}

/// Spreads a Cover line over columns A:B and wraps it in a row `lines` lines tall, so that a long
/// line is printed in full rather than cut off at column B. The height is fixed: a merged cell
/// never grows to fit its text in Excel.
fn paragraph(ws: &mut Worksheet, row: u32, lines: u32) {
    ws.add_merge_cells(format!("A{row}:B{row}"));
    let alignment = ws
        .cell_mut(format!("A{row}").as_str())
        .style_mut()
        .alignment_mut();
    alignment.set_wrap_text(true);
    alignment.set_vertical(VerticalAlignmentValues::Top);
    ws.row_dimension_mut(row)
        .set_height(15.0 * f64::from(lines))
        .set_custom_height(true);
}

/// Gives a Cover cell the input look and unlocks it: it is filled in before the plan is published.
fn make_input(ws: &mut Worksheet, at: &str) {
    let style = ws.cell_mut(at).style_mut();
    style
        .fill_mut()
        .pattern_fill_mut()
        .set_pattern_type(PatternValues::Solid)
        .foreground_color_mut()
        .set_argb_str(INPUT_FILL);
    let borders = style.borders_mut();
    dotted(borders.left_mut());
    dotted(borders.right_mut());
    dotted(borders.top_mut());
    dotted(borders.bottom_mut());
    style.protection_mut().set_locked(false);
}

fn dotted(border: &mut Border) {
    border.set_border_style(Border::BORDER_DOTTED);
    let mut color = Color::default();
    color.set_argb_str(INPUT_BORDER);
    border.set_color(color);
}

fn cover(source: &str, generated_on: &str, base_year: f64, font: &FontSpec) -> Worksheet {
    let mut ws = Worksheet::default();
    ws.set_name("Cover");
    let mut view = SheetView::default();
    view.set_tab_selected(true);
    ws.sheet_views_mut().add_sheet_view_list_mut(view);
    set_text(&mut ws, font, "A1", "INVESTMENT PLAN — RESERVE FUND", true);
    ws.cell_mut("A1").style_mut().font_mut().set_size(14.0);
    set_text(
        &mut ws,
        font,
        "A2",
        "The Medium-Term Cash Flow schedule required by the Reserve Fund Investment Policy, \
         with the schedule of investments.",
        false,
    );
    paragraph(&mut ws, 2, 2);
    let rows: [(&str, String); 3] = [
        ("Source workbook", source.to_owned()),
        ("Generated", generated_on.to_owned()),
        ("Base year", format!("{}", base_year as i64)),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let r = 4 + i as u32;
        set_text(&mut ws, font, &format!("A{r}"), label, true);
        set_text(&mut ws, font, &format!("B{r}"), value, false);
    }
    set_text(
        &mut ws,
        font,
        "A8",
        "Approved by the Board at the meeting of",
        true,
    );
    set_text(&mut ws, font, "B8", "", false);
    set_text(&mut ws, font, "A9", "Minutes reference", true);
    set_text(&mut ws, font, "B9", "", false);
    set_text(&mut ws, font, "A11", "Contents", true);
    let contents = [
        "Medium_Term_Cashflow — cash, expenditures, maturities and planned investments against the minimum target.",
        "Schedule_of_Investments — investments held and planned, with their cash flows by year.",
    ];
    for (i, line) in contents.iter().enumerate() {
        set_text(&mut ws, font, &format!("A{}", 12 + i), line, false);
    }
    set_text(
        &mut ws,
        font,
        "A15",
        "Changes from the Reserve Fund Study",
        true,
    );
    set_text(
        &mut ws,
        font,
        "A16",
        "The expenditures in this plan differ from the Reserve Fund Study where the Board has adjusted \
         the timing or cost of a project. The reasons for those adjustments are described in the \
         Spatac workbooks for the current and previous years.",
        false,
    );
    paragraph(&mut ws, 16, 3);
    ws.column_dimension_mut("A").set_width(42.0);
    ws.column_dimension_mut("B").set_width(60.0);
    lock(&mut ws);
    make_input(&mut ws, "B8");
    make_input(&mut ws, "B9");
    ws
}

/// Today's date as `YYYY-MM-DD`, in the computer's own time zone: an evening run in Toronto is
/// dated that evening, not the next day as the UTC date would have it.
pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Checks a date given on the command line: `YYYY-MM-DD`, and a real day.
pub fn parse_date(text: &str) -> Result<String, String> {
    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d")
        .ok()
        .filter(|_| text.len() == 10)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .ok_or_else(|| format!("{text} is not a date in the form YYYY-MM-DD"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_name_follows_the_source_suffix() {
        assert_eq!(
            default_output(Path::new("/x/Spatac-20261121.xlsx")),
            Some(PathBuf::from("/x/InvestmentPlan-20261121.xlsx"))
        );
        assert_eq!(
            default_output(Path::new("/x/Spatac-20261123b.xlsx")),
            Some(PathBuf::from("/x/InvestmentPlan-20261123b.xlsx"))
        );
        assert_eq!(
            default_output(Path::new("Spatac-20261121-review.xlsx")),
            Some(PathBuf::from("InvestmentPlan-20261121-review.xlsx"))
        );
        assert_eq!(default_output(Path::new("Spatac.xlsx")), None);
        assert_eq!(default_output(Path::new("Spatac-.xlsx")), None);
        assert_eq!(default_output(Path::new("Budget-20261121.xlsx")), None);
        assert_eq!(default_output(Path::new("Spatac-20261121.ods")), None);
    }

    #[test]
    fn dates_are_checked() {
        assert_eq!(parse_date("2026-11-21").as_deref(), Ok("2026-11-21"));
        assert!(parse_date("2026-02-30").is_err());
        assert!(parse_date("2026-1-5").is_err());
        assert!(parse_date("21/11/2026").is_err());
    }

    #[test]
    fn today_is_a_date() {
        let t = today();
        assert_eq!(t.len(), 10);
        assert!(t.starts_with("20"));
    }
}

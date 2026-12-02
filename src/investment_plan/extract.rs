//! The extraction itself: the two tabs, trimmed, with their formulas kept or turned into values.

use super::cover::cover;
use super::fonts::{FontSpec, cell_fonts};
use crate::diff::formula::{self, Token};
use crate::diff::model::parse_range;
use crate::diff::protection::unlocked_cells;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use umya_spreadsheet::structs::DefinedName;
use umya_spreadsheet::{CellRawValue, Workbook, Worksheet};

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
        // The names come back below, once each: only those the kept formulas use (design 20.4).
        ws.defined_names_mut().clear();
        trim(&mut ws, keep);
        refuse_errors(&ws)?;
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
                return Err(error_message(&sheet, coord, &e.to_string()));
            }
            CellRawValue::Empty => {
                value.set_value_string("");
            }
        }
        summary.formulas_to_values += 1;
    }
    Ok(())
}

/// Refuses a plan with a cell, formula or constant, that shows an error (design 20.4).
fn refuse_errors(ws: &Worksheet) -> Result<(), String> {
    let mut errors: Vec<((u32, u32), String)> = ws
        .cells()
        .iter()
        .filter_map(|c| match c.cell_value().raw_value() {
            CellRawValue::Error(e) => Some((
                (c.coordinate().row_num(), c.coordinate().col_num()),
                e.to_string(),
            )),
            _ => None,
        })
        .collect();
    errors.sort();
    match errors.first() {
        Some(((r, c), e)) => Err(error_message(ws.name(), (*c, *r), e)),
        None => Ok(()),
    }
}

/// The refusal for a cell at `coord` (column, row) that shows the error `e`.
fn error_message(sheet: &str, coord: (u32, u32), e: &str) -> String {
    format!(
        "{sheet}!{} holds the error {e}; fix it in the source workbook, recalculate and save it",
        formula::cell_name(coord.1, coord.0)
    )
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
pub(super) fn lock(ws: &mut Worksheet) {
    for cell in ws.cells_mut() {
        cell.style_mut().protection_mut().set_locked(true);
    }
    ws.sheet_protection_mut().set_sheet(true);
}

fn cell_number(wb: &Workbook, t: &Target, dr: u32, dc: u32) -> Option<f64> {
    let ws = wb.sheet_by_name(&t.sheet).ok()?;
    ws.cell((t.start.1 + dc, t.start.0 + dr))?.value_number()
}

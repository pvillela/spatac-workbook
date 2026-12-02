//! The checks themselves.

use super::problem::Problem;
use super::rules::{
    ADJ_VALIDATIONS, ALARMS, Alarm, Cells, FORMULAS, NAMES, Rule, SPATAC_TABS, VENDOR_TABS,
};
use crate::diff::formula::{self, Token};
use crate::diff::model::parse_range;
use crate::diff::protection::unlocked_cells;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::Path;
use umya_spreadsheet::structs::{
    ConditionalFormatValues, ConditionalFormattingOperatorValues, ConditionalFormattingRule,
    DataValidationValues,
};
use umya_spreadsheet::{CellRawValue, Workbook, Worksheet};

type Rect = ((u32, u32), (u32, u32));

struct Context<'a> {
    wb: &'a Workbook,
    names: BTreeMap<String, (String, Rect)>,
    unlocked: crate::diff::protection::Unlocked,
    problems: BTreeSet<Problem>,
}

impl Context<'_> {
    fn add(&mut self, sheet: &str, row: u32, col: u32, message: &str) {
        self.problems.insert(Problem::at(sheet, row, col, message));
    }

    fn add_name(&mut self, name: &str, message: &str) {
        self.problems.insert(Problem::whole(name, message));
    }

    fn is_unlocked(&self, sheet: &str, row: u32, col: u32) -> bool {
        self.unlocked
            .get(sheet)
            .is_some_and(|s| s.contains(&(row, col)))
    }
}

/// Checks the workbook at `path` and returns every problem found, sorted by place.
pub fn check(path: &Path) -> Result<Vec<Problem>, String> {
    let wb = umya_spreadsheet::reader::xlsx::read(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut cx = Context {
        names: BTreeMap::new(),
        unlocked: unlocked_cells(path)?,
        problems: BTreeSet::new(),
        wb: &wb,
    };
    names(&mut cx);
    for &(name, cells) in FORMULAS {
        formulas(&mut cx, name, cells);
    }
    validations(&mut cx);
    for alarm in ALARMS {
        alarms(&mut cx, alarm);
    }
    for ws in wb.sheet_collection() {
        errors(&mut cx, ws);
    }
    for tab in SPATAC_TABS.into_iter().chain(VENDOR_TABS) {
        match wb.sheet_by_name(tab) {
            Ok(ws) if ws.sheet_protection().is_some_and(|p| p.sheet()) => {}
            Ok(_) => {
                cx.problems
                    .insert(Problem::whole(tab, "the tab is not protected"));
            }
            Err(_) => {
                cx.problems
                    .insert(Problem::whole(tab, "the tab is missing"));
            }
        }
    }
    Ok(cx.problems.into_iter().collect())
}

fn names(cx: &mut Context) {
    let all = cx.wb.defined_names().iter().chain(
        cx.wb
            .sheet_collection()
            .iter()
            .flat_map(|s| s.defined_names()),
    );
    let mut broken = Vec::new();
    for dn in all {
        let address = dn.address();
        if address.contains("#REF!") {
            broken.push(dn.name().to_owned());
            continue;
        }
        let tokens = formula::tokenize(&address);
        if let [Token::Ref(r)] = tokens.as_slice()
            && let Some(sheet) = r.sheet.clone()
            && let Some(rect) = parse_range(&address)
        {
            cx.names.insert(dn.name().to_owned(), (sheet, rect));
        }
    }
    for n in broken {
        cx.add_name(&n, "the name points at #REF!");
    }
    let required = FORMULAS
        .iter()
        .map(|(n, _)| *n)
        .chain(NAMES.iter().copied())
        .chain(ALARMS.iter().map(|a| a.name));
    let missing: Vec<&str> = required.filter(|n| !cx.names.contains_key(*n)).collect();
    for n in missing {
        cx.add_name(n, "the name is missing");
    }
}

fn formulas(cx: &mut Context, name: &str, cells: Cells) {
    let Some((sheet, ((r1, c1), (r2, c2)))) = cx.names.get(name).cloned() else {
        return;
    };
    let Ok(ws) = cx.wb.sheet_by_name(&sheet) else {
        return;
    };
    let block_rows = |block: &str| {
        cx.names
            .get(block)
            .map(|(_, ((b1, _), (b2, _)))| (*b1, *b2))
    };
    let (rows, cols) = match cells {
        Cells::All | Cells::InputRows(_) | Cells::Items | Cells::Years => {
            frame(cells, ((r1, c1), (r2, c2)))
        }
        Cells::InsideBlock(block) => {
            let Some((b1, b2)) = block_rows(block) else {
                return;
            };
            (r1.max(b1 + 1)..=r2.min(b2.saturating_sub(1)), c1..=c2)
        }
        Cells::InBlock(block) => {
            let Some((b1, b2)) = block_rows(block) else {
                return;
            };
            (r1.max(b1)..=r2.min(b2), c1..=c2)
        }
    };
    let input_col = match cells {
        Cells::InputRows(n) => cx.names.get(n).map(|(_, ((_, c), _))| *c),
        _ => None,
    };
    let mut found = Vec::new();
    for r in rows {
        if let Some(ic) = input_col
            && !cx.is_unlocked(&sheet, r, ic)
        {
            continue;
        }
        for c in cols.clone() {
            let is_formula = ws.cell((c, r)).is_some_and(|cell| cell.is_formula());
            if !is_formula {
                found.push((r, c, "a formula is missing (copy it from the row above)"));
            } else if cx.is_unlocked(&sheet, r, c) {
                found.push((r, c, "a formula cell is unlocked"));
            }
        }
    }
    for (r, c, m) in found {
        cx.add(&sheet, r, c, m);
    }
}

fn validations(cx: &mut Context) {
    let Some((sheet, ((r1, item_col), (r2, _)))) = cx.names.get("Adj_Item").cloned() else {
        return;
    };
    let Ok(ws) = cx.wb.sheet_by_name(&sheet) else {
        return;
    };
    let mut covered: BTreeMap<(u32, u32), Vec<DataValidationValues>> = BTreeMap::new();
    if let Some(dvs) = ws.data_validations() {
        for dv in dvs.data_validation_list() {
            for range in dv.sequence_of_references().range_collection() {
                let Some(((a, b), (c, d))) = parse_range(&range.range()) else {
                    continue;
                };
                for r in a..=c {
                    for col in b..=d {
                        covered
                            .entry((r, col))
                            .or_default()
                            .push(dv.get_type().clone());
                    }
                }
            }
        }
    }
    let mut found = Vec::new();
    for r in r1..=r2 {
        if !cx.is_unlocked(&sheet, r, item_col) {
            continue;
        }
        for (offset, kind) in &ADJ_VALIDATIONS {
            let col = item_col + offset - 1;
            if !covered.get(&(r, col)).is_some_and(|k| k.contains(kind)) {
                found.push((
                    r,
                    col,
                    "the input has lost its validation (copy the row above)",
                ));
            }
            if !cx.is_unlocked(&sheet, r, col) {
                found.push((r, col, "an input cell is locked"));
            }
        }
        let reason = item_col + 4;
        if !cx.is_unlocked(&sheet, r, reason) {
            found.push((r, reason, "an input cell is locked"));
        }
    }
    for (r, c, m) in found {
        cx.add(&sheet, r, c, m);
    }
}

/// The rows and columns of `rect` that [`Cells::All`], [`Cells::Items`] or [`Cells::Years`] pick.
fn frame(cells: Cells, ((r1, c1), (r2, c2)): Rect) -> (RangeInclusive<u32>, RangeInclusive<u32>) {
    match cells {
        Cells::Items => (r1 + 1..=r2.saturating_sub(1), c1..=c2),
        Cells::Years => (r1..=r2, c1..=c2.saturating_sub(1)),
        _ => (r1..=r2, c1..=c2),
    }
}

/// Whether a conditional-format rule, on a range whose first cell is `first`, follows `rule`.
fn follows(rule: &ConditionalFormattingRule, first: (u32, u32), want: Rule) -> bool {
    let formula = rule.formula().map(|f| f.address_str());
    let formula = formula.as_deref().unwrap_or("");
    let expression = *rule.get_type() == ConditionalFormatValues::Expression;
    let against_zero = |op| {
        *rule.get_type() == ConditionalFormatValues::CellIs
            && *rule.operator() == op
            && formula.trim() == "0"
    };
    match want {
        Rule::Reads(name) => {
            expression
                && formula::tokenize(formula).iter().any(|t| match t {
                    Token::Text(text) => text
                        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
                        .any(|word| word == name),
                    Token::Ref(_) => false,
                })
        }
        Rule::OwnValue => {
            expression
                && formula::tokenize(formula).iter().any(|t| match t {
                    Token::Ref(r) => {
                        r.sheet.is_none()
                            && r.end.is_none()
                            && r.start.row == Some(first.0)
                            && r.start.col == Some(first.1)
                    }
                    Token::Text(_) => false,
                })
        }
        Rule::AboveZero => against_zero(ConditionalFormattingOperatorValues::GreaterThan),
        Rule::BelowZero => against_zero(ConditionalFormattingOperatorValues::LessThan),
    }
}

fn alarms(cx: &mut Context, alarm: &Alarm) {
    let Some((sheet, rect)) = cx.names.get(alarm.name).cloned() else {
        return;
    };
    let Ok(ws) = cx.wb.sheet_by_name(&sheet) else {
        return;
    };
    let mut covered = BTreeSet::new();
    for cf in ws.conditional_formatting_collection() {
        for range in cf.sequence_of_references().range_collection() {
            let Some(((a, b), (c, d))) = parse_range(&range.range()) else {
                continue;
            };
            if !cf
                .conditional_collection()
                .iter()
                .any(|rule| follows(rule, (a, b), alarm.rule))
            {
                continue;
            }
            for r in a..=c {
                for col in b..=d {
                    covered.insert((r, col));
                }
            }
        }
    }
    let (rows, cols) = frame(alarm.cells, rect);
    let mut found = Vec::new();
    for r in rows {
        for c in cols.clone() {
            if !covered.contains(&(r, c)) {
                found.push((r, c));
            }
        }
    }
    let message = format!("the cell has lost its alarm ({})", alarm.shows);
    for (r, c) in found {
        cx.add(&sheet, r, c, &message);
    }
}

fn errors(cx: &mut Context, ws: &Worksheet) {
    let found: Vec<(u32, u32, String)> = ws
        .cells()
        .iter()
        .filter_map(|c| match c.cell_value().raw_value() {
            CellRawValue::Error(e) => Some((
                c.coordinate().row_num(),
                c.coordinate().col_num(),
                format!("the cell shows the error {e}"),
            )),
            _ => None,
        })
        .collect();
    for (r, c, m) in found {
        cx.add(ws.name(), r, c, &m);
    }
}

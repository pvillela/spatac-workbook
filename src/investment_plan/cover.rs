//! The Cover tab.

use super::extract::lock;
use super::fonts::FontSpec;
use umya_spreadsheet::structs::{Border, PatternValues, SheetView, VerticalAlignmentValues};
use umya_spreadsheet::{Color, Worksheet};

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

pub(super) fn cover(
    source: &str,
    generated_on: &str,
    base_year: f64,
    font: &FontSpec,
) -> Worksheet {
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

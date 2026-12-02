//! `spatac-check` against small workbooks generated here.

use spatac_workbook::check::check;
use umya_spreadsheet::Workbook;
use umya_spreadsheet::structs::{
    ConditionalFormatValues, ConditionalFormatting, ConditionalFormattingOperatorValues,
    ConditionalFormattingRule, DataValidation, DataValidationValues, DataValidations, DefinedName,
    Formula, PatternValues,
};

fn name(wb: &mut Workbook, n: &str, address: &str) {
    let mut dn = DefinedName::default();
    dn.set_name(n);
    dn.set_address(address);
    wb.add_defined_names(dn);
}

/// A conditional format on `sqref` whose formula is `formula`.
fn alarm(sqref: &str, formula: &str) -> ConditionalFormatting {
    let mut f = Formula::default();
    f.set_string_value(formula);
    let mut rule = ConditionalFormattingRule::default();
    rule.set_type(ConditionalFormatValues::Expression)
        .set_priority(1)
        .set_formula(f);
    let mut cf = ConditionalFormatting::default();
    cf.sequence_of_references_mut().set_sqref(sqref);
    cf.add_conditional_collection(rule);
    cf
}

/// A "cell value" conditional format on `sqref`, comparing with 0 by `operator`.
fn sign_alarm(sqref: &str, operator: ConditionalFormattingOperatorValues) -> ConditionalFormatting {
    let mut f = Formula::default();
    f.set_string_value("0");
    let mut rule = ConditionalFormattingRule::default();
    rule.set_type(ConditionalFormatValues::CellIs)
        .set_operator(operator)
        .set_priority(1)
        .set_formula(f);
    let mut cf = ConditionalFormatting::default();
    cf.sequence_of_references_mut().set_sqref(sqref);
    cf.add_conditional_collection(rule);
    cf
}

/// Expenditures with a key column G (header row 1, items 2-4, ▼ End row 5); Adjustments with
/// one block: Item in A (inputs in rows 2-3) and its check in H; Medium_Term_Cashflow with a
/// checked row B11:D11 (▶ End in E), whose alarm covers B11:C11 only; Schedule_of_Investments
/// with a held block (label row 1, investments 2-3, ▼ End row 4) and a planned block (rows
/// 6-7), and a Term column G and a Name column A spanning both. The other alarms: on
/// Medium_Term_Cashflow, a negative-value grid B15:E16 (▶ End in E) whose alarm covers row 15
/// only, a check on its own value in J1 and one that reads the wrong cell in J2; on Expenditures,
/// two counts in T1 (greater than 0, right) and T2 (less than 0, wrong).
fn workbook() -> Workbook {
    let mut wb = umya_spreadsheet::new_file();
    wb.sheet_mut(0).unwrap().set_name("Expenditures");
    wb.new_sheet("Adjustments").unwrap();
    wb.new_sheet("Medium_Term_Cashflow").unwrap();
    wb.new_sheet("Schedule_of_Investments").unwrap();
    {
        let ws = wb.sheet_by_name_mut("Schedule_of_Investments").unwrap();
        // G3 (held) has lost its formula; A2 is a typed name, as held names are.
        for at in ["G2", "G6", "G7", "A6"] {
            ws.cell_mut(at)
                .set_formula("1")
                .set_formula_result_default("1");
        }
        ws.cell_mut("A2").set_value("A BANK - GIC");
        // A7 (planned) has lost its formula.
        ws.cell_mut("A7").set_value("typed over");
        ws.sheet_protection_mut().set_sheet(true);
    }
    {
        let ws = wb.sheet_by_name_mut("Medium_Term_Cashflow").unwrap();
        for c in ["B", "C", "D"] {
            ws.cell_mut(format!("{c}11").as_str())
                .set_formula("1")
                .set_formula_result_default("1");
        }
        ws.add_conditional_formatting_collection(alarm(
            "B11:C11",
            "ABS(B11-INDEX(Inv_PlannedTotals,1,1))>0.5",
        ));
        ws.add_conditional_formatting_collection(alarm("D11", "D11<0"));
        ws.add_conditional_formatting_collection(sign_alarm(
            "B15:D15",
            ConditionalFormattingOperatorValues::LessThan,
        ));
        // Planned investments: 750 in C16 is too small; 0.4 (B15) shows as 0; 5,000 (D15) is fine.
        ws.cell_mut("C16").set_value_number(750);
        ws.cell_mut("B15").set_value_number(0.4);
        ws.cell_mut("D15").set_value_number(5000);
        // An unlocked formula (K5), and one with the input look (K6), which is the user's.
        for at in ["K5", "K6"] {
            ws.cell_mut(at)
                .set_formula("1+1")
                .set_formula_result_default("2");
            ws.style_mut(at).protection_mut().set_locked(false);
        }
        ws.style_mut("K6")
            .fill_mut()
            .pattern_fill_mut()
            .set_pattern_type(PatternValues::Solid)
            .foreground_color_mut()
            .set_argb_str("FFFFF2CC");
        ws.add_conditional_formatting_collection(alarm("J1", "ABS(N(J1))>0.5"));
        ws.add_conditional_formatting_collection(alarm("J2", "ABS(N(K2))>0.5"));
    }
    {
        let ws = wb.sheet_by_name_mut("Expenditures").unwrap();
        ws.add_conditional_formatting_collection(sign_alarm(
            "T1",
            ConditionalFormattingOperatorValues::GreaterThan,
        ));
        ws.add_conditional_formatting_collection(sign_alarm(
            "T2",
            ConditionalFormattingOperatorValues::LessThan,
        ));
        ws.cell_mut("G1").set_value("Key");
        ws.cell_mut("G2")
            .set_formula("B2&C2")
            .set_formula_result_default("a");
        // G3 has lost its formula.
        ws.cell_mut("G3").set_value("typed over");
        ws.cell_mut("G4")
            .set_formula("B4&C4")
            .set_formula_result_default("#N/A");
        ws.cell_mut("G4").cell_value_mut().set_error("#N/A");
        ws.sheet_protection_mut().set_sheet(true);
    }
    {
        let ws = wb.sheet_by_name_mut("Adjustments").unwrap();
        for r in 2..=3 {
            for c in ["A", "B", "C", "D", "E"] {
                ws.style_mut(format!("{c}{r}").as_str())
                    .protection_mut()
                    .set_locked(false);
            }
        }
        ws.cell_mut("H2")
            .set_formula("A2")
            .set_formula_result_default("");
        // The Amount rule of D2:D3 reads the row below (D3), not its own.
        let mut dv = DataValidation::default();
        dv.set_type(DataValidationValues::Custom)
            .set_formula1("AND(ISNUMBER(D3),D3>0)");
        dv.sequence_of_references_mut().set_sqref("D2:D3");
        let mut dvs = DataValidations::default();
        dvs.add_data_validation_list(dv);
        ws.set_data_validations(dvs);
        // H3 is missing, and H2 is unlocked.
        ws.style_mut("H2").protection_mut().set_locked(false);
        // Adjustments is left unprotected.
    }
    name(&mut wb, "Exp_Key", "Expenditures!$G$1:$G$5");
    name(&mut wb, "Adj_Item", "Adjustments!$A$1:$A$4");
    name(&mut wb, "Adj_Check", "Adjustments!$H$1:$H$4");
    name(&mut wb, "Exp_Gone", "Expenditures!#REF!");
    name(&mut wb, "Inv_Held", "Schedule_of_Investments!$A$1:$H$4");
    name(&mut wb, "Inv_Planned", "Schedule_of_Investments!$A$6:$H$7");
    name(&mut wb, "Inv_Term", "Schedule_of_Investments!$G$1:$G$7");
    name(&mut wb, "Inv_Name", "Schedule_of_Investments!$A$1:$A$7");
    name(
        &mut wb,
        "MTC_PlannedMaturities",
        "Medium_Term_Cashflow!$B$11:$E$11",
    );
    name(&mut wb, "MTC_Years", "Medium_Term_Cashflow!#REF!");
    name(&mut wb, "MTC_NewInv", "Medium_Term_Cashflow!$B$15:$E$16");
    name(&mut wb, "Adj_Status", "Medium_Term_Cashflow!$J$1");
    name(&mut wb, "PB_RFSDifference", "Medium_Term_Cashflow!$J$2");
    name(&mut wb, "Exp_RFSTotalsCheck", "Expenditures!$T$1");
    name(&mut wb, "PB_RFSCostCheck", "Expenditures!$T$2");
    wb
}

fn problems(test: &str) -> Vec<String> {
    problems_of(test, &workbook())
}

fn problems_of(test: &str, wb: &Workbook) -> Vec<String> {
    let d = std::env::temp_dir().join(format!("check-tests-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("Spatac-20261124.xlsx");
    umya_spreadsheet::writer::xlsx::write(wb, &path).unwrap();
    check(&path)
        .unwrap()
        .iter()
        .map(|p| p.to_string())
        .collect()
}

fn has(problems: &[String], text: &str) -> bool {
    problems.iter().any(|p| p == text)
}

#[test]
fn every_problem_is_reported() {
    let p = problems("every");
    for expected in [
        "Expenditures!G3: a formula is missing (copy it from the row above)",
        "Expenditures!G4: the cell shows the error #N/A",
        "Adjustments!H3: a formula is missing (copy it from the row above)",
        "Adjustments!H2: a formula cell is unlocked",
        "Adjustments!B2: the input has lost its validation (copy the row above)",
        "Adjustments: the tab is not protected",
        "RFS_fvalues: the tab is missing",
        "Exp_Gone: the name points at #REF!",
        "Cfg_BaseYear: the name is missing",
        "Schedule_of_Investments!G3: a formula is missing (copy it from the row above)",
        "Schedule_of_Investments!A7: a formula is missing (copy it from the row above)",
        "Medium_Term_Cashflow!D11: the cell has lost its alarm (the red format when it differs \
         from Inv_PlannedTotals)",
        "Medium_Term_Cashflow!B16: the cell has lost its alarm (the red format when it is \
         negative)",
        "Medium_Term_Cashflow!D16: the cell has lost its alarm (the red format when it is \
         negative)",
        "Medium_Term_Cashflow!J2: the cell has lost its alarm (the red format when it is not 0)",
        "Expenditures!T2: the cell has lost its alarm (the red format when a year's cost differs)",
        "PB_RFSBalanceCheck: the name is missing",
        "Medium_Term_Cashflow!C16: a planned investment of 750 is under $1,000: adjust the cash \
         so that it is zero",
        "Medium_Term_Cashflow!K5: a formula cell is unlocked",
        "MTC_Years: the name points at #REF!",
        "Adjustments!D2: the input's rule checks another cell (copy the rule of another block)",
    ] {
        assert!(has(&p, expected), "{expected} not in {p:#?}");
    }
}

#[test]
fn good_cells_are_not_reported() {
    let p = problems("good");
    for clean in [
        "Expenditures!G2",
        "Expenditures!G5",
        "Adjustments!H1",
        "Adjustments!H4",
        "Medium_Term_Cashflow!B11",
        "Medium_Term_Cashflow!C11",
        "Medium_Term_Cashflow!E11",
        "Medium_Term_Cashflow!B15",
        "Medium_Term_Cashflow!D15",
        "Medium_Term_Cashflow!E16",
        "Medium_Term_Cashflow!J1",
        "Medium_Term_Cashflow!K6",
        "Medium_Term_Cashflow!B15",
        "Medium_Term_Cashflow!D15",
        "Expenditures!T1",
        "Schedule_of_Investments!G1",
        "Schedule_of_Investments!G4",
        "Schedule_of_Investments!G5",
        "Schedule_of_Investments!A2",
        "Schedule_of_Investments!A3",
    ] {
        assert!(
            !p.iter().any(|x| x.starts_with(&format!("{clean}:"))),
            "{clean} reported: {p:#?}"
        );
    }
    assert!(!p.iter().any(|x| x.starts_with("Expenditures:")));
    assert!(!has(&p, "MTC_Years: the name is missing"), "{p:#?}");
}

#[test]
fn problems_follow_the_tab_order() {
    let p = problems("tabs");
    let first = |prefix: &str| p.iter().position(|x| x.starts_with(prefix)).unwrap();
    let last = |prefix: &str| p.iter().rposition(|x| x.starts_with(prefix)).unwrap();
    // Expenditures, Adjustments, Medium_Term_Cashflow, Schedule_of_Investments, as in the file.
    assert!(last("Expenditures!") < first("Adjustments!"), "{p:#?}");
    assert!(
        last("Adjustments!") < first("Medium_Term_Cashflow!"),
        "{p:#?}"
    );
    assert!(
        last("Medium_Term_Cashflow!") < first("Schedule_of_Investments!"),
        "{p:#?}"
    );
}

#[test]
fn problems_are_in_sheet_and_row_order() {
    let p = problems("order");
    let adj: Vec<&String> = p.iter().filter(|x| x.starts_with("Adjustments!")).collect();
    let rows: Vec<u32> = adj
        .iter()
        .map(|x| {
            let cell = &x["Adjustments!".len()..x.find(':').unwrap()];
            cell.trim_start_matches(char::is_alphabetic)
                .parse()
                .unwrap()
        })
        .collect();
    assert!(rows.windows(2).all(|w| w[0] <= w[1]), "{adj:#?}");
}

#[test]
fn a_deleted_block_name_is_reported() {
    // Inv_Held is read only to find the held block, not by any formula check's own column.
    let mut wb = workbook();
    wb.defined_names_mut().retain(|d| d.name() != "Inv_Held");
    let p = problems_of("block-name", &wb);
    assert!(has(&p, "Inv_Held: the name is missing"), "{p:#?}");
    assert!(!has(
        &problems("block-name-kept"),
        "Inv_Held: the name is missing"
    ));
}

//! `spatac-check` against small workbooks generated here.

use spatac_workbook::check::check;
use umya_spreadsheet::Workbook;
use umya_spreadsheet::structs::{
    ConditionalFormatValues, ConditionalFormatting, ConditionalFormattingRule, DefinedName, Formula,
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

/// Expenditures with a key column G (header row 1, items 2-4, ▼ End row 5); Adjustments with
/// one block: Item in A (inputs in rows 2-3) and its check in H; Medium_Term_Cashflow with a
/// checked row B11:D11 (▶ End in E), whose alarm covers B11:C11 only; Schedule_of_Investments
/// with a held block (label row 1, investments 2-3, ▼ End row 4) and a planned block (rows
/// 6-7), and a Term column G and a Name column A spanning both.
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
    }
    {
        let ws = wb.sheet_by_name_mut("Expenditures").unwrap();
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
    wb
}

fn problems(test: &str) -> Vec<String> {
    let d = std::env::temp_dir().join(format!("check-tests-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = d.join("Spatac-20261124.xlsx");
    umya_spreadsheet::writer::xlsx::write(&workbook(), &path).unwrap();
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

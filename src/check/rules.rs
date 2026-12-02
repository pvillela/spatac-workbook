//! What is checked: the tabs, the formula columns, the names, the alarms and the validations.

use umya_spreadsheet::structs::DataValidationValues;

/// The tabs Spatac maintains, all protected.
pub(super) const SPATAC_TABS: [&str; 7] = [
    "README",
    "Expenditures",
    "Adjustments",
    "Medium_Term_Cashflow",
    "Schedule_of_Investments",
    "Projected_Balances",
    "Settings",
];

/// The vendor's tabs, protected too (design 17.6): they are unprotected only to paste a new RFS.
pub(super) const VENDOR_TABS: [&str; 3] = ["RFS_info", "RFS_fvalues", "RFS_cashflow"];

/// Which cells of a named range must hold formulas.
#[derive(Clone, Copy)]
pub(super) enum Cells {
    /// Every cell.
    All,
    /// All but the first row (the header) and the last (▼ End).
    Items,
    /// All but the last column (▶ End).
    Years,
    /// The rows whose cell in the named column is an input.
    InputRows(&'static str),
    /// The rows of the named block, inside its frame: all but its first row (a label) and its
    /// last (▼ End). For a column name that spans several blocks.
    InsideBlock(&'static str),
    /// Every row of the named block, which has no frame rows.
    InBlock(&'static str),
}

/// The formula columns, by name.
pub(super) const FORMULAS: &[(&str, Cells)] = &[
    ("Exp_Key", Cells::Items),
    ("Exp_Key2", Cells::Items),
    ("Exp_Check", Cells::Items),
    ("Exp_AdjLabel", Cells::Items),
    ("Exp_Current", Cells::Items),
    ("Exp_NextYear", Cells::Items),
    ("Exp_Adjusted", Cells::Items),
    ("Adj_FromAmount", Cells::InputRows("Adj_Item")),
    ("Adj_ToAmount", Cells::InputRows("Adj_Item")),
    ("Adj_Check", Cells::InputRows("Adj_Item")),
    ("MTC_Contributions", Cells::Years),
    ("MTC_Expenditures", Cells::Years),
    ("MTC_Maturities", Cells::Years),
    ("MTC_PlannedMaturities", Cells::Years),
    ("MTC_NewInvTotal", Cells::Years),
    ("MTC_ClosingCash", Cells::Years),
    ("MTC_MinCash", Cells::Years),
    ("MTC_RFSExpenditures", Cells::Years),
    ("MTC_RevisedExpenditures", Cells::Years),
    ("MTC_ExpVariance", Cells::Years),
    // Schedule_of_Investments: the calculated columns of every held row, typed in or empty
    // (design 18.9), and every column of the planned rows but the Grid # (M) and the dates (B,
    // C), which planned investments have none of.
    ("Inv_Term", Cells::InsideBlock("Inv_Held")),
    ("Inv_AnnualInterest", Cells::InsideBlock("Inv_Held")),
    ("Inv_MaturityValue", Cells::InsideBlock("Inv_Held")),
    ("Inv_LastYearCash", Cells::InsideBlock("Inv_Held")),
    ("Inv_PurchaseYear", Cells::InsideBlock("Inv_Held")),
    ("Inv_DueYear", Cells::InsideBlock("Inv_Held")),
    ("Inv_HeldFlows", Cells::Items),
    ("Inv_Name", Cells::InBlock("Inv_Planned")),
    ("Inv_Amount", Cells::InBlock("Inv_Planned")),
    ("Inv_Rate", Cells::InBlock("Inv_Planned")),
    ("Inv_Compounding", Cells::InBlock("Inv_Planned")),
    ("Inv_Term", Cells::InBlock("Inv_Planned")),
    ("Inv_AnnualInterest", Cells::InBlock("Inv_Planned")),
    ("Inv_MaturityValue", Cells::InBlock("Inv_Planned")),
    ("Inv_LastYearCash", Cells::InBlock("Inv_Planned")),
    ("Inv_PurchaseYear", Cells::InBlock("Inv_Planned")),
    ("Inv_DueYear", Cells::InBlock("Inv_Planned")),
    ("Inv_PlannedFlows", Cells::All),
    ("Inv_HeldTotals", Cells::All),
    ("Inv_PlannedTotals", Cells::All),
    ("Inv_Totals", Cells::All),
    ("PB_Year", Cells::All),
    ("PB_RFSOpening", Cells::All),
    ("PB_RFSCost", Cells::All),
    ("PB_RFSContrib", Cells::All),
    ("PB_RFSInterest", Cells::All),
    ("PB_RFSBalance", Cells::All),
    ("PB_RFSDifference", Cells::All),
    ("PB_Opening", Cells::All),
    ("PB_Cost", Cells::All),
    ("PB_Contributions", Cells::All),
    ("PB_Interest", Cells::All),
    ("PB_Balance", Cells::All),
    ("PB_Variance", Cells::All),
    ("PB_Inflator", Cells::All),
    // The workbook's helper columns beside the vendor's data on the RFS tabs.
    ("RFS_Info_Key", Cells::All),
    ("RFS_Info_Check", Cells::All),
    ("RFS_Fv_Key", Cells::All),
];

/// Other names the workbook relies on.
pub(super) const NAMES: &[&str] = &[
    "Cfg_BaseYear",
    "Cfg_ShortInflationYears",
    "Cfg_ShortInterestYears",
    "Cfg_YearsBetweenRFS",
    "RFS_Fv_Items",
    "Exp_AdjustedYears",
    "Adj_Item",
    "Adj_From",
    "Adj_To",
    "Adj_Amount",
    "Adj_Reason",
    "Adj_YearChoices",
    "MTC_Years",
    "MTC_HeldBoughtThisYear",
];

/// How an alarm's conditional format is recognised.
#[derive(Clone, Copy)]
pub(super) enum Rule {
    /// A formula rule that reads this name: the figure the cell is checked against.
    Reads(&'static str),
    /// A formula rule on the cell's own value only.
    OwnValue,
    /// A "cell value greater than 0" rule: a count of disagreements.
    AboveZero,
    /// A "cell value less than 0" rule.
    BelowZero,
}

/// One alarm: the cells of a named range (as [`Cells`] picks them), each of which must carry a
/// conditional format following the rule; and what the format shows, for the report.
pub(super) struct Alarm {
    pub name: &'static str,
    pub cells: Cells,
    pub rule: Rule,
    pub shows: &'static str,
}

/// Every alarm and highlight in the workbook: a check cell or row that turns red when it
/// disagrees with what it is checked against (design 18.2, 19.3), and the shading of adjusted
/// amounts on Expenditures.
pub(super) const ALARMS: &[Alarm] = &[
    Alarm {
        name: "Exp_RFSTotalsCheck",
        cells: Cells::All,
        rule: Rule::AboveZero,
        shows: "the red format when a year's RFS total does not add up",
    },
    Alarm {
        name: "Exp_RFSTotals",
        cells: Cells::All,
        rule: Rule::Reads("RFS_Fv_Totals"),
        shows: "the red format when it differs from RFS_Fv_Totals",
    },
    Alarm {
        name: "Exp_Adjusted",
        cells: Cells::Items,
        rule: Rule::Reads("RFS_Fv_Values"),
        shows: "the shading when it differs from the RFS",
    },
    Alarm {
        name: "Adj_Status",
        cells: Cells::All,
        rule: Rule::OwnValue,
        shows: "the dark red text when a row needs attention",
    },
    Alarm {
        name: "MTC_PlannedMaturities",
        cells: Cells::Years,
        rule: Rule::Reads("Inv_PlannedTotals"),
        shows: "the red format when it differs from Inv_PlannedTotals",
    },
    Alarm {
        name: "MTC_NewInv",
        cells: Cells::Years,
        rule: Rule::BelowZero,
        shows: "the red format when it is negative",
    },
    Alarm {
        name: "PB_RFSCostCheck",
        cells: Cells::All,
        rule: Rule::AboveZero,
        shows: "the red format when a year's cost differs",
    },
    Alarm {
        name: "PB_RFSBalanceCheck",
        cells: Cells::All,
        rule: Rule::AboveZero,
        shows: "the red format when a year's balance differs",
    },
    Alarm {
        name: "PB_RFSCost",
        cells: Cells::All,
        rule: Rule::Reads("RFS_Cf_Cost"),
        shows: "the red format when it differs from RFS_Cf_Cost",
    },
    Alarm {
        name: "PB_RFSDifference",
        cells: Cells::All,
        rule: Rule::OwnValue,
        shows: "the red format when it is not 0",
    },
];

/// The Adjustments input columns and the validation each needs.
pub(super) const ADJ_VALIDATIONS: [(u32, DataValidationValues); 4] = [
    (1, DataValidationValues::List),
    (2, DataValidationValues::List),
    (3, DataValidationValues::List),
    (4, DataValidationValues::Custom),
];

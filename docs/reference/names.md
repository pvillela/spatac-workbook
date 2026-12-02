# Defined names

Every name is workbook-wide. The prefix says which tab it points at. Do not rename or delete a
name: formulas and the command-line tools depend on them.

## Inserting rows

A name grows when a row is inserted **inside** it. Each list of rows on *Expenditures* and the
Held section of *Schedule_of_Investments* is framed so that this happens wherever you insert:

- **At the top**, the frame is the row above the first entry: the header row on *Expenditures*
  (row 7), the "Held" label on *Schedule_of_Investments* (row 6). It is part of the names, so a
  row inserted just below it is inside them.
- **At the bottom**, the frame is the grey **▼ End** row, which is also part of the names.
  Insert new rows **above** it. A row inserted below ▼ End is outside the names.

The frame rows hold no amounts, so totals and lookups are unaffected. **Do not delete the header
row, the Held label or a ▼ End row**: the names would then stop at the first or last entry
again, and an insert at that edge would fall outside them.

## *Settings* (`Cfg_`)

| Name | Cell | Meaning |
|---|---|---|
| `Cfg_BaseYear` | B4 | The current year. |
| `Cfg_MinTarget` | B5 | The minimum target cash balance (Board policy). |
| `Cfg_MinTargetYear` | B6 | The year whose dollars the minimum target is stated in. |
| `Cfg_NewInvRate` | B7 | The interest rate assumed for planned investments. |
| `Cfg_ShortInflationYears` | B8 | How many years from the study year the RFS applies its short-term inflation rate; the long-term rate applies after them. |
| `Cfg_ShortInterestYears` | B9 | How many years, from the study year on, the RFS earns its short-term interest rate; the long-term rate applies after them. |
| `Cfg_YearsBetweenRFS` | B10 | How many years pass between RFS updates. The what-if summary on *Projected_Balances* runs this many years past the RFS's last year, to cover the next RFS. |

## *Expenditures* (`Exp_`)

Each column name runs from the header row (7) through the ▼ End row (for example, row 250 in
the workbook as delivered).

| Name | Column | Name | Column |
|---|---|---|---|
| `Exp_RowNumber` | A | `Exp_AdjLabel` | J |
| `Exp_Item` | B | `Exp_Approved` | L |
| `Exp_Element` | C | `Exp_Actual` | M |
| `Exp_GL` | D | `Exp_MidEst` | N |
| `Exp_GLName` | E | `Exp_LateEst` | O |
| `Exp_SpatacRow` | F | `Exp_Current` | P |
| `Exp_Key` | G | `Exp_Notes` | Q |
| `Exp_Key2` | H | `Exp_NextYear` | S |
| `Exp_Check` | I | | |

| Name | Range | Meaning |
|---|---|---|
| `Exp_Adjusted` | V7:AY250 | Adjusted RFS amount per item and year: the RFS amount with the *Adjustments* tab applied. |
| `Exp_RFSTotalsCheck` | T1 | The number of years whose RFS total does not add up. |
| `Exp_RFSTotals` | V3:AY3 | The RFS total (sum of items) per year, checked against the vendor's yearly totals. |
| `Exp_AdjustedYears` | V6:AY6 | The years of `Exp_Adjusted`: the RFS study year and the 29 after it. Numbers, green and invisible; the headings in row 7 show them as text, so that the column totals do not add them. |

## *Adjustments* (`Adj_`)

Each column name runs from the first block's header row (6) to the last block's closing row
(65), so a row inserted inside any block is inside them.

| Name | Column | Meaning |
|---|---|---|
| `Adj_Item` | A | The item, as its *Expenditures* adjustment label. |
| `Adj_From`, `Adj_To` | B, C | Year from and Year to, or **none**. |
| `Adj_Amount` | D | The amount typed. |
| `Adj_Reason` | E | The reason for the change. |
| `Adj_FromAmount`, `Adj_ToAmount` | F, G | What leaves Year from, in its dollars; what arrives in Year to, in its dollars. |
| `Adj_Check` | H | The row's check. |
| `Adj_YearChoices` | J6:J36 (hidden) | The choices for Year from and Year to: **none** and the RFS's 30 years. |
| `Adj_Status` | A2 | **Checks: OK**, or the number of rows that need attention. |

## *Medium_Term_Cashflow* (`MTC_`)

Each covers columns B–H of its row: the six year columns and the grey **▶ End** column. Never
delete ▶ End.

| Name | Row | Name | Row |
|---|---|---|---|
| `MTC_Years` | 3 | `MTC_ClosingCash` | 21 |
| `MTC_OpeningCash` | 5 | `MTC_CarryOver` | 23 |
| `MTC_Payables` | 6 | `MTC_Adjustment` | 24 |
| `MTC_Contributions` | 8 | `MTC_MinCash` | 26 |
| `MTC_Expenditures` | 9 | `MTC_RFSExpenditures` | 30 |
| `MTC_Maturities` | 10 | `MTC_RevisedExpenditures` | 31 |
| `MTC_PlannedMaturities` | 11 | `MTC_ExpVariance` | 32 |
| `MTC_HeldBoughtThisYear` | 12 | `MTC_RFSBalance` | 34 |
| `MTC_NewInvTotal` | 14 | `MTC_ProjectedBalance` | 35 |
| `MTC_NewInv` | 15–19 | `MTC_BalanceVariance` | 36 |

Three more names cover areas rather than a single row:

- `MTC_Title` is A1.
- `MTC_CashSection` is A3:H26.
- `MTC_ComparisonSection` is A30:H32.

The extraction tool keeps these.

## *Schedule_of_Investments* (`Inv_`)

| Name | Range | Meaning |
|---|---|---|
| `Inv_Name` … `Inv_DueYear` | columns A–L, rows 6–80 | Each investment field, held and planned: one name per column, `Inv_` and a short form of its heading (`Inv_Name`, `Inv_Due`, `Inv_Purchased`, `Inv_Amount`, `Inv_Rate`, `Inv_Compounding`, `Inv_Term`, `Inv_AnnualInterest`, `Inv_MaturityValue`, `Inv_LastYearCash`, `Inv_PurchaseYear`, `Inv_DueYear`). Exception: Book value (D) is `Inv_Amount`. They span the Total of held investments row (48), which is blank in A–L, and the blank row below it (49), too. |
| `Inv_Held` | A6:X47 | The held investments, from the Held label to ▼ End. |
| `Inv_HeldTotals` | N48:X48 | Total of the held investments' cash flows per year. |
| `Inv_Planned` | A51:X80 | The planned investments. |
| `Inv_PlannedTotals` | N81:X81 | Total of the planned investments' cash flows per year. *Medium_Term_Cashflow* row 11 is checked against it. |
| `Inv_Years` | N5:X5 | The years of the cash-flow columns. |
| `Inv_YearFlows` | N6:X80 | Cash flows, held and planned. It spans the Total of held investments row (48) and the blank row below it (49) too: add up `Inv_HeldFlows` and `Inv_PlannedFlows` instead. |
| `Inv_HeldFlows` | N6:X47 | Cash flows, held only. |
| `Inv_PlannedFlows` | N51:X80 | Cash flows, planned only. |
| `Inv_Totals` | N82:X82 | Total cash flows per year: the two totals added up. |
| `Inv_Title` | A1 | The title. |

## *Projected_Balances* (`PB_`)

| Name | Range | Meaning |
|---|---|---|
| `PB_RFSCostCheck`, `PB_RFSBalanceCheck` | F12, I12 | The number of years whose recomputed cost, or balance, differs from *RFS_cashflow*. |
| `PB_StartYear` | P4 | The year the what-if starts in: the current year. |
| `PB_OpeningBalance` | P5 | The opening balance of the current year. |
| `PB_ContribFixedThrough` | P6 | Last year whose contribution increase follows the RFS schedule. |
| `PB_CatchUp` | P7:P9 | Increases in the three years after it. |
| `PB_SubsequentIncrease` | P10 | The increase after those. |
| `PB_RFSLowest`, `PB_Lowest` | B5:G7, R5:W7 | The margins' lowest and first negative values, with their years: the RFS's over its first 30 years; the what-if's from the current year through the RFS's last year plus `Cfg_YearsBetweenRFS`. |
| `PB_Year` | column A, rows 14–63 | The years. |
| `PB_RFSOpening`, `PB_RFSCost`, `PB_RFSIncrease`, `PB_RFSContrib`, `PB_RFSRate`, `PB_RFSInterest`, `PB_RFSBalance`, `PB_RFSDifference`, `PB_RFSMargin`, `PB_RFSMarginInflated`, `PB_RFSMarginPV`, `PB_RFSPerUnitMonth` | columns B–M, rows 14–63 | The RFS, recomputed from its inputs. `PB_RFSDifference` is the recomputed balance minus *RFS_cashflow*'s, in whole dollars. |
| `PB_Opening`, `PB_Cost`, `PB_Increase`, `PB_Contributions`, `PB_Rate`, `PB_Interest`, `PB_Balance`, `PB_Variance`, `PB_Margin`, `PB_MarginInflated`, `PB_MarginPV`, `PB_PerUnitMonth` | columns O–Z, rows 14–63 | The what-if. `PB_Variance` is the difference from the RFS balance. |
| `PB_Inflator` | column AB, rows 14–63 | The inflation factor from the study year: the short-term rate for `Cfg_ShortInflationYears` years, the long-term rate after. The *Adjustments* tab inflates and deflates with it. |

## RFS tabs (`RFS_`)

| Name | Range |
|---|---|
| `RFS_Info_Key`, `RFS_Info_Check` | *RFS_info* J1:J400, K1:K400 |
| `RFS_Fv_Key` | *RFS_fvalues* BC1:BC400 |
| `RFS_Fv_Values` | *RFS_fvalues* C1:AZ400 |
| `RFS_Fv_Years` | *RFS_fvalues* C9:AZ9 |
| `RFS_Fv_Totals` | *RFS_fvalues* C10:AZ10 |
| `RFS_Fv_Items` | *RFS_fvalues* C15:AZ400: the item rows, below the Item header. *Expenditures* and *Projected_Balances* add them up for each year's RFS total. |
| `RFS_Cf_Year`, `RFS_Cf_Cost`, `RFS_Cf_Interest`, `RFS_Cf_Contrib`, `RFS_Cf_Balance` | *RFS_cashflow* A, B, C, D, G (rows 1–200) |
| `RFS_StudyYear` | *RFS_cashflow* A15 |
| `RFS_Units`, `RFS_MinBalance`, `RFS_OpeningBalance`, `RFS_PresentContribution` | *RFS_cashflow* C6, C10, C11, C12 |
| `RFS_ShortInterest`, `RFS_LongInterest` | *RFS_cashflow* G7, G8 |
| `RFS_ShortInflation`, `RFS_LongInflation` | *RFS_cashflow* K7, K8 |
| `RFS_CatchUpIncreases`, `RFS_SubsequentIncrease` | *RFS_cashflow* K9:K11, K12 |

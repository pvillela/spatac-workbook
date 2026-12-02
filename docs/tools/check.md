# spatac-check

`spatac-check` checks the integrity of a Spatac workbook. Run it after editing the workbook by
hand, especially after inserting rows, and before sharing it.

For example:

```
spatac-check-v1_0_0 Spatac-20261124.xlsx
```

(The name carries the tool's version: see [Installing the tools](install.md).)

Save the workbook in Excel or LibreOffice first: the tool reads the saved file and does not
recalculate it.

## What it checks

- **Missing formulas.** A formula is missing from a cell that should hold one, on these tabs:
  - *Expenditures*: the key, check, adjustment-label, Current estimate, next-year and adjusted
    columns, in every item row;
  - *Adjustments*: the From-year amount, To-year amount and Check columns, in every input row of
    every block. A row inserted into a block starts without them; see
    [Adding rows to an Adjustments block](../purposes/track-projects.md#adding-rows-to-an-adjustments-block);
  - *Medium_Term_Cashflow*: contributions, revised expenditures, both maturities rows, the
    planned new investments total, closing cash, minimum cash and the RFS-versus-Revised
    expenditure rows, in every year column;
  - *Schedule_of_Investments*: in every held row, typed in or empty, the calculated columns
    (G–L and the years from N); in every planned row, every column but the dates (B, C) and the
    Grid # (M); and the three total rows. A row inserted into the Held block starts without its
    formulas; see [Updating the plan](../purposes/investment-plan.md#updating-the-plan);
  - *Projected_Balances*: the years, and in both projections the opening balance,
    expenditures, contributions, interest, closing balance and difference columns, plus the
    inflator, in every year;
  - *RFS_info* (J:K) and *RFS_fvalues* (BC): the workbook's helper columns beside the vendor's
    data, in every row.

  Other formulas are not checked for gaps: the remaining columns of *Projected_Balances*
  (increases, rates, margins), and the headings and summaries above the blocks. *README*, *RFS_cashflow* and *Settings* hold no
  formulas.
- **Names.** A defined name that is missing, or that points at `#REF!` because the cells it
  named were deleted. Every name in the [reference](../reference/names.md) is required.
- **Errors.** A cell whose last calculated result is an error, such as `#N/A` or `#REF!`, on any
  tab.
- **Validations.** An *Adjustments* input row whose Item, Year from or Year to has lost its
  dropdown, or whose Amount has lost its rule or has a rule that checks another cell than the
  one typed into. *Adjustments* is the only tab with validations.
- **Alarms.** A cell that has lost the conditional format that marks it when something is
  wrong. Every alarm in the workbook is checked:
  - *Expenditures*: T1, the count of RFS years whose totals don't add up, red above 0; the RFS
    total row (row 3 of the adjusted RFS block), red where it differs from the vendor's yearly
    total; and the adjusted amounts, shaded orange where they differ from the RFS;
  - *Adjustments*: A2, in dark red when rows need attention;
  - *Medium_Term_Cashflow*: row 11, red where it disagrees with the planned investments' total on
    *Schedule_of_Investments*; and the planned new investments grid (rows 15–19), red when an
    amount is negative;
  - *Projected_Balances*: F12 and I12, the counts of years whose recomputed cost or balance
    differs from *RFS_cashflow*, red above 0; and the recomputed costs (column C) and balance
    differences (column I), red in a year that differs.
- **Small planned investments.** A planned new investment on *Medium_Term_Cashflow*'s grid
  (rows 15–19) between $1 and $1,000 in whole dollars. The rule is to bring such an investment to
  zero by adjusting the cash: see
  [The adjustment to minimum cash balance](../purposes/investment-plan.md#the-adjustment-to-minimum-cash-balance).
- **Protection.** A tab left unprotected (all ten are protected), a formula cell that is
  unlocked on any tab, or an *Adjustments* input cell that is locked. A formula in a yellow input
  cell is the user's and may be unlocked: one typed into an estimate, or *Projected_Balances*
  P8:P10, which hold a formula until typed over.

## The report

Every problem is listed, by tab and cell, in the order of the tabs in the workbook and then of
the rows; problems with a missing tab or a name come last:

```
Spatac-20261124.xlsx: 3 problem(s)
- Adjustments!F45: a formula is missing (copy it from the row above)
- Adjustments!G45: a formula is missing (copy it from the row above)
- Adjustments!H45: a formula is missing (copy it from the row above)
```

When nothing is wrong it says `no problems found`. The exit status is 0 when the workbook is
clean, 1 when a problem was found, and 2 when the file could not be read.

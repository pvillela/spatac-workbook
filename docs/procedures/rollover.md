# January rollover

Once a year, in mid to late January, the workbook moves forward a year. The base year goes
from, say, 2026 to 2027: 2027 becomes the current year and 2028 the next year. Do it once the
prior year's closing figures are in and the Board's November decisions for the new year are
recorded on the *Adjustments* tab.

**The order matters.** You must update each tab in the order they are listed below.

## Before you start

1. Save the workbook under the new date, such as `Spatac-20270120.xlsx`. The previous file is the
   record of last year.
2. Unprotect *Expenditures*. The other tabs stay protected: everything the rollover changes on
   them is a yellow cell.

## 1. *Expenditures* tab

1. **Approved for the new year.** Copy the next year's adjusted values (column S, from row 8 down to the row
   above ▼ End) and paste **values only** into **Approved** cell L8.

   - Excel: Paste Special › Values.
   - LibreOffice: Paste Special › Values Only.

   This is the RFS amount with the Board's adjustments: what the Board approved in November,
   for every item.
2. **Clear** the old year's inputs: Actuals to date (M), Mid-year estimate (N) and Late-year
   estimate (O).
3. **Working notes** (Q): clear or shorten the notes that were about the year just ended.
4. Clear or update the "as of" notes in row 6.

## 2. *Adjustments* tab

Changes approved from now on go in the **next block** (for example, "Approved in 2027" after
the 2027 rollover). The earlier blocks stay as they are: all blocks apply together. The
adjustments are not moved or cleared at the rollover; only a [new RFS](new-rfs.md) empties the
blocks.

## 3. *Settings* tab

Change **Base year** (B4) to the new year. Every year heading and RFS lookup moves with it,
*Medium_Term_Cashflow*'s year columns included.

## 4. *Expenditures* tab

Then, on *Expenditures*, **fold the year just ended** in the adjusted expenditures block:
select its whole column (for example, the column headed "2026"), then Data › Group (LibreOffice:
Data › Group and Outline › Group), so that it joins the folded past years, and collapse the
group with its **−** button. Past years do not affect the plan; folding only keeps them out of
the way.

Protect *Expenditures* again.

## 5. *Medium_Term_Cashflow* tab

The year headings (row 3) have already moved with the base year, but the figures typed under
them have not: column B, now headed with the new year, still holds the year just ended. Transfer
the typed figures one column to the left by copying and pasting. **Copy and paste; never cut, drag or delete-shift cells,
and never delete or insert columns**: moving cells rewrites the formulas that point at them.

1. **Check the old year's planned investments.** Each investment bought in the year just ended
   was typed into *Schedule_of_Investments* and taken off the planned amounts when it was
   bought (see [Updating the plan](../purposes/investment-plan.md#updating-the-plan)). Anything
   still in *Medium_Term_Cashflow* column B, rows 15–18, was planned but never bought, and is dropped in the next
   step.
2. **Transfer the typed figures one column to the left**, range by range: **copy** the range, paste it
   one column to its left, then clear the cells in the range's last column (G).
   - **D6:G6** (payables), pasted at C6;
   - **C15:G18** (the 1- to 4-year investments), pasted at B15;
   - **C23:G24** (the carry-over and the adjustment), pasted at B23.
3. In the unlikely event that a copied range held a formula, check that it still refers to the
   right cells, and correct it if not.
4. Type the new year's **opening cash balance** (B5) and **payables** (B6) from the prior year's
   closing financial statements.
5. Update the planned new investments grid values to reflect the updated opening cash balance.
6. Update the date in the title (A1).

## 6. *Schedule_of_Investments* tab

The Held block is rolled over without moving cells, too: matured investments are cleared and
the list is sorted to close the gaps.

1. **Clear** the yellow cells (A–F) of each investment that matured before the new current year.
2. **Select** the range from A7 down to the last row of column F that holds an investment.
3. **Sort** the selection, so that the empty rows go to the bottom:
   - Excel: Data › Sort, with **My data has headers** unticked. Sort by **Column B** (Due) or
     **Column C** (Purchased), smallest to largest, whichever order you prefer. Optionally, add
     a level: then by **Column A** (Name), A to Z.
   - LibreOffice: Data › Sort, with **Range contains column labels** unticked (Options tab).
     Sort Key 1: **Column B** or **Column C**, ascending; optionally Sort Key 2: **Column A**,
     ascending.

   Sort only columns A–F: the calculated columns from G on follow each row's inputs by
   themselves.
4. Check that every investment bought last year is in the Held block. Each should have been
   typed in when it was bought.
5. Update the "as at" date in the title (A1).
6. In the unlikely event that the sorted range held a formula, check that it still refers to
   the right cells, and correct it if not.

## 7. *Projected_Balances* tab

Type the new year's **opening balance** (P5) from the prior year's financial statements: cash,
less payables and accrued liabilities, plus investment principal and accrued interest. The
what-if block now starts in the new year.

## Finish

1. Check that every tab is protected again.
2. Compare last year's file with this one, for example:

   ```
   xlsx-diff-v1_0_0 Spatac-20261121.xlsx Spatac-20270120.xlsx -o rollover.md
   ```

   (Each tool's name carries its version: see [Installing the tools](../tools/install.md).)
   Read the report. Expect the base year, the pasted columns, the cleared inputs, the sorted
   investments and the recalculated totals. Nothing should have changed in a formula.
3. Run [`spatac-check`](../tools/check.md) on the new file: it should find no problems.
4. Extract the Investment Plan for approval: see
   [spatac-investment-plan](../tools/investment-plan.md).

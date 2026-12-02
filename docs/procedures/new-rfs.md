# A new Reserve Fund Study

A new RFS or RFS update arrives every three years. The vendor provides a spreadsheet without
formulas, as well as a report. The spreadsheet replaces the contents of the three RFS tabs.

Before the study is approved, the vendor sends drafts. Paste each draft into a new copy of the
workbook by the same steps, to analyse it as described in
[Analysing the Reserve Fund Study](../purposes/analyse-rfs.md); the approved study is pasted
the same way once more.

## 1. Check the layout

The workbook reads the vendor's figures from fixed places, through defined names:

| Tab | Expected layout |
|---|---|
| *RFS_info* | Item number in A, GL account in B, description in C, cost in H; one row per item. |
| *RFS_fvalues* | Years in row 9 from column C; yearly totals in row 10; items from row 15, with the item number in A and the description in B. |
| *RFS_cashflow* | Years in column A from row 15; costs in B, interest in C, contributions in D, balance in G. Parameters: units C6, minimum balance C10, opening balance C11, present contribution C12, interest G7:G8, inflation K7:K8, contribution increases K9:K12. |

If the vendor's spreadsheet is laid out differently, adjust the names under the **Formulas ›
Name Manager** (Excel) or **Sheet › Named Ranges and Expressions › Manage** (LibreOffice)
before pasting. The [reference](../reference/names.md) lists every `RFS_` name.

## 2. Paste

1. Save the workbook under a new date.
2. Unprotect the three RFS tabs (they are protected without a password, like the others).
3. On each RFS tab, select the vendor's area and delete its contents:
   - *RFS_info*: A:H;
   - *RFS_fvalues*: A:BA;
   - *RFS_cashflow*: A:K.

   Leave the helper columns to the right (*RFS_info* J:K, *RFS_fvalues* BC) alone.
4. For each of the vendor's tabs, copy the range containing the data and paste it at A1 of the
   corresponding Spatac workbook tab as **values only** (Excel: Paste Special › Values;
   LibreOffice: Paste Special › Values Only). Pasting values keeps the tab's formats: the
   descriptions wrap and the rows fit them by themselves. Protect the three tabs again.
5. **Empty the Adjustments tab.** The adjustments changed the old study; the new one starts
   clean. Clear the yellow cells (columns A–E) of all four blocks; they are inputs, so the tab
   can stay protected. Leave the green columns F–H: their formulas stay. The block titles follow
   the new study year by themselves.

## 3. Reconcile the item list

The new study should keep the current item numbers and GL accounts, but a few may change. Two
check columns show where:

- **Expenditures tab column I** flags rows without S whose item and GL account are no longer
  in *RFS_info* ("Not in RFS"), or whose item and description are not in *RFS_fvalues* ("No RFS
  amounts"), and rows with S that the study now covers ("In RFS: clear S"). See
  [The RFS check column](../purposes/analyse-rfs.md#the-rfs-check-column).
- **RFS_info tab column K** flags RFS items with no row on *Expenditures*.

For each flag, update the *Expenditures* tab as follows:

- **An item was renumbered or redescribed:** update the item number, description or GL account
  on *Expenditures* to match the study.
- **An item is new:** add a row for it; see
  [Adding a row](../purposes/track-projects.md#adding-a-row-to-expenditures).
- **An item was dropped:** if Spatac still expects to spend on it, mark the row **S** in column
  F. Otherwise clear its inputs, or delete the row.
- **A Spatac row is now in the study** ("In RFS: clear S"): the study now has amounts for the
  row's item number and description. Clear the **S** in column F. If *Expenditures* also has
  another row for the same item number and description, the item now has two rows and its RFS
  amounts would count twice: keep one row, copy anything worth keeping from the other (its
  estimates, working notes), and delete the other.

Column F is protected: unprotect *Expenditures* to change it, and protect it again afterwards.

When both columns are clear, every RFS item has its row and every row finds its amounts. Then
check, on *Expenditures*, that **No. of RFS years where totals don't add-up correctly** (T1)
shows 0 (the vendor's annual totals add up), and that row 5 (the RFS totals minus the items
added up) is 0 in every year of the adjusted block. With the *Adjustments* tab emptied in
section 2, a non-zero year means some RFS spending still reaches no row in the *Expenditures* tab.

## 4. Update *Settings*

Review every input on *Settings*:

| Cell | Setting | With a new RFS |
|---|---|---|
| B4 | Base year | No change: it moves only at the [January rollover](rollover.md). |
| B5 | Minimum target cash balance | Change it only if the Board revisits the target. |
| B6 | Year whose dollars the minimum target is stated in | Change it with B5. |
| B7 | Interest rate assumed for planned new investments | Review it against current rates; the study does not set it. |
| B8 | Years of short-term inflation | Must match the new study's: *RFS_fvalues* labels them, for example "Inflation 0-3" for 3. |
| B9 | Years of short-term interest | Must match the new study's: *RFS_cashflow* F7, for example "Short Term (3 yr.) Interest" for 3. |
| B10 | Years between RFS updates | Change it if the Board sets a different interval. |

## 5. Review what follows from the study

- **Projected_Balances P6:** the last year whose contribution increase follows the new
  study's funding plan. After that year the what-if uses the increases in P7:P10, which stand
  for the next study's plan. Set it to the year the next study is due: normally the new study
  year plus **Years between RFS updates** (*Settings* B10), for example 2027 for the 2024 study
  with 3 years between updates. Then review the catch-up
  increases in *Projected_Balances* P7:P9 (see [Projecting future funding](../purposes/future-funding.md)).
- **Projected_Balances, validation:** **Cost years that differ** and **Balance years that
  differ** both show 0: the recomputed RFS's costs and balances match *RFS_cashflow* in every
  year (see
  [Checking the vendor's arithmetic](../purposes/validate-funding.md#checking-the-vendors-arithmetic)).
- **Expenditures:** review the current year's estimates against the new study.

Compare the files before and after with `xlsx-diff` and read the report.

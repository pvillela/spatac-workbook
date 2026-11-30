# Excel checklist

The workbook is built and checked in LibreOffice. [`spatac-check`](../tools/check.md) reads the
saved file, but it never runs Excel, and Excel can read the same formulas differently. These
checks confirm that Excel sees what LibreOffice sees. Run them:

- after each new build of the workbook;
- after any change to how a tab is built;
- whenever the workbook has only been saved from LibreOffice for a while.

Work on a copy, and discard it at the end unless the last section says otherwise.

## Opening

- [ ] The file opens without a repair prompt.
- [ ] All ten tabs are present, starting with *README*, *Expenditures* and *Adjustments* and
      ending with *Settings*.
- [ ] Formulas › Name Manager lists the defined names, none showing `#REF!`.

## Values: Excel against LibreOffice

Excel recalculates every formula when it saves. Comparing its saved copy with LibreOffice's
shows, in one report, every cell Excel calculates differently.

1. In Excel, press Ctrl+Alt+F9 (recalculate everything), then save the copy as `.xlsx` under a
   new name.
2. Compare the LibreOffice-saved file with the Excel-saved one, for example:

   ```
   xlsx-diff-v1_0_0 Spatac-20261130.xlsx Spatac-20261130-excel.xlsx --values --no-formats
   ```

- [ ] The report lists no cell changes and no changed values. A changed value is a formula Excel
      evaluates differently: look for an `@` in that cell's formula in Excel's formula bar.

## Display

Things the saved file cannot show, only Excel's screen:

- [ ] **Alarms:** a failed check shows white bold text on red. Try it: type 1000 more into an
      amount on *RFS_cashflow* column B (unprotect it first): *Projected_Balances* **Cost
      years that differ** turns red, with white text. Undo.
- [ ] **Adjustments A2** shows **Checks: OK** in green.
- [ ] **README:** the documentation address (A4) is a link that opens the guide; each line's
      topic is bold; no line is cut off at 100%, 110% or 120% zoom.
- [ ] **Expenditures row 7:** each current-year heading shows the year on its own line, and no
      word is split. The filter buttons do not cover the headings.
- [ ] **Negative amounts** on *Projected_Balances* show in red with a minus sign.
- [ ] **Formulas with `LET`, `IFS` and `SWITCH`** show their line breaks in the formula bar when
      it is expanded, and none shows an `@` (for example, *Medium_Term_Cashflow* B11).

## Behaviour

- [ ] Typing in a yellow cell works while the tab is protected. Typing in any other cell is
      refused, the three RFS tabs included.
- [ ] Review › Unprotect Sheet works without a password.
- [ ] **Row heights:** on *Expenditures*, type a three-line note into an empty Working notes
      cell (column Q): the row grows to fit it while the tab is protected. Undo.
- [ ] **Filtering** works on the protected *Expenditures* tab: filter column D on one GL account,
      then clear the filter.
- [ ] **Sorting the Held block** works on the protected *Schedule_of_Investments* tab: select
      A7:F32 and sort by column B, then undo.
- [ ] **Adjustments dropdowns:** in an empty row of a block, A offers the item labels, B and C
      offer "none" and the RFS's years. D refuses 0 and text, and accepts `=1000*2`. Undo.
- [ ] After unprotecting *Expenditures*, the + and − buttons fold and unfold the column groups.
- [ ] **Settings › Base year:** type the next year. The year headings move on every tab,
      *Medium_Term_Cashflow* row 3 included. Undo.

## Saving from Excel

If the Excel-saved copy is to become the working file, run
[`spatac-check`](../tools/check.md) on it too, and keep the `xlsx-diff` report with it.

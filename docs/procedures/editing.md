# Editing in Excel or LibreOffice

The workbook is an `.xlsx` file and works in current Excel and in LibreOffice Calc 26.2. Either
can be used to edit it. A few rules keep it working in both.

## Rules for formulas

- **Enter formulas normally.** Do not use Ctrl+Shift+Enter.
- **No formulas that spill.** In Excel, a formula such as `=SEQUENCE(5)` or `=FILTER(...)`
  entered in one cell fills the cells below it. LibreOffice 26.2 cannot keep such a formula: it
  freezes it at its size when saved. Functions like `FILTER` are fine inside a formula that
  returns one value, such as `=SUM(FILTER(...))`.
- **No `LAMBDA`,** and no `#` references such as `A1#`. LibreOffice does not support them.
- **No `OFFSET` or `INDIRECT`.** They break when rows move, and the diff tool cannot follow them.
- **No Excel Tables** (Insert › Table). Use defined names instead.
- **Refer to other tabs through defined names** where one exists, so that the reference
  survives inserted rows.

## When two people edit

The workbook is not merged automatically. When someone edits a copy while you edit
the master:

1. Ensure you have the file they started from as well as their edited copy.
2. Compare the two, for example:

   ```
   xlsx-diff-v1_0_0 Spatac-20261121.xlsx Spatac-20261121-AP.xlsx -o diff-20261121-AP.md
   ```

   Each tool's name carries its version: type your copy's name (see
   [Installing the tools](../tools/install.md)).

   The output report lists every cell they changed, with the old and new formula or value, and every
   comment they added.
3. Make the same changes in your master, by hand.
4. Compare your master before and after, to check you got them all.

## After saving in a different application

Both Excel and LibreOffice Calc rewrite parts of the file they do not need to: styles, number
formats and column widths. Run [`xlsx-diff`](../tools/xlsx-diff.md), with or without
`--no-formats`, to compare the file before and after the save. Leaving out formats, the report
shows only changes in data and structure. If it lists formula or value changes nobody made,
investigate before carrying on.

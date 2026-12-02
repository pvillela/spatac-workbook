# Workbook migration

One-off tooling that restructured the Spatac workbook (design: `docs/archive/design-history.md`,
phases 3 and 4). Kept for reference and so the restructure can be re-run against a newer
source workbook.

Both scripts drive headless LibreOffice 26.2 and must be run with its bundled Python:

```
/opt/libreoffice26.2/program/python tools/migrate/migrate.py _nogit/Spatac-20261121.xlsx _nogit/Spatac-20261121-restructured.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify.py _nogit/Spatac-20261121.xlsx _nogit/Spatac-20261121-restructured.xlsx
```

- `migrate.py` builds the restructured workbook from the source, which it opens read-only. It
  prints what it changed in the data. It always applies the two phase 4 bug fixes; there is no
  way to build the old bugs back in:
  - investments paying interest at maturity compound over their own term, not always 5 years;
  - the Medium_Term_Cashflow closing balance counts the adjustment once; the carry-over row
    moves below it.
- `verify.py` recalculates both workbooks and compares every key result. It fails on any
  difference not listed, with its reason, in `EXPECTED`: one restructure change and the 13
  results the phase 4 fixes change, each listed by its cells. It also checks that every formula uses
  allowed functions only and that no formula on a Spatac tab evaluates to an error.

## The Adjustments restructure (design section 14)

`restructure.py` does not rebuild the workbook: it edits the current build in place, adding the
Adjustments tab and reshaping Expenditures, Medium_Term_Cashflow, Projected_Balances, Settings and
README. It reads the user's six adjustments from the mock-up.

```
/opt/libreoffice26.2/program/python tools/migrate/restructure.py _nogit/Spatac-20261123c.xlsx _nogit/Spatac-20261123c-restructured.xlsx OUT.xlsx --notes NOTES.txt
/opt/libreoffice26.2/program/python tools/migrate/verify_restructure.py _nogit/Spatac-20261123c.xlsx OUT.xlsx
```

- `restructure.py` writes OUT once and refuses an existing file. `--notes` lists, before and
  after, every working note whose column letters it replaced by the column's heading, for
  review.
- `verify_restructure.py` requires numeric parity with the source, after patching in the one
  deliberate fix (item 3.9's 2028 amount, design 14.4); exercises each Adjustments check and one
  valid move; and checks that the what-if still reproduces the RFS.

The scripts open a copy of each source, made in a throwaway folder, so LibreOffice never leaves a
lock file beside a source in `_nogit`.

Neither script writes to the source workbook. Each starts LibreOffice with a throwaway profile, so
it does not touch your own LibreOffice settings or a running instance.

## The 2026-11-26 update (design section 16)

`update_20261126.py` starts from the user's baseline, `_nogit/Spatac-20261125h-PV.xlsx`, not
from `restructure.py`'s output: the baseline carries hand edits to Medium_Term_Cashflow. It edits
a copy in place: the RFS totals are recomputed from the items and checked, the what-if no longer
reads the RFS block, formulas no longer hide errors, and README, Settings and the formats follow
the defects of that day.

```
/opt/libreoffice26.2/program/python tools/migrate/update_20261126.py _nogit/Spatac-20261125h-PV.xlsx OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify_20261126.py _nogit/Spatac-20261125h-PV.xlsx _nogit/Spatac-20261125h-PV-edits.xlsx OUT.xlsx
```

- `update_20261126.py` writes OUT once and refuses an existing file.
- `verify_20261126.py` requires every value to equal the baseline's, apart from the cells section
  16 changes; recomputes the what-if summary; makes each new check catch a changed RFS item,
  vendor total and RFS_cashflow cost; clears the RFS block to show the what-if does not read it;
  and checks the formats, headings, README text and protection. `EDITS` is the user's
  `Spatac-20261125h-PV-edits.xlsx`, for the headings and labels.

## The 2026-11-27 update (design section 17)

`update_20261127.py` starts from the user's edited copy of the previous build,
`_nogit/Spatac-20261126a-edits.xlsx`, which already carries their edits (a column inserted on
Expenditures, labels on README, Adjustments and Settings). It moves the RFS totals check's alarm
to its new cell, gives the Projected_Balances alarms a number format of their own, protects the
RFS tabs, and fixes the layout: every column and fixed row is sized by `layout_lint.py`'s own
measurements, and every input row gets an automatic height.

```
/opt/libreoffice26.2/program/python tools/migrate/update_20261127.py _nogit/Spatac-20261126a-edits.xlsx OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify_20261127.py _nogit/Spatac-20261126a.xlsx _nogit/Spatac-20261126a-edits.xlsx OUT.xlsx
```

- `update_20261127.py` writes OUT once and refuses an existing file.
- `verify_20261127.py` checks that the user's edits changed no value of the previous build, and
  that the update changed no value of the edits apart from the cells section 17 changes; runs
  the layout check; makes the moved check catch an item that no longer adds up; reads the
  Projected_Balances alarm formats from the saved file; and repeats one check for each defect
  of the earlier defect files that a build can bring back.

## The 2026-11-30 update (design section 18)

`update_20261130.py` starts from the user's edited copy of the previous build,
`_nogit/Spatac-20261127c-edits.xlsx`, which already carries their edits to Medium_Term_Cashflow
(rows 11 and 12, years from the base year) and Schedule_of_Investments (inputs A–F). It adds the
block totals on Schedule_of_Investments and row 11's alarm, uses the base year's name in the
user's formulas, removes Medium_Term_Cashflow A2, gives Adjustments A2 its "Checks: OK", makes
Projected_Balances P8:P9 follow P7 and the README address a link, and protects both tabs again,
Schedule_of_Investments with sorting allowed.

```
/opt/libreoffice26.2/program/python tools/migrate/update_20261130.py _nogit/Spatac-20261127c-edits.xlsx OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify_20261130.py _nogit/Spatac-20261127c.xlsx _nogit/Spatac-20261127c-edits.xlsx OUT.xlsx
```

- `update_20261130.py` writes OUT once and refuses an existing file.
- `verify_20261130.py` checks that the user's edits touched only their two tabs and that the
  update changed no value of the edits apart from its own cells; runs the layout check; checks
  the block totals against the old total and Medium_Term_Cashflow rows 10 and 11 against them;
  makes row 12 count a purchase in a row inserted above ▼ End; reads the README link and the
  sorting permission from the saved file; and repeats the earlier regression checks.

## The 2026-12-02 update (design section 19)

`update_20261202.py` starts from the previous build, `_nogit/Spatac-20261130.xlsx`. It inserts a
blank row on Schedule_of_Investments between the held total (48) and the Planned label, and
names the five alarm cells that had no name, for `spatac-check`.

```
/opt/libreoffice26.2/program/python tools/migrate/update_20261202.py _nogit/Spatac-20261130.xlsx OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify_20261202.py _nogit/Spatac-20261130.xlsx OUT.xlsx
```

- `update_20261202.py` writes OUT once and refuses an existing file.
- `verify_20261202.py` checks that no value changed but for the shift; that row 49 is empty,
  plain and locked; the names that moved and the new ones; Medium_Term_Cashflow rows 10 and 11
  against the block totals; the layout, protection and sorting permission; and repeats the
  earlier regression checks.

## The 2026-12-02b update (design section 20)

`update_20261202b.py` starts from the user's `_nogit/Spatac-20261202a.xlsx`. It anchors the
fourth Adjustments block's Amount rule on its own row and corrects README A27.

```
/opt/libreoffice26.2/program/python tools/migrate/update_20261202b.py _nogit/Spatac-20261202a.xlsx OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/verify_20261202b.py _nogit/Spatac-20261202a.xlsx OUT.xlsx
```

- `verify_20261202b.py` checks that no value changed but README A27; the four Amount rules, from
  the saved file; no planned investment under $1,000; the layout, protection and sorting; and
  repeats the earlier regression checks.

## Checking the layout of any build

Two tools check what a build looks like, not only what it computes (design 17.2). Run both on
every build, the Investment Plan included, before handing it over.

```
/opt/libreoffice26.2/program/python tools/migrate/layout_lint.py OUT.xlsx
/opt/libreoffice26.2/program/python tools/migrate/render.py OUT.xlsx OUT.pdf [--scale 100] [TAB[!RANGE] ...]
```

- `layout_lint.py` lists every problem and exits 1 if there is one: text that does not fit its
  cell with a 10% margin for Excel and other zooms (on a fixed-height row), a heading that breaks
  inside a word, a number that would show `###`, a conditional format whose font colour a
  number format's `[RED]` overrides, a conditional format on empty cells only, a discrepancy
  count without the Alarm format, a number shown as "-0", wrapped text in a hidden column, an
  input row with a fixed height, an unlocked cell that is not a yellow input, and an unprotected
  tab. The RFS tabs get the protection and format checks only: their layout is the vendor's.
- `render.py` prints the tabs, or ranges of them, to a PDF at a given zoom, with row and column
  headings, to look at before handing a build over.

## Checking the documentation against a build

```
/opt/libreoffice26.2/program/python tools/migrate/doc_refs.py OUT.xlsx [docs]
```

`doc_refs.py` lists every cell, row and column the guide refers to, with the tab it belongs to
and what the build shows there: the cell's text, the row's label or the column's heading. It
decides nothing; read the pages against it after every build (design 18.8).

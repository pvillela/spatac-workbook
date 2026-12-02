"""Checks update_20261202.py's output (design-history.md section 19).

Usage:

    /opt/libreoffice26.2/program/python tools/migrate/verify_20261202.py SOURCE.xlsx NEW.xlsx

SOURCE is the previous build (_nogit/Spatac-20261130.xlsx); NEW is the output. Both are opened
read-only. The checks:

- every value of NEW equals SOURCE's, allowing for the row inserted on Schedule_of_Investments;
- the new row 49 is empty, plain and locked, and carries no conditional format;
- the names of the two blocks and the totals moved with the rows; the new alarm names;
- Medium_Term_Cashflow rows 10 and 11 still equal the two block totals;
- no error values on any Spatac tab, and the layout check (layout_lint.py) finds nothing;
- the protection of every tab and sorting on Schedule_of_Investments (read from the saved file);
- the regressions of the earlier defect files.
"""

import re
import sys

import uno  # noqa: F401
from layout_lint import Lint
from uno_session import Session
from verify_20261126 import compare, no_errors
from verify_20261127 import SPATAC_TABS, VENDOR_TABS, get, regressions
from verify_20261130 import sheet_xml
from verify_restructure import Checks, block, col

HELD_TOTAL, BLANK, PLANNED_LABEL, PLANNED_TOTAL, TOTAL = 48, 49, 50, 81, 82  # in NEW


def run(c, source, new, new_path, lint_doc):
    for d in (source, new):
        d.calculateAll()

    for tab in SPATAC_TABS + VENDOR_TABS:
        if tab == "Schedule_of_Investments":
            compare(c, source, new, tab, row_map=lambda r: r + 1 if r > HELD_TOTAL else r)
        else:
            compare(c, source, new, tab)
    no_errors(c, new)

    problems = Lint(lint_doc).run()
    for p in problems:
        c.true("layout: " + p, False)
    c.true("layout check ran", True)

    soi = new.Sheets.getByName("Schedule_of_Investments")
    row = soi.getCellRangeByName("A%d:X%d" % (BLANK, BLANK))
    c.true("Schedule_of_Investments row %d is not empty" % BLANK,
           not any(v for r in row.getDataArray() for v in r))
    for k in range(1, 25):
        a = "%s%d" % (col(k), BLANK)
        cell = soi.getCellRangeByName(a)
        c.true("Schedule_of_Investments %s is not plain" % a,
               cell.CellStyle == "Default" and cell.CellBackColor in (-1, 0xFFFFFF)
               and cell.CharWeight == 100 and cell.TopBorder.OuterLineWidth == 0
               and cell.BottomBorder.OuterLineWidth == 0)
        c.true("Schedule_of_Investments %s is unlocked" % a, cell.CellProtection.IsLocked)
        c.eq("Schedule_of_Investments %s conditional formats" % a, 0, cell.ConditionalFormat.Count)
    c.eq("Schedule_of_Investments A%d" % HELD_TOTAL, "Total of held investments",
         get(new, "Schedule_of_Investments", "A%d" % HELD_TOTAL))
    c.true("Schedule_of_Investments A%d is not the Planned label" % PLANNED_LABEL,
           get(new, "Schedule_of_Investments", "A%d" % PLANNED_LABEL).startswith("Planned"))
    c.eq("Schedule_of_Investments A%d" % PLANNED_TOTAL, "Total of planned investments",
         get(new, "Schedule_of_Investments", "A%d" % PLANNED_TOTAL))
    c.eq("Schedule_of_Investments A%d" % TOTAL, "Total cash flows",
         get(new, "Schedule_of_Investments", "A%d" % TOTAL))
    for k in range(14, 25):
        x = col(k)
        c.eq("Schedule_of_Investments %s%d" % (x, PLANNED_TOTAL), "=SUM(%s51:%s80)" % (x, x),
             soi.getCellRangeByName("%s%d" % (x, PLANNED_TOTAL)).getFormula())
        c.eq("Schedule_of_Investments %s%d" % (x, TOTAL), "=%s48+%s81" % (x, x),
             soi.getCellRangeByName("%s%d" % (x, TOTAL)).getFormula())

    names = new.NamedRanges
    for name, want in (("Inv_Held", "$Schedule_of_Investments.$A$6:$X$47"),
                       ("Inv_HeldTotals", "$Schedule_of_Investments.$N$48:$X$48"),
                       ("Inv_Planned", "$Schedule_of_Investments.$A$51:$X$80"),
                       ("Inv_PlannedFlows", "$Schedule_of_Investments.$N$51:$X$80"),
                       ("Inv_PlannedTotals", "$Schedule_of_Investments.$N$81:$X$81"),
                       ("Inv_Totals", "$Schedule_of_Investments.$N$82:$X$82"),
                       ("Inv_YearFlows", "$Schedule_of_Investments.$N$6:$X$80"),
                       ("Inv_Name", "$Schedule_of_Investments.$A$6:$A$80"),
                       ("Exp_RFSTotalsCheck", "$Expenditures.$T$1"),
                       ("Exp_RFSTotals", "$Expenditures.$V$3:$AY$3"),
                       ("Adj_Status", "$Adjustments.$A$2"),
                       ("PB_RFSCostCheck", "$Projected_Balances.$F$12"),
                       ("PB_RFSBalanceCheck", "$Projected_Balances.$I$12")):
        c.eq("name %s" % name, want, names.getByName(name).Content if names.hasByName(name) else None)

    held = block(new, "Schedule_of_Investments", "N%d:X%d" % (HELD_TOTAL, HELD_TOTAL))[0]
    planned = block(new, "Schedule_of_Investments", "N%d:X%d" % (PLANNED_TOTAL, PLANNED_TOTAL))[0]
    years = [int(v) for v in block(new, "Medium_Term_Cashflow", "B3:G3")[0]]
    first = int(block(new, "Schedule_of_Investments", "N5:N5")[0][0])
    row10 = block(new, "Medium_Term_Cashflow", "B10:G10")[0]
    row11 = block(new, "Medium_Term_Cashflow", "B11:G11")[0]
    for k, y in enumerate(years):
        c.eq("Medium_Term_Cashflow %s10 = held total %d" % (col(2 + k), y), round(held[y - first], 4), round(row10[k], 4))
        c.eq("Medium_Term_Cashflow %s11 = planned total %d" % (col(2 + k), y), round(planned[y - first], 4), round(row11[k], 4))

    soi_xml = sheet_xml(new_path, new, "Schedule_of_Investments")
    c.true("Schedule_of_Investments: sorting not allowed",
           re.search(r'<sheetProtection [^>]*sort="false"', soi_xml) is not None)
    for tab in SPATAC_TABS + VENDOR_TABS:
        c.true("%s is not protected" % tab, new.Sheets.getByName(tab).isProtected())

    regressions(c, new)


def main():
    source_path, new_path = sys.argv[1:3]
    c = Checks()
    with Session() as s:
        source, new = s.open_copy(source_path), s.open_copy(new_path)
        lint_doc = s.open_copy(new_path)
        lint_doc.calculateAll()
        run(c, source, new, new_path, lint_doc)
        for d in (source, new, lint_doc):
            d.close(True)
    print("%d checks" % c.count)
    if c.failures:
        for f in c.failures[:60]:
            print("FAIL " + f)
        print("%d failures" % len(c.failures))
        return 1
    print("all passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())

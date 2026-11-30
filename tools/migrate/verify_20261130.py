"""Checks update_20261130.py's output (design-history.md section 18).

Usage:

    /opt/libreoffice26.2/program/python tools/migrate/verify_20261130.py \
        BUILD.xlsx EDITS.xlsx NEW.xlsx

BUILD is the previous build (_nogit/Spatac-20261127c.xlsx); EDITS is the user's edited copy of
it and the baseline (_nogit/Spatac-20261127c-edits.xlsx); NEW is the output. All are opened
read-only. The checks:

- the user's edits changed no value of BUILD outside Medium_Term_Cashflow and
  Schedule_of_Investments (those two are reviewed with xlsx-diff);
- every value of NEW equals EDITS's, allowing for the row inserted on Schedule_of_Investments,
  apart from the cells section 18 changes on purpose;
- no error values on any Spatac tab, and the layout check (layout_lint.py) finds nothing;
- the block totals on Schedule_of_Investments, and Medium_Term_Cashflow row 11 equal to the
  planned total, with the Alarm format;
- Medium_Term_Cashflow row 12 counts a purchase typed into a row inserted above ▼ End;
- Adjustments A2, Projected_Balances P8:P9, the README link, the protection of every tab and
  sorting on Schedule_of_Investments (read from the saved file);
- the regressions of the earlier defect files.
"""

import re
import sys
import zipfile

import uno  # noqa: F401
from layout_lint import Lint
from uno_session import Session
from verify_20261126 import alarm_at, compare, no_errors
from verify_20261127 import SPATAC_TABS, VENDOR_TABS, get, regressions
from verify_restructure import Checks, block, col

HELD_END = 47  # Schedule_of_Investments' ▼ End row
HELD_TOTAL, PLANNED_TOTAL, TOTAL = 48, 80, 81  # in NEW
DOCS_URL = "https://pvillela.github.io/spatac-workbook/"


def sheet_xml(path, doc, tab):
    names = [s.Name for s in doc.Sheets]
    with zipfile.ZipFile(path) as z:
        return z.read("xl/worksheets/sheet%d.xml" % (names.index(tab) + 1)).decode()


def run(c, build, edits, new, new_path, lint_doc):
    for d in (build, edits, new):
        d.calculateAll()

    # The user's edits touched only their two tabs.
    for tab in SPATAC_TABS + VENDOR_TABS:
        if tab not in ("Medium_Term_Cashflow", "Schedule_of_Investments"):
            compare(c, build, edits, tab)

    # NEW against EDITS.
    changed = {"Adjustments": {"A2"}}
    for tab in SPATAC_TABS + VENDOR_TABS:
        if tab == "Schedule_of_Investments":
            compare(c, edits, new, tab, row_map=lambda r: r + 1 if r > HELD_END else r,
                    skip={"%s%d" % (col(k), PLANNED_TOTAL) for k in range(1, 25)})  # was empty
        else:
            compare(c, edits, new, tab, skip=changed.get(tab, ()))
    no_errors(c, new)

    problems = Lint(lint_doc).run()
    for p in problems:
        c.true("layout: " + p, False)
    c.true("layout check ran", True)

    soi = new.Sheets.getByName("Schedule_of_Investments")
    mtc = new.Sheets.getByName("Medium_Term_Cashflow")

    # Schedule_of_Investments: the two block totals add up to the old total.
    old_total = block(edits, "Schedule_of_Investments", "N80:X80")[0]
    held = block(new, "Schedule_of_Investments", "N%d:X%d" % (HELD_TOTAL, HELD_TOTAL))[0]
    planned = block(new, "Schedule_of_Investments", "N%d:X%d" % (PLANNED_TOTAL, PLANNED_TOTAL))[0]
    total = block(new, "Schedule_of_Investments", "N%d:X%d" % (TOTAL, TOTAL))[0]
    for k in range(len(old_total)):
        c.eq("Schedule_of_Investments %s%d (total)" % (col(14 + k), TOTAL), round(old_total[k], 6), round(total[k], 6))
        c.eq("Schedule_of_Investments %s: held + planned" % col(14 + k), round(total[k], 6), round(held[k] + planned[k], 6))
    c.eq("Schedule_of_Investments A%d" % HELD_TOTAL, "Total of held investments", get(new, "Schedule_of_Investments", "A%d" % HELD_TOTAL))
    c.eq("Schedule_of_Investments A%d" % PLANNED_TOTAL, "Total of planned investments", get(new, "Schedule_of_Investments", "A%d" % PLANNED_TOTAL))
    names = new.NamedRanges
    for name, want in (("Inv_HeldTotals", "$Schedule_of_Investments.$N$48:$X$48"),
                       ("Inv_PlannedTotals", "$Schedule_of_Investments.$N$80:$X$80"),
                       ("Inv_Totals", "$Schedule_of_Investments.$N$81:$X$81"),
                       ("Inv_HeldFlows", "$Schedule_of_Investments.$N$6:$X$47"),
                       ("Inv_PlannedFlows", "$Schedule_of_Investments.$N$50:$X$79"),
                       ("MTC_HeldBoughtThisYear", "$Medium_Term_Cashflow.$B$12:$H$12")):
        c.eq("name %s" % name, want, names.getByName(name).Content if names.hasByName(name) else None)

    # Medium_Term_Cashflow rows 10 and 11 against the two totals.
    years = [int(v) for v in block(new, "Medium_Term_Cashflow", "B3:G3")[0]]
    c.eq("Medium_Term_Cashflow B3:G3", list(range(2026, 2032)), years)
    first = int(block(new, "Schedule_of_Investments", "N5:N5")[0][0])
    row10 = block(new, "Medium_Term_Cashflow", "B10:G10")[0]
    row11 = block(new, "Medium_Term_Cashflow", "B11:G11")[0]
    for k, y in enumerate(years):
        c.eq("Medium_Term_Cashflow %s10 = held total %d" % (col(2 + k), y), round(held[y - first], 4), round(row10[k], 4))
        c.eq("Medium_Term_Cashflow %s11 = planned total %d" % (col(2 + k), y), round(planned[y - first], 4), round(row11[k], 4))
    c.true("Medium_Term_Cashflow B11 has no Alarm format", alarm_at(new, mtc, "B11"))
    c.true("Medium_Term_Cashflow G11 has no Alarm format", alarm_at(new, mtc, "G11"))
    f = mtc.getCellRangeByName("D11").ConditionalFormat
    c.true("Medium_Term_Cashflow D11's alarm does not read the planned total",
           f.Count == 1 and "Inv_PlannedTotals" in f.getByIndex(0).Formula1)
    c.eq("Medium_Term_Cashflow A2", "", mtc.getCellRangeByName("A2").getFormula())
    for k in "BCDEFG":
        c.true("Medium_Term_Cashflow %s3 does not use Cfg_BaseYear" % k,
               mtc.getCellRangeByName("%s3" % k).getFormula().startswith("=Cfg_BaseYear + (COLUMN("))

    # Row 12 counts a purchase in a row inserted above ▼ End.
    c.eq("Medium_Term_Cashflow B12 today", -66000.0, get(new, "Medium_Term_Cashflow", "B12"))
    soi.unprotect("")
    soi.Rows.insertByIndex(HELD_END - 1, 1)
    soi.getCellRangeByName("C%d" % HELD_END).setFormula("=DATE(2026;5;1)")
    soi.getCellRangeByName("D%d" % HELD_END).setValue(1000)
    new.calculateAll()
    c.eq("after a purchase above ▼ End: Medium_Term_Cashflow B12", -67000.0, get(new, "Medium_Term_Cashflow", "B12"))
    soi.Rows.removeByIndex(HELD_END - 1, 1)
    soi.protect("")
    new.calculateAll()
    c.eq("Medium_Term_Cashflow B12 after removing the row", -66000.0, get(new, "Medium_Term_Cashflow", "B12"))

    # Adjustments A2.
    adj = new.Sheets.getByName("Adjustments")
    c.eq("Adjustments A2", "Checks: OK", get(new, "Adjustments", "A2"))
    cf = adj.getCellRangeByName("A2").ConditionalFormat
    styles = new.StyleFamilies.getByName("CellStyles")
    c.true("Adjustments A2: no red condition for a problem",
           cf.Count == 1 and styles.getByName(cf.getByIndex(0).StyleName).CharColor == 0xC00000)
    c.eq("Adjustments A2 colour", 0x006100, adj.getCellRangeByName("A2").CharColor)

    # Projected_Balances P8:P9.
    pb = new.Sheets.getByName("Projected_Balances")
    for a in ("P8", "P9"):
        c.eq("Projected_Balances %s" % a, "=P7", pb.getCellRangeByName(a).getFormula())
        c.true("Projected_Balances %s is locked" % a, not pb.getCellRangeByName(a).CellProtection.IsLocked)

    # The saved file: README's link, sorting allowed, protection.
    readme = sheet_xml(new_path, new, "README")
    c.true("README A4 is not a link", re.search(r'<hyperlink ref="A4" [^>]*display="%s"' % re.escape(DOCS_URL), readme) is not None)
    soi_xml = sheet_xml(new_path, new, "Schedule_of_Investments")
    c.true("Schedule_of_Investments: sorting not allowed", re.search(r'<sheetProtection [^>]*sort="false"', soi_xml) is not None)
    for tab in SPATAC_TABS + VENDOR_TABS:
        c.true("%s is not protected" % tab, new.Sheets.getByName(tab).isProtected())
    for a in ("A7", "F7", "A46", "F46"):
        c.true("Schedule_of_Investments %s is locked" % a, not soi.getCellRangeByName(a).CellProtection.IsLocked)

    regressions(c, new)


def main():
    build_path, edits_path, new_path = sys.argv[1:4]
    c = Checks()
    with Session() as s:
        build, edits, new = s.open_copy(build_path), s.open_copy(edits_path), s.open_copy(new_path)
        lint_doc = s.open_copy(new_path)
        lint_doc.calculateAll()
        run(c, build, edits, new, new_path, lint_doc)
        for d in (build, edits, new, lint_doc):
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

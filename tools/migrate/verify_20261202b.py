"""Checks update_20261202b.py's output (design-history.md section 20).

Usage:

    /opt/libreoffice26.2/program/python tools/migrate/verify_20261202b.py SOURCE.xlsx NEW.xlsx

SOURCE is the user's _nogit/Spatac-20261202a.xlsx; NEW is the output. Both are opened read-only.
The checks:

- every value of NEW equals SOURCE's, but README A27;
- README A27 names item and description, not element;
- each Adjustments block's Amount rule reads its own first row (read from the saved file);
- no planned investment under $1,000 (Medium_Term_Cashflow's grid);
- no error values on any Spatac tab, and the layout check (layout_lint.py) finds nothing;
- the protection of every tab and sorting on Schedule_of_Investments (read from the saved file);
- the regressions of the earlier defect files.
"""

import html
import re
import sys

import uno  # noqa: F401
from layout_lint import Lint
from uno_session import Session
from verify_20261126 import compare, no_errors
from verify_20261127 import SPATAC_TABS, VENDOR_TABS, get, regressions
from verify_20261130 import sheet_xml
from verify_restructure import Checks, block

BLOCKS = [(7, 16), (23, 32), (39, 48), (55, 64)]  # Adjustments' Amount rows


def run(c, source, new, new_path, lint_doc):
    for d in (source, new):
        d.calculateAll()

    for tab in SPATAC_TABS + VENDOR_TABS:
        compare(c, source, new, tab, skip={"A27"} if tab == "README" else ())
    no_errors(c, new)

    problems = Lint(lint_doc).run()
    for p in problems:
        c.true("layout: " + p, False)
    c.true("layout check ran", True)

    a27 = get(new, "README", "A27")
    c.true("README A27 still says element", "element" not in a27)
    c.eq("README A27: item and description", 2, a27.count("item and description"))

    adj = sheet_xml(new_path, new, "Adjustments")
    rules = {m.group(1): html.unescape(m.group(2)) for m in re.finditer(
        r'<dataValidation [^>]*sqref="(D\d+:D\d+)"[^>]*>\s*<formula1>(.*?)</formula1>', adj, re.S)}
    for first, last in BLOCKS:
        c.eq("Adjustments D%d:D%d rule" % (first, last), "AND(ISNUMBER(D%d),D%d>0)" % (first, first),
             rules.get("D%d:D%d" % (first, last)))

    grid = block(new, "Medium_Term_Cashflow", "B15:G19")
    small = [v for row in grid for v in row if isinstance(v, float) and 1 <= round(v) < 1000]
    c.true("Medium_Term_Cashflow: planned investments under $1,000: %s" % small, not small)

    soi = sheet_xml(new_path, new, "Schedule_of_Investments")
    c.true("Schedule_of_Investments: sorting not allowed",
           re.search(r'<sheetProtection [^>]*sort="false"', soi) is not None)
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

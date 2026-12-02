"""Applies the 2026-12-02 defects (docs/archive/design-history.md section 19).

Usage (LibreOffice's bundled Python carries the `uno` module):

    /opt/libreoffice26.2/program/python tools/migrate/update_20261202.py \
        SOURCE.xlsx OUTPUT.xlsx

SOURCE is the previous build, _nogit/Spatac-20261130.xlsx. It is opened read-only. OUTPUT must
not exist yet: the script never overwrites a file.

- Schedule_of_Investments: a blank row between the held investments' total (row 48) and the
  Planned label, which moves to row 50 (design 19.1).
- Names for the alarm cells that had none, so that spatac-check finds them (design 19.3).
"""

import argparse
import os
import shutil
import sys
import tempfile
import zipfile

import uno  # noqa: F401  (registers the com.sun.star import hook)

from layout_lint import Lint
from restructure import keep_autofilter
from update_20261127 import Update
from update_20261130 import allow_sort, name_cell
from uno_session import Session

HELD_TOTAL = 48  # Schedule_of_Investments' held total, in SOURCE and OUTPUT
BLANK = HELD_TOTAL + 1  # the new row
PLAIN_ROW = 2  # an empty row without formats, whose look the new row takes

# The alarm cells that had no name: (name, tab, range, what the cell must hold).
ALARM_NAMES = [
    ("Exp_RFSTotalsCheck", "Expenditures", "T1", "=SUMPRODUCT(--(ABS(V3:AY3+SUMIF("),
    ("Exp_RFSTotals", "Expenditures", "V3:AY3", "=SUM(INDEX(RFS_Fv_Items;0;MATCH("),
    ("Adj_Status", "Adjustments", "A2", "=LET("),
    ("PB_RFSCostCheck", "Projected_Balances", "F12", "=SUMPRODUCT(--(ABS(C14:C63-SUMIF("),
    ("PB_RFSBalanceCheck", "Projected_Balances", "I12", "=SUMPRODUCT(--(I14:I63<>0))"),
]


def sort_allowed(path, sheet_index):
    with zipfile.ZipFile(path) as z:
        text = z.read("xl/worksheets/sheet%d.xml" % (sheet_index + 1)).decode("utf-8")
    return 'sort="false"' in text


class Update1202(Update):
    def run(self):
        if os.path.exists(self.out_path):
            raise SystemExit("%s exists: the script never overwrites a file" % self.out_path)
        doc = self.s.open_copy(self.src_path, hidden=False)  # hidden documents lose frozen panes
        self.doc = doc
        doc.calculateAll()
        for sheet in doc.Sheets:
            if sheet.isProtected():
                sheet.unprotect("")
        self.lint = Lint(doc)
        self.lint.open_scratch()

        self.schedule()
        self.alarm_names()

        self.lint.close_scratch()
        self.protect()
        doc.calculateAll()
        index = [s.Name for s in doc.Sheets].index("Schedule_of_Investments")
        with tempfile.TemporaryDirectory(prefix="spatac-update-") as tmp:
            saved = os.path.join(tmp, "out.xlsx")
            filtered = os.path.join(tmp, "filtered.xlsx")
            self.s.save_xlsx(doc, saved)
            keep_autofilter(saved, filtered)
            if sort_allowed(filtered, index):
                shutil.copyfile(filtered, self.out_path)
            else:
                allow_sort(filtered, self.out_path, "Schedule_of_Investments")
        doc.close(True)
        return self.report

    def schedule(self):
        """A blank row between the held total and the Planned label (design 19.1)."""
        sheet = self.doc.Sheets.getByName("Schedule_of_Investments")
        cell = sheet.getCellRangeByName
        if cell("A%d" % HELD_TOTAL).getString() != "Total of held investments":
            raise RuntimeError("Schedule_of_Investments row %d is not the held total" % HELD_TOTAL)
        if not cell("A%d" % BLANK).getString().startswith("Planned"):
            raise RuntimeError("Schedule_of_Investments row %d is not the Planned label" % BLANK)
        plain = cell("A%d:X%d" % (PLAIN_ROW, PLAIN_ROW))
        if any(c for row in plain.getDataArray() for c in row):
            raise RuntimeError("Schedule_of_Investments row %d is not empty" % PLAIN_ROW)
        height = sheet.Rows.getByIndex(BLANK - 1).Height
        sheet.Rows.insertByIndex(BLANK - 1, 1)
        sheet.copyRange(cell("A%d" % BLANK).CellAddress, plain.RangeAddress)
        sheet.Rows.getByIndex(BLANK - 1).Height = height
        self.report.append("Schedule_of_Investments: blank row %d inserted" % BLANK)

    def alarm_names(self):
        """Every alarm cell has a name, for spatac-check (design 19.3)."""
        tabs = [s.Name for s in self.doc.Sheets]
        for name, tab, address, starts in ALARM_NAMES:
            sheet = self.doc.Sheets.getByName(tab)
            first = address.split(":")[0]
            f = sheet.getCellRangeByName(first).getFormula()
            if not f.startswith(starts):
                raise RuntimeError("%s %s: unexpected formula %r" % (tab, first, f))
            ref = "$%s.%s" % (tab, ":".join("$%s$%s" % split(a) for a in address.split(":")))
            name_cell(self.doc, name, ref, tabs.index(tab))
        self.report.append("%d alarm names added" % len(ALARM_NAMES))


def split(address):
    k = next(i for i, ch in enumerate(address) if ch.isdigit())
    return address[:k], address[k:]


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("source")
    ap.add_argument("output")
    args = ap.parse_args()
    with Session() as s:
        report = Update1202(s, args.source, args.output).run()
    print("Wrote %s" % args.output)
    for line in report:
        print("- " + line)


if __name__ == "__main__":
    sys.exit(main())

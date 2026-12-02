"""Applies the workbook findings of the DS review of 2026-12-02 (design-history.md section 20).

Usage (LibreOffice's bundled Python carries the `uno` module):

    /opt/libreoffice26.2/program/python tools/migrate/update_20261202b.py \
        SOURCE.xlsx OUTPUT.xlsx

SOURCE is the user's _nogit/Spatac-20261202a.xlsx. It is opened read-only. OUTPUT must not exist
yet: the script never overwrites a file.

- Adjustments: the Amount validation of the fourth block (D55:D64) reads its own row, as the
  other three blocks' do (review Q1).
- README A27: the RFS check matches item and description, not item and element (review Q12).
"""

import argparse
import os
import shutil
import sys
import tempfile

import uno  # noqa: F401  (registers the com.sun.star import hook)

from layout_lint import Lint
from restructure import keep_autofilter
from update_20261127 import Update
from update_20261130 import allow_sort
from update_20261202 import sort_allowed
from uno_session import Session

BLOCKS = [(7, 16), (23, 32), (39, 48), (55, 64)]  # Adjustments' Amount rows, block by block


class Update1202b(Update):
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

        self.adjustments()
        self.readme()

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

    def adjustments(self):
        """Each block's Amount rule reads its own row (review Q1)."""
        sheet = self.doc.Sheets.getByName("Adjustments")
        first, last = BLOCKS[3]
        rng = sheet.getCellRangeByName("D%d:D%d" % (first, last))
        v = rng.Validation
        want = "AND(ISNUMBER(D%d);D%d>0)" % (first, first)
        if v.getFormula1().replace(" ", "") == want:
            raise RuntimeError("Adjustments D%d: the validation is right already" % first)
        if v.getFormula1().replace(" ", "") != "AND(ISNUMBER(D%d);D%d>0)" % (first + 1, first + 1):
            raise RuntimeError("Adjustments D%d: unexpected validation %r" % (first, v.getFormula1()))
        v.setSourcePosition(sheet.getCellRangeByName("D%d" % first).CellAddress)
        v.setFormula1(want)
        rng.Validation = v
        self.report.append("Adjustments D%d:D%d: the Amount rule reads its own row" % (first, last))

    def readme(self):
        """A27 names the keys the RFS check really uses (review Q12)."""
        sheet = self.doc.Sheets.getByName("README")
        cell = sheet.getCellRangeByName("A27")
        text = cell.getString()
        if text.count("item and element") != 2:
            raise RuntimeError("README A27 is not the RFS check's text")
        cell.setString(text.replace("item and element", "item and description"))
        sheet.Rows.getByIndex(26).OptimalHeight = True  # the text is longer
        self.report.append("README A27: item and description")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("source")
    ap.add_argument("output")
    args = ap.parse_args()
    with Session() as s:
        report = Update1202b(s, args.source, args.output).run()
    print("Wrote %s" % args.output)
    for line in report:
        print("- " + line)


if __name__ == "__main__":
    sys.exit(main())

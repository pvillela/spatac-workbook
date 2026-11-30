"""Applies the 2026-11-30 defects (docs/archive/design-history.md section 18).

Usage (LibreOffice's bundled Python carries the `uno` module):

    /opt/libreoffice26.2/program/python tools/migrate/update_20261130.py \
        SOURCE.xlsx OUTPUT.xlsx

SOURCE is the user's baseline, _nogit/Spatac-20261127c-edits.xlsx: Spatac-20261127c.xlsx with
the user's edits to Medium_Term_Cashflow and Schedule_of_Investments (design 18.1). It is opened
read-only. OUTPUT must not exist yet: the script never overwrites a file.

The script edits SOURCE in place: what section 18 does not change keeps its formats, comments,
groups and names.
"""

import argparse
import os
import re
import sys
import tempfile
import zipfile

import uno  # noqa: F401  (registers the com.sun.star import hook)

from layout_lint import Lint
from migrate import col
from restructure import keep_autofilter
from update_20261127 import ALARM_NUMBER, Update, add_condition, clear_conditions
from uno_session import Session

DOCS_URL = "https://pvillela.github.io/spatac-workbook/"
CHECK_OK = "Checks: OK"
CHECK_STYLE = "CheckProblem"  # dark red bold: the colour Adjustments A2 had for its message
CHECK_RED = 0xC00000
CHECK_GREEN = 0x006100
HELD_END = 47  # Schedule_of_Investments' ▼ End of held investments row, in SOURCE


def name_cell(doc, name, content, sheet_index):
    names = doc.NamedRanges
    if names.hasByName(name):
        raise RuntimeError("the name %s exists already" % name)
    pos = uno.createUnoStruct("com.sun.star.table.CellAddress")
    pos.Sheet = sheet_index
    names.addNewByName(name, content, pos, 0)


def allow_sort(src, dst, sheet_name):
    """Copies the .xlsx `src` to `dst`, letting Excel sort the unlocked cells of a protected tab
    (OOXML sheetProtection sort="false"). Calc sorts unlocked cells of a protected tab anyway."""
    with zipfile.ZipFile(src) as z:
        book = z.read("xl/workbook.xml").decode("utf-8")
        names = re.findall(r'<sheet name="([^"]+)"', book)
        part = "xl/worksheets/sheet%d.xml" % (names.index(sheet_name) + 1)
        with zipfile.ZipFile(dst, "x", zipfile.ZIP_DEFLATED) as out:
            for info in z.infolist():
                data = z.read(info.filename)
                if info.filename == part:
                    text = data.decode("utf-8")
                    tag = re.search(r"<sheetProtection [^>]*?/>", text)
                    if tag is None or "sort=" in tag.group(0):
                        raise RuntimeError("unexpected sheet protection in %s" % part)
                    text = text.replace(tag.group(0), tag.group(0)[:-2] + ' sort="false"/>')
                    data = text.encode("utf-8")
                out.writestr(info, data)


class Update1130(Update):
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
        self.find_styles()

        self.readme()
        self.adjustments()
        self.schedule()  # before the MTC: its alarm reads the planned totals
        self.mtc()
        self.projected()

        self.lint.close_scratch()
        self.input_rows()
        self.protect()
        doc.calculateAll()
        with tempfile.TemporaryDirectory(prefix="spatac-update-") as tmp:
            saved = os.path.join(tmp, "out.xlsx")
            filtered = os.path.join(tmp, "filtered.xlsx")
            self.s.save_xlsx(doc, saved)
            keep_autofilter(saved, filtered)
            allow_sort(filtered, self.out_path, "Schedule_of_Investments")
        doc.close(True)
        return self.report

    def find_styles(self):
        styles = self.doc.StyleFamilies.getByName("CellStyles")
        if not styles.hasByName(ALARM_NUMBER):
            raise RuntimeError("no %s style" % ALARM_NUMBER)
        if styles.hasByName(CHECK_STYLE):
            raise RuntimeError("the %s style exists already" % CHECK_STYLE)
        s = self.doc.createInstance("com.sun.star.style.CellStyle")
        styles.insertByName(CHECK_STYLE, s)
        s.ParentStyle = "Default"
        s.CharColor = CHECK_RED
        s.CharWeight = 150.0

    # -- README -------------------------------------------------------------------------------

    def readme(self):
        """The documentation's address is a live link (design 18.4)."""
        sheet = self.doc.Sheets.getByName("README")
        cell = sheet.getCellRangeByName("A4")
        if cell.getString() != DOCS_URL:
            raise RuntimeError("README A4 is not the documentation's address")
        cell.setString("")
        text = cell.getText()
        field = self.doc.createInstance("com.sun.star.text.TextField.URL")
        field.URL = DOCS_URL
        field.Representation = DOCS_URL
        text.insertTextContent(text.createTextCursor(), field, False)

    # -- Adjustments --------------------------------------------------------------------------

    def adjustments(self):
        """A2 says so when the checks pass, so that it is never an empty-looking cell
        (design 18.4)."""
        sheet = self.doc.Sheets.getByName("Adjustments")
        cell = sheet.getCellRangeByName("A2")
        f = cell.getFormula()
        old = 'IF(problems=0; "";'
        if f.count(old) != 1:
            raise RuntimeError("Adjustments A2: unexpected formula %r" % f)
        cell.setFormula(f.replace(old, 'IF(problems=0; "%s";' % CHECK_OK))
        cell.CharColor = CHECK_GREEN
        clear_conditions(cell)
        add_condition(cell, CHECK_STYLE, 'A2<>"%s"' % CHECK_OK, "FORMULA")

    # -- Schedule_of_Investments --------------------------------------------------------------

    def schedule(self):
        """A total of each block, to set beside Medium_Term_Cashflow rows 10 and 11
        (design 18.2). The grand total adds the two."""
        sheet = self.doc.Sheets.getByName("Schedule_of_Investments")
        cell = sheet.getCellRangeByName
        if not cell("A%d" % HELD_END).getString().startswith("▼ End of held investments"):
            raise RuntimeError("Schedule_of_Investments A%d is not the held block's end" % HELD_END)
        if cell("A80").getString() != "Total cash flows" or \
                cell("N80").getFormula() != "=SUM(N6:N78)":
            raise RuntimeError("Schedule_of_Investments row 80 is not the total")
        if cell("A79").getString() or cell("N79").getFormula():
            raise RuntimeError("Schedule_of_Investments row 79 is not empty")
        if cell("F3").getString() != "Compounding" or cell("G3").getString() != "Term":
            raise RuntimeError("Schedule_of_Investments F3:G3 are not Compounding, Term")
        last = sheet.getCellRangeByName("Inv_Years").RangeAddress.EndColumn + 1  # X
        if col(last) != "X":
            raise RuntimeError("Schedule_of_Investments: the years end in %s, not X" % col(last))

        held = HELD_END + 1  # the new row, below ▼ End
        sheet.Rows.insertByIndex(held - 1, 1)
        planned, total = 80, 81  # the empty row 79 and the total, one row down
        for row in (held, planned):
            sheet.copyRange(cell("A%d" % row).CellAddress, cell("A%d:X%d" % (total, total)).RangeAddress)
        cell("A%d" % held).setString("Total of held investments")
        cell("A%d" % planned).setString("Total of planned investments")
        for k in range(14, last + 1):  # N..X
            c = col(k)
            cell("%s%d" % (c, held)).setFormula("=SUM(%s6:%s%d)" % (c, c, HELD_END))
            cell("%s%d" % (c, planned)).setFormula("=SUM(%s%d:%s%d)" % (c, held + 2, c, planned - 1))
            cell("%s%d" % (c, total)).setFormula("=%s%d+%s%d" % (c, held, c, planned))
        index = [s.Name for s in self.doc.Sheets].index("Schedule_of_Investments")
        for name, row in (("Inv_HeldTotals", held), ("Inv_PlannedTotals", planned)):
            name_cell(self.doc, name, "$Schedule_of_Investments.$N$%d:$X$%d" % (row, row), index)
        self.fit_columns(sheet, ["A3:M4", "A7:M46"])

    # -- Medium_Term_Cashflow -----------------------------------------------------------------

    def mtc(self):
        sheet = self.doc.Sheets.getByName("Medium_Term_Cashflow")
        cell = sheet.getCellRangeByName
        if cell("A11").getString() != "Planned new investments maturing (from the grid below)" or \
                not cell("A12").getString().startswith("Held investments bought in current year"):
            raise RuntimeError("Medium_Term_Cashflow rows 11, 12 are not the user's")
        if not cell("A2").getFormula().startswith("=LET("):
            raise RuntimeError("Medium_Term_Cashflow A2 is not the year check")

        # Row 3 from the base year's name (design 18.3). The COLUMN form survives deleting a
        # column.
        for k in range(2, 8):  # B..G
            c = col(k)
            want = "=$Settings.$B$4 + (COLUMN(%s3) - COLUMN($A$3) - 1)" % c
            if cell("%s3" % c).getFormula() != want:
                raise RuntimeError("Medium_Term_Cashflow %s3: unexpected formula" % c)
            cell("%s3" % c).setFormula("=Cfg_BaseYear + (COLUMN(%s3) - COLUMN($A$3) - 1)" % c)

        # Row 12: purchases of the current year, through row 47 (▼ End) so that a row inserted
        # above the marker is counted (the user, 2026-11-30).
        want = ("=-SUMPRODUCT((YEAR($Schedule_of_Investments.$C$6:$C$46)=$Settings.$B$4)"
                "*$Schedule_of_Investments.$D$6:$D$46)")
        if cell("B12").getFormula() != want:
            raise RuntimeError("Medium_Term_Cashflow B12: unexpected formula %r" % cell("B12").getFormula())
        cell("B12").setFormula(
            "=-SUMPRODUCT((YEAR($Schedule_of_Investments.$C$6:$C$%d)=Cfg_BaseYear)"
            "*$Schedule_of_Investments.$D$6:$D$%d)" % (HELD_END, HELD_END))
        index = [s.Name for s in self.doc.Sheets].index("Medium_Term_Cashflow")
        name_cell(self.doc, "MTC_HeldBoughtThisYear", "$Medium_Term_Cashflow.$B$12:$H$12", index)

        # A2's check cannot fire now that row 3 follows the base year.
        cell("A2").setString("")
        clear_conditions(cell("A2"))

        # Row 11 against the planned investments' own total (design 18.2).
        rng = cell("B11:G11")
        clear_conditions(rng)
        add_condition(rng, ALARM_NUMBER,
                      "ABS(B11-INDEX(Inv_PlannedTotals;1;MATCH(B$3;Inv_Years;0)))>0.5", "FORMULA")
        self.fit_columns(sheet, ["A5:A26"])

    # -- Projected_Balances -------------------------------------------------------------------

    def projected(self):
        """The catch-up years follow the first unless typed over, so Goal Seek on P7 needs one
        run (design 18.5)."""
        sheet = self.doc.Sheets.getByName("Projected_Balances")
        cell = sheet.getCellRangeByName
        if not cell("O7").getString().startswith("Contribution increase, 1st year"):
            raise RuntimeError("Projected_Balances O7 is not the first catch-up year")
        p7 = cell("P7").getValue()
        for a in ("P8", "P9"):
            if cell(a).getFormula().startswith("=") or cell(a).getValue() != p7:
                raise RuntimeError("Projected_Balances %s is not P7's value" % a)
            cell(a).setFormula("=P7")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("source")
    ap.add_argument("output")
    args = ap.parse_args()
    with Session() as s:
        report = Update1130(s, args.source, args.output).run()
    print("Wrote %s" % args.output)
    for line in report:
        print("- " + line)


if __name__ == "__main__":
    sys.exit(main())

"""Lists every workbook reference in the documentation with what a build shows there.

Usage:

    /opt/libreoffice26.2/program/python tools/migrate/doc_refs.py WORKBOOK.xlsx [DOCS_DIR]

DOCS_DIR defaults to docs/; docs/archive is skipped. For each Markdown line that names a cell
("T1", "B3:G3", "P7–P9"), a row ("row 11", "rows 14–18") or a column ("column F", "columns O–Z"),
the report gives the tab it belongs to and what the workbook shows there: the cell's text, the
row's label (its first text in columns A–D) or the column's heading (its first text in rows 1–15).

The tab is the last one named before the reference in the same paragraph or table row; failing
that, the last one named in the section's heading; failing that, the last one named earlier on
the page, marked "(assumed)". The report is an aid to reading the pages against the workbook,
not a verdict: it does not decide whether a reference is right (design 18.6).
"""

import os
import re
import sys

import uno  # noqa: F401
from uno_session import Session

CELL = r"(?<![A-Za-z0-9_$.])([A-Z]{1,2})([1-9]\d{0,2})(?![A-Za-z0-9_(])"
RANGE_SEP = r"(?::|-|\s*(?:–|to)\s*)"  # "G20: I19" is two cells
SPAN = r"(?:\s*(?:–|-|to|and|:)\s*\**(\d+)\**)?"


def text(cell):
    s = cell.getString().replace("\n", " ").strip()
    if s:
        return s[:70]
    return "(blank, formula)" if cell.getFormula().startswith("=") else "(empty)"


class Book:
    def __init__(self, doc):
        self.doc = doc
        self.tabs = [s.Name for s in doc.Sheets]

    def sheet(self, tab):
        return self.doc.Sheets.getByName(tab)

    def cell(self, tab, a):
        return text(self.sheet(tab).getCellRangeByName(a))

    def row(self, tab, r):
        sheet = self.sheet(tab)
        for c in range(4):
            s = sheet.getCellByPosition(c, r - 1).getString().replace("\n", " ").strip()
            if s:
                return s[:70]
        return "(no label in A–D)"

    def column(self, tab, letters):
        sheet = self.sheet(tab)
        c = sheet.getCellRangeByName(letters + "1").CellAddress.Column
        for r in range(15):
            s = sheet.getCellByPosition(c, r).getString().replace("\n", " ").strip()
            if s and not re.fullmatch(r"[\d,.\-−%]+", s):
                return "%s (row %d)" % (s[:60], r + 1)
        return "(no heading in rows 1–15)"


def paragraphs(lines):
    """Yields (line number, paragraph text, heading) for each paragraph; a table row and a list
    item are paragraphs of their own."""
    heading, block, start = "", [], 0
    for n, line in enumerate(lines, 1):
        if line.startswith("#"):
            if block:
                yield start, " ".join(block), heading
                block = []
            heading = line
            yield n, line, heading
        elif line.strip().startswith("|") or not line.strip():
            if block:
                yield start, " ".join(block), heading
                block = []
            if line.strip():
                yield n, line, heading
        else:
            if block and re.match(r"\s*(?:[-*]|\d+\.)\s", line):
                yield start, " ".join(block), heading
                block = []
            if not block:
                start = n
            block.append(line.strip())
    if block:
        yield start, " ".join(block), heading


def scan(book, path):
    tab_re = re.compile(r"(?<![A-Za-z_])(%s)(?![A-Za-z_])" % "|".join(
        re.escape(t) for t in sorted(book.tabs, key=len, reverse=True)))
    cell_re = re.compile(CELL + r"(?:" + RANGE_SEP + r"\$?([A-Z]{1,2})([1-9]\d{0,2})(?![A-Za-z0-9_(]))?")
    row_re = re.compile(r"\brows?\s+\**(\d+)\**" + SPAN)
    col_re = re.compile(r"\bcolumns?\s+\**([A-Z]{1,2})\**(?:\s*(?:–|-|:|and|to)\s*\**([A-Z]{1,2})\**)?(?![a-z])")
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")
    out, page_tab, in_code = [], None, False
    for n, para, heading in paragraphs(lines):
        if para.startswith("```"):
            in_code = not in_code
        if in_code:
            continue
        body = re.sub(r"\]\([^)]*\)", "]", para)  # link targets are not references
        body = re.sub(r"`[^`]*`", lambda m: " " * len(m.group(0)), body)  # nor is code
        tabs = [(m.start(), m.group(1)) for m in tab_re.finditer(body)]
        head_tabs = tab_re.findall(heading)
        refs = []
        for m in cell_re.finditer(body):
            refs.append((m.start(), "cell", m.group(0)))
        for m in row_re.finditer(body):
            refs.append((m.start(), "row", m.group(0)))
        for m in col_re.finditer(body):
            refs.append((m.start(), "column", m.group(0)))
        for pos, kind, ref in sorted(refs):
            before = [t for p, t in tabs if p < pos]
            if before:
                tab, how = before[-1], ""
            elif head_tabs:
                tab, how = head_tabs[-1], ""
            elif page_tab:
                tab, how = page_tab, " (assumed)"
            else:
                out.append((n, ref, "?", "no tab named before it"))
                continue
            try:
                shown = show(book, tab, kind, ref)
            except Exception as e:  # an address the tab does not have
                shown = "cannot read: %s" % e
            out.append((n, ref, tab + how, shown))
        if tabs:
            page_tab = tabs[-1][1]
    return out


def show(book, tab, kind, ref):
    if kind == "cell":
        parts = re.findall(r"([A-Z]{1,2})([1-9]\d{0,2})", ref)
        first = book.cell(tab, "".join(parts[0]))
        if len(parts) == 1:
            return first
        return "%s … %s" % (first, book.cell(tab, "".join(parts[-1])))
    nums = re.findall(r"\d+", ref) if kind == "row" else re.findall(r"\b[A-Z]{1,2}\b", ref)
    get = book.row if kind == "row" else book.column
    shown = [get(tab, int(x) if kind == "row" else x) for x in nums]
    return " … ".join(shown)


def main():
    workbook = sys.argv[1]
    docs = sys.argv[2] if len(sys.argv) > 2 else "docs"
    pages = []
    for root, dirs, files in os.walk(docs):
        dirs[:] = sorted(d for d in dirs if d != "archive")
        pages += [os.path.join(root, f) for f in sorted(files) if f.endswith(".md")]
    with Session() as s:
        doc = s.open_copy(workbook)
        doc.calculateAll()
        book = Book(doc)
        total = 0
        for page in pages:
            rows = scan(book, page)
            if not rows:
                continue
            print("\n## %s\n" % page)
            for n, ref, tab, shown in rows:
                print("- %d: %s — %s: %s" % (n, ref, tab, shown))
            total += len(rows)
        doc.close(True)
    print("\n%d references" % total)


if __name__ == "__main__":
    sys.exit(main())

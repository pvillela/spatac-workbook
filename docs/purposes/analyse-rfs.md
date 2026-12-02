# Analysing the Reserve Fund Study

The workbook is used to analyse the RFS in two situations:

- **While the RFS is being approved.** The vendor sends drafts of a new RFS or RFS update until
  the Board approves one. Each draft is pasted into a new copy of the workbook, as described in
  [A new Reserve Fund Study](../procedures/new-rfs.md), and examined as this chapter
  describes. At that stage the *Adjustments* tab should be empty, so every amount on *Expenditures* is
  the draft's own: the analysis is of the study as the vendor wrote it, and the questions it
  raises go back to the vendor before the next draft. The draft's funding proposal is checked at
  the same time: see [Validating the RFS funding proposal](validate-funding.md).
- **After the study is approved.** Once approved, the RFS stays in the workbook until the
  next study. Along the way, the Board adjusts the timing and cost of projects, and each change
  is recorded on the *Adjustments* tab (see [Tracking project timing and
  cost](track-projects.md)). The workbook shows the RFS with those adjustments applied, beside
  the RFS's own figures, so that the study can be reviewed in the light of what has changed
  since it was approved.

## The RFS tabs

The vendor delivers the RFS as a report (PDF) and as a spreadsheet without formulas. The
spreadsheet's three tabs are pasted, unchanged, into the workbook's RFS tabs.

| Tab | What the vendor's figures are |
|---|---|
| **RFS_info** | The component inventory: item number, GL account, description, history and recommendations, normal expected life, years remaining, and the estimated cost in study-year dollars. |
| **RFS_fvalues** | The repair and replacement schedule: for each item, the cost in each year from the study year on, inflated to that year (its *future value*). Rows 10–13 hold the yearly totals, interest, contributions and balance. |
| **RFS_cashflow** | The fund balance projections: for each year, expected costs, interest, contributions and the closing balance, plus the study's parameters (opening balance, minimum balance, interest and inflation rates, contribution increases). |

Columns to the right of the vendor's data are added by this workbook. They are not part of the
paste:

- **RFS_info:** column **J** is each item's key (item number | GL account), and **K** flags an
  RFS item with no row on the *Expenditures* tab.
- **RFS_fvalues:** column **BC** is each row's key (item number | description), by which
  *Expenditures* looks up the RFS amounts.

## Where the RFS figures appear

**Expenditures** has one row per RFS item, in the order of the study. Its **adjusted RFS**
block (the columns headed by a year, from column V) shows each item's amount for
every year of the study's 30-year horizon: the RFS amount, looked up in *RFS_fvalues* by the item's
number and description, with the [Adjustments](track-projects.md#the-adjustments-tab) applied.
Amounts that differ from the RFS are shaded orange; every other amount is the RFS's own.

Row 3 of the block is the **RFS total (sum of items)**: for each year, the amounts of every
item on *RFS_fvalues* added up. It is checked against the vendor's own annual totals on
*RFS_fvalues*: a year where the two differ by more than 0.5 shows in red with bold white text,
and **No. of RFS years where totals don't add-up correctly** (T1, above the block) counts those
years. It should be 0; anything else means the vendor's totals do not add up.

Row 4 adds up the adjusted expenditure items by year.

Row 5 is the RFS total minus the items'
total. In a year the *Adjustments* tab does not touch, every item shows its RFS amount, so the
two totals are equal and row 5 is zero. In a year with adjustments, row 5 is their net effect,
negative (in red) when they add spending. A non-zero amount in a year without adjustments means
some of the RFS's spending that year reaches no row: an RFS item has no row on *Expenditures*,
or its row does not find its amounts (see [The RFS check column](#the-rfs-check-column)).

## Questions the workbook answers

### While the RFS is being approved

- **Does the draft add up?** On *Expenditures*, T1 (**No. of RFS years where totals don't
  add-up correctly**) should be 0, and so should every year of row 5, since no adjustments
  apply yet. A year in row 5 that is not zero means some of the draft's spending that year
  reaches no row; the [RFS check column](#the-rfs-check-column) shows which items.
- **What does the RFS expect to spend in a given year, and on what?** On *Expenditures*, use
  the filter button on that year's heading (row 7) of the adjusted RFS block and leave out the
  blanks: untick **(Blanks)** in Excel, **(empty)** in LibreOffice. Only the items with an
  amount that year remain. Filtering works while the tab is protected; clear the filter
  afterwards.
- **Which items drive a heavy year?** For example, in the 2024 study, 2033, with slab and garage
  roof waterproofing and the main roof. Sort that year's column, largest first (sorting needs
  the tab unprotected: see [Filtering and sorting](track-projects.md#filtering-and-sorting)).
- **What did the study assume?** *RFS_cashflow* rows 6–12 hold its parameters.
  *Projected_Balances* shows what they produce year by year; see the
  [next chapter](validate-funding.md).

### After the study is approved

In the period between the approval of a study and the following study, the Board (through SPATAC) may (and likely will) need to adjust the timing and amounts of some projects.

- **How does the Board's view differ from the RFS?** The shaded amounts of the adjusted block on
  *Expenditures*, and the rows of the *Adjustments* tab, which give each change and its reason.
  *Medium_Term_Cashflow* rows 30–32 compare the yearly totals for six years of the plan.
- **What is now expected in a given year?** Filter that year's column of the
  adjusted RFS block as above. An unshaded amount is the RFS's own; an orange one was changed on
  the *Adjustments* tab. To see only the changed ones, filter the same column by colour (Excel:
  Filter by Color; LibreOffice: Filter by Color › Background color).
- **Is the fund still on track for the next study?** *Projected_Balances* projects the fund on
  the adjusted expenditures; see [Projecting future funding](future-funding.md).

## The RFS check column

*Expenditures* column **I** (RFS check) works with column **F** (Spatac row). An **S** in F says
that the row is not expected to have RFS amounts, such as a GL account split out of an RFS item
or a project the RFS does not foresee. The check flags a row that disagrees with its S,
producing the messages in bold below:

- Rows without S must match the RFS:
  - **Not in RFS**: the row's item number and GL account are not in *RFS_info*.
  - **No RFS amounts**: the item is in *RFS_info*, but its number and description were not
    found in *RFS_fvalues*, so its RFS amounts show as zero.
- Rows with S must not match the RFS:
  - **In RFS: clear S**: the row's item number and description do have amounts in
    *RFS_fvalues*, so the S is stale. The amounts are already used, since the lookup ignores
    the S; clear the S so that the row is checked again.

A blank means the row is as expected. Rows without a GL account are not checked. The S affects
nothing but this check.

When the workbook was built, every row with a GL account and no RFS amounts was marked S, so the
check starts clear. The flags matter after a new RFS has been pasted in (see
[A new Reserve Fund Study](../procedures/new-rfs.md)) and after a row is added.

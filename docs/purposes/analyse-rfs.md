# Analysing the Reserve Fund Study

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
every year of the study's 30-year span: the RFS amount, looked up in *RFS_fvalues* by the item's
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

- **What does the RFS expect to spend in a given year, and on what?** On *Expenditures*, use
  the filter button on that year's heading (row 7) of the adjusted RFS block and leave out the
  blanks: untick **(Blanks)** in Excel, **(empty)** in LibreOffice. Only the items with an
  amount that year remain. An unshaded amount is the RFS's own; an orange one was changed on
  the *Adjustments* tab. To see only the changed ones, filter the same column by colour
  (Excel: Filter by Color; LibreOffice: Filter by Color › Background color). Filtering works
  while the tab is protected; clear the filter afterwards.
- **Which items drive a heavy year?** For example, in the 2024 study, 2033, with slab and garage
  roof waterproofing and the main roof. Sort that year's column, largest first (sorting needs
  the tab unprotected: see [Filtering and sorting](track-projects.md#filtering-and-sorting)).
- **How does Spatac's view differ from the RFS?** The shaded amounts of the adjusted block,
  and the rows of the *Adjustments* tab, which give each change and its reason.
  *Medium_Term_Cashflow* rows 30–32 compare the yearly totals for the six years of the plan.
- **What did the study assume?** *RFS_cashflow* rows 6–12 hold its parameters.
  *Projected_Balances* shows what they produce year by year; see the
  [next chapter](validate-funding.md).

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

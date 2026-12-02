# The Investment Plan

The Reserve Fund Investment Policy makes the Medium-Term Cash Flow schedule the
corporation's Investment Plan. The plan:

- starts from the latest RFS;
- adds the Board's changes to project timing, cost and priorities, and the reasons for them;
- matches investment maturities plus the cash contingency, in aggregate, to the expenditures
  expected over a five-year horizon;
- ladders maturities so that something matures at least every year, normally with terms of
  five years or less.

This chapter is the written description of the schedule that the Investment Policy asks to be
kept with the policy: its structure, its sources and how it is updated.

## Structure

The plan is the **Medium_Term_Cashflow** tab, with **Schedule_of_Investments** behind it. It
covers six years, the current year and five more, in columns B to G. Their years (row 3) follow
the base year on *Settings*. The grey ▶ End column after them closes the defined names of the
rows; never delete it.

| Row | Content | Source |
|---|---|---|
| 5 | Opening cash balance | First year: typed in, the actual cash at the end of last year. Later years: the previous year's closing balance. |
| 6 | Payables and accrued liabilities | Typed in from the previous year's balance sheet. Normally left empty in years after the first. |
| 8 | Planned contributions | The RFS funding plan (*RFS_cashflow*). |
| 9 | Revised expenditures | *Expenditures*: the current year's Current estimate; later years, the adjusted RFS amounts (the RFS as changed by the Board on the *Adjustments* tab). |
| 10 | Held investments maturing, plus interest | *Schedule_of_Investments*, held investments: the same figures as its Total of held investments. |
| 11 | Planned new investments maturing | The planned investments in rows 15–19 of earlier years, compounded at the assumed rate. Checked against the total of the planned investments on *Schedule_of_Investments*: a year that differs by more than 0.5 shows in red with bold white text. |
| 12 | Held investments bought in the current year | *Schedule_of_Investments*: the book value of the held investments whose purchase date falls in the current year, as an outflow. First year only. |
| 14 | Planned new investments | The total of rows 15–19, as an outflow. |
| 15–18 | 1- to 4-year investments to buy | Typed in. |
| 19 | 5-year investments to buy | Calculated, the balancing figure: whatever cash is left above the minimum, the carry-over and the adjustment. |
| 21 | Closing cash balance | Sum of rows 5–14. By construction, the minimum plus the carry-over plus the adjustment. |
| 23 | Additional cash carry-over | Typed in: cash to hold above the minimum. Not required unless there is an extraordinarily large expenditure planned for early in the next year. |
| 24 | Adjustment to minimum cash balance | Typed in: a plug. See [The adjustment to minimum cash balance](#the-adjustment-to-minimum-cash-balance). |
| 26 | Minimum closing cash balance | Based on *Settings*: the Board's minimum target, inflated from the year it is stated in at the RFS short-term inflation rate. |
| 30–32 | RFS versus Revised expenditures | Comparison of RFS and the Board's revised expenditures, year by year. |
| 34–36 | RFS versus projected fund balance | *Projected_Balances*, for context. Not part of the extracted Investment Plan. |

**Schedule_of_Investments** has one row per investment:

- **Held** (rows 7–46, between the Held label and the grey ▼ End row): each investment actually
  held. Type its name, due date, purchase date, book value, rate and compounding (**A**:
  interest paid annually; **C**: interest paid at maturity) in columns A–F. The term (G) and the
  columns after it are calculated.
- **Total of held investments** (row 48, below ▼ End): the held investments' cash flows by
  year. *Medium_Term_Cashflow* row 10 shows the same figures.
- **Planned** (rows 51–80, below a blank row and the Planned label): filled automatically, one row for each cell of the
  *Medium_Term_Cashflow* grid (rows 15–19, six year columns: 30 cells). Column M (folded) holds
  the row's **Grid #**: 1–5 are the 1- to 5-year terms in the first year column, 6–10 those in
  the second, and so on. A row is blank when its grid cell is empty, so the list has gaps.
- **Total of planned investments** (row 81): the planned investments' cash flows by year, for
  comparison with *Medium_Term_Cashflow* row 11.
- **Total cash flows** (row 82): the two totals added up.
- **Year columns** (N onward): each investment's cash flows. An annual-interest investment pays
  its interest in each year after purchase and before maturity. In the maturity year it pays
  back its value plus that year's interest.

## The adjustment to minimum cash balance

The **Adjustment to minimum cash balance** line is a plug that tidies the 5-year investments,
which are calculated as whatever cash is left:

- **First year:** it rounds the **5-year** investments to buy to a round amount.
- **Later years:** it brings a trivial calculated 5-year investment (absolute value under
  $1,000) to zero, adjusting the cash instead. Recheck it whenever held investments or cash
  change: a new held investment changes later years' maturities, and with them the 5-year
  investment. [`spatac-check`](../tools/check.md) reports one between $1 and $1,000.

Type a number. It changes the **Closing cash balance** by the same amount: a negative
adjustment leaves closing cash that much below the minimum. A negative amount in
any **year to buy** cell of the investment grid shows in red with bold white text: it is not
an investment, and the plan needs a different term choice or adjustment.

Usually, a whole number does the trick. If necessary, however, use an amount including cents to
offset a negative calculated 5-year investment with absolute value under one dollar (such a
negative investment rounds to zero but displays as an anomaly, with red background and bold
white text).

## Checking the plan against the policy

- **Liquidity:** closing cash (row 21) never falls below the minimum (row 26), less any
  adjustment.
- **Laddering:** *Schedule_of_Investments* shows something maturing in every year of the
  horizon: see its total rows.
- **Terms:** no term (*Schedule_of_Investments* column G) should exceed five years without a
  recorded reason.
- **Consistency:** no cell of *Medium_Term_Cashflow* is anomalous (red background and bold white text).
- **Changes:** every change from the RFS has a reason (see below).

## Updating the plan

**After a new RFS and funding plan is adopted.** Follow
[A new Reserve Fund Study](../procedures/new-rfs.md), then review the planned investments.

**Before any investment or reinvestment the approved plan does not already cover.**

1. Change the planned investments of the current year: the 1- to 4-year amounts in rows 15–18
   of column B. The 5-year row rebalances itself.
2. Extract the plan and send it for approval.

**When an investment is bought.** Record it as soon as it is bought, so that the plan shows the
cash it took:

1. On *Schedule_of_Investments*, type it into an empty yellow row of the Held block, with its
   purchase date (in the current year), book value, rate and compounding. *Medium_Term_Cashflow*
   row 12 deducts its book value from the current year's cash, and row 10 adds its interest and
   maturity in the years they fall.
2. If it is a 1- to 4-year investment, reduce that term's planned amount in
   *Medium_Term_Cashflow* column B (rows 15–18) by the amount bought. Only what was bought comes
   off: the rest of the planned amount stays planned until it is bought too.
3. If it is a 5-year investment, change nothing on *Medium_Term_Cashflow*: the 5-year row (19)
   is the balancing figure, so it drops by the amount bought by itself.

If the Held block has no empty row left, unprotect *Schedule_of_Investments*, insert a row just
above its grey ▼ End row, copy the formulas in G–X from the row above, and protect the tab
again. [`spatac-check`](../tools/check.md) reports any formula the new row is missing.

**After the Board's November decisions for the new year**, update the *Medium_Term_Cashflow* planned new investments to reflect those decisions.

**In mid to late January**, with the prior year's closing figures and the Board's November
decisions for the new year. Follow [January rollover](../procedures/rollover.md).

## The extracted plan

`spatac-investment-plan` writes the Investment Plan as a workbook of its own. It is what goes to
the Board and the broker, and it is kept with the approving minutes. It contains:

- a **cover** with the source file, the date and lines for the approving meeting;
- **Medium_Term_Cashflow**, without rows 34–36;
- **Schedule_of_Investments**.

The reasons for the Board's changes from the RFS are not part of the plan: the cover says they
are described in the Spatac workbooks for the current and previous years (the *Adjustments* tab,
and the *Expenditures* tab from column V onwards).

See [spatac-investment-plan](../tools/investment-plan.md).

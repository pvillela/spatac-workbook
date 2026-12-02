# Projecting future funding

The current funding plan fixes contributions until the next RFS. After that, the next study
will set new increases, and it helps to know ahead of time roughly what they will need to be.
The what-if section of **Projected_Balances** (columns O–Z) answers this. It projects the fund
on Spatac's revisions to the plan rather than the original RFS, with the contribution increases
you choose, and shows how close the balances come to the minimum. It assumes no change in
replacement costs.

The what-if has the same columns as the RFS block to its left and computes each year the same
way: see [The two projections](validate-funding.md#the-two-projections). It reads the RFS's
figures from the RFS tabs, never from the RFS block; only its Difference from RFS balance column
(V) compares its balance with the RFS block's.

## Spatac's revisions

- **Start:** the what-if starts in the current year (P4) from the **opening balance** in P5,
  typed from the prior year's financial statements: cash, less payables and accrued
  liabilities, plus investment principal and accrued interest. It is blank before the current
  year.
- **Expenditures:** Spatac's, from *Expenditures*: the current year's **Current estimate**, and
  for later years the **adjusted RFS** amounts (the RFS with the *Adjustments* tab applied)
  through the last year of the study's 30-year horizon. Later years use the sum of the RFS
  items.
- **Contributions:** the increases follow the RFS schedule through P6, then the increases in
  P7:P10. The first year's contributions grow from *RFS_cashflow*'s contributions for the year
  before.

Its **Difference from RFS balance** (column V) shows how far Spatac's revised plan departs from
the vendor's in each year.

## The inputs (P4:P10, above the what-if)

| Cell | Meaning |
|---|---|
| P4 | The year the projection starts: the current year (*Settings* B4). Calculated. |
| P5 | The opening balance of the current year, from the prior year's financial statements: cash, less payables and accrued liabilities, plus investment principal and accrued interest. |
| P6 | The last year whose contribution increase follows the current RFS schedule. Set it to the last year projected by the vendor (for example, 2073 for the 2024 study) to follow the schedule throughout. |
| P7–P9 | The increase in each of the first three years after that: the next study's catch-up period. P8 and P9 hold `=P7`, so the three years rise equally unless you type over them. |
| P10 | The annual increase after those three years. It holds `=RFS_SubsequentIncrease`, the current study's subsequent increase, unless you type over it. |

Each year's contributions are the previous year's grown by that year's increase. Column Q shows
the increase applied in each year, and column R the resulting contributions; column Z gives them
per unit per month.

## The result

The summary at R4:W7 gives, for each of the three margins over the minimum (see
[Margins over the minimum](validate-funding.md#margins-over-the-minimum)), its lowest value and
its first negative value, each with its year ("none" when the margin never goes negative). It
covers the current year through the last year of the study's 30-year horizon plus the **Years
between RFS updates** on *Settings*: for example, 2026–2056 with the 2024 study, 3 years between
updates and 2026 as the current year. That span covers the 30 years of the next RFS, so the what-if previews it. Its
heading (R4) shows the span.

A lowest margin below zero means the increases are not enough. Well above zero means they could
be lower.

## Finding the smallest increase that works

Use **Goal Seek** to find the catch-up increase that brings the lowest margin to zero:

- **Excel:** Data › What-If Analysis › Goal Seek.
- **LibreOffice:** Tools › Goal Seek.

Set the cell **T5** (lowest what-if margin over the minimum) to the value **0** by changing
**P7**. P8 and P9 follow P7, so one run finds the increase for all three catch-up years. If you
have typed over P8 or P9 to make the years rise unequally, Goal Seek changes P7 alone.

Goal Seek searches by trial. If it reports no solution, start P7 from a value nearer the answer,
for example the current study's increase.

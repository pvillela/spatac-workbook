# Validating the RFS funding proposal

An RFS recommends a funding plan: the contribution increases needed to keep the fund above its
minimum balance for the length of the study. Those increases rest on the study's assumptions
about interest, inflation and the planning horizon. Overly cautious assumptions raise
contributions more than necessary. **Projected_Balances** shows what the assumptions produce
and whether the vendor's arithmetic holds.

## The two projections

*Projected_Balances* has one row per year from the study year through **the last year projected
by the vendor** on *RFS_cashflow*: for example, 2024 to 2073 for the 2024 study. Years after
**the last year of the study's 30-year horizon** (2053 for the 2024 study; rows 44–63) are
shaded light grey. It holds two
projection blocks side by side:

- **Columns B–M, the RFS:** the vendor's projection, recomputed in the workbook. Its expected
  costs add up the items of *RFS_fvalues* for each year. The other inputs are read from
  *RFS_cashflow*: its interest rates (G7:G8), its contribution increases (K9:K12), its opening
  balance (C11) and its present contribution (C12). Contributions, interest and balances are
  worked out here. The block exists to check the vendor's arithmetic (see below). Its closing
  balance is also read for comparison, by *Medium_Term_Cashflow*'s RFS versus projected fund
  balance rows and by the what-if's Difference from RFS balance column; nothing else reads it. This chapter is about it.
- **Columns O–Z, the what-if:** Spatac's projection, based on revised expenditures and the
  contribution increases you choose. It is described in
  [Projecting future funding](future-funding.md).

Both blocks have the same columns and compute each year the same way, which is the vendor's
method:

| Column (RFS, what-if) | |
|---|---|
| B, O Opening balance | The previous year's closing balance. In the first year, the RFS's opening balance (RFS block) or P5 (what-if). The what-if is blank before the current year. |
| C, P Expenditures | The RFS's expected costs, the sum of its items; for the what-if, Spatac's (all expenditures are negative). |
| D, Q Contribution increase | The increase for the year. |
| E, R Contributions | Last year's contributions grown by the increase. The study's first year has the RFS's present contribution. |
| F, S Interest rate | The study's short-term rate for as many years as *Settings* B9 says, the long-term rate after: for example, with 3 in B9 and the 2024 study, the short-term rate applies to 2024–2026. |
| G, T Interest | Opening balance × interest rate. |
| H, U Closing balance | Opening balance + expenditures + contributions + interest. |

## Checking the vendor's arithmetic

Two checks compare the recomputation with *RFS_cashflow*, year by year. A year that differs by
more than 0.5 shows in red with bold white text, and a count above the block, also red when it
is not 0, gives the number of such years. Both counts should be **0**.

- **Expected costs:** each year's sum of the *RFS_fvalues* items (*Projected_Balances* column
  C) against the expected costs *RFS_cashflow* states. The count is **Cost years that differ**
  (*Projected_Balances* F12). A year that
  differs means the vendor's cash flow does not use its own item costs.
- **Closing balance:** the **Diff from RFS_cashflow balance** column (*Projected_Balances*
  column I), the recomputed balance minus the balance *RFS_cashflow* states, in whole dollars.
  The count is **Balance years that differ** (*Projected_Balances* I12). A year that differs means the vendor's balance does not follow from its own
  costs, contributions, increases and interest rates.

Raise any difference with the vendor. (*Expenditures* checks the third figure, the vendor's
annual totals on *RFS_fvalues*, against the same items: see
[Analysing the Reserve Fund Study](analyse-rfs.md#where-the-rfs-figures-appear).)

## Margins over the minimum

The RFS states a minimum desired balance (*RFS_cashflow* C10: for example, $110,000 in the 2024
study) in study-year dollars. Both projections compare each year's balance with it three ways:

| Columns (RFS, what-if) | Margin |
|---|---|
| J, W | balance minus the minimum as stated; |
| K, X | balance minus the minimum inflated to that year; |
| L, Y | balance in study-year dollars minus the minimum (PV margin). |

The summary above the RFS block (B4:G7) gives, for each margin through the last year of the
study's 30-year horizon (for example, 2024–2053 for the 2024 study), its lowest value and its first negative value, each
with its year ("none" when the margin never goes negative). The what-if has a summary of its own;
see [Projecting future funding](future-funding.md#the-result).

A lowest margin far above zero means the funding plan is more cautious than the minimum
requires. It is worth checking:

- **Interest:** the rates the study assumed (*RFS_cashflow* G7:G8) against what the fund's
  investments actually earn (*Schedule_of_Investments* column E).
- **Inflation:** the assumed rates (*RFS_cashflow* K7:K8) against recent history.
- **Horizon:** how far out the lowest margin falls. A low point near the end of the study
  depends on cost estimates decades away.

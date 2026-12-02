# spatac-investment-plan

`spatac-investment-plan` extracts the [Investment Plan](../purposes/investment-plan.md) from the
Spatac workbook as a workbook of its own. That workbook goes to the Board for approval of the Investment Plan
and to the broker.

For example:

```
spatac-investment-plan-v1_0_0 Spatac-20261121.xlsx
```

(The name carries the tool's version: see [Installing the tools](install.md).) This writes
`InvestmentPlan-20261121.xlsx` beside the source. The plan's name keeps everything after
`Spatac-` in the source's name: `Spatac-20261123b.xlsx` gives `InvestmentPlan-20261123b.xlsx`.
Options:

- `-o FILE`: write somewhere else, or when the source is not named `Spatac-<suffix>.xlsx`.
- `--force`: replace an existing output file.
- `--date YYYY-MM-DD`: the date to show as "Generated" on the cover tab. Without it, the cover shows
  today's date in the computer's own time zone.

**Save the source file before running the tool.** The tool reads the values the workbook last
calculated. It never changes the source.

## What the plan contains

| Tab | Content |
|---|---|
| **Cover** | What the plan is, the source file, the date generated and the base year, with lines to record the meeting that approved it and the minutes reference. It says that the expenditures differ from the RFS where the Board has adjusted the timing or cost of a project, and that the reasons are described in the Spatac workbooks for the current and previous years. |
| **Medium_Term_Cashflow** | The cash section and the RFS-versus-Revised comparison. |
| **Schedule_of_Investments** | Held and planned investments, with their cash flows by year and the totals. |

Formulas in the source file that refer only to the two cash-flow tabs stay formulas, so totals
can still be traced. Formulas that refer to any other tab in the source file become their values.
Every cell is locked and every tab protected, without a password, except the Cover's two lines
for the approving meeting.

## What it prints

Example:

```
Wrote InvestmentPlan-20261121.xlsx
  1364 formulas kept, 68 replaced by their values
```

## When it refuses to generate a plan

The tool refuses to generate a plan under certain conditions, producing the following error messages:

- "has no defined name …": the workbook is not a restructured Spatac workbook, or a name was
  deleted. See the [reference](../reference/names.md).
- "holds the error …": a cell of the plan shows an error, whether a formula or a typed value.
  Fix it in the source workbook, recalculate, save, and run again.
- "exists; pass --force": an InvestmentPlan for that date is already there.

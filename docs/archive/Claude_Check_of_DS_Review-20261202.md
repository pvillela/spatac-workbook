# Claude's check of the DS review of 2026-12-02

Checked against `docs/archive/DS-Review-20261202.md`. The review used `Spatac-20261202.xlsx`;
this check used `Spatac-20261202a.xlsx`, which differs only by the user's fix for Q6
(*Medium_Term_Cashflow* C15 and D24). Each finding was reproduced or read in the code. A fix is
proposed for none of them here.

## Verdict

**Every finding is factually correct.** Two are partly disputed, on severity only (Q2, Q5), and
two need a qualification (Q6 is already fixed; Q8's remedy needs a decision about P6). None is
rejected.

| ID | Review severity | Reproduced | Agree? | Note |
|---|---|---|---|---|
| Q1 | High | Yes | Yes | Block 4's validation reads `D56` for `D55:D64`. |
| Q2 | High | By code | Fact yes, severity partly | See below. |
| Q3 | High | By code | Yes | |
| Q4 | High | By code | Yes | |
| Q5 | High | Yes | Fact yes, severity no | See below. |
| Q6 | Medium | Yes | Yes, now fixed | See below. |
| Q7 | Medium | Yes | Yes | |
| Q8 | Medium | Yes | Yes, with a qualification | See below. |
| Q9 | Medium | Yes | Yes | |
| Q10 | Low/Medium | By code | Yes | |
| Q11 | Low | Yes | Yes | |
| Q12 | Low | Yes | Yes | |
| Q13 | Low | Yes | Yes | |
| Q14 | Low | By code | Yes | |
| Q15 | Low | Yes | Yes | |

## Finding by finding

**Q1 — Adjustments block 4 validation.** Confirmed in the saved file: `D55:D64` has
`AND(ISNUMBER(D56),D56>0)`, while blocks 1–3 are anchored on their first row. `spatac-check`
checks only that a validation of the right type exists, so it passes the file. Agree, High: a
valid amount in D55 can be rejected.

**Q2 — Names not required.** Confirmed: `checks.rs` requires only the names in `FORMULAS`,
`NAMES` and `ALARMS`. The block names used by `Cells::InsideBlock` and `Cells::InBlock`
(`Inv_Held`, `Inv_Planned`) and by `Cells::InputRows` (`Adj_Item`, which is in `NAMES`) are
looked up but, apart from `Adj_Item`, not required. Deleting `Inv_Held` or `Inv_Planned`
therefore switches off part of the formula check without a word. That part is High.
*Partly disputed:* deleting a name used only in formulas, such as `Cfg_MinTarget` or
`RFS_Cf_Cost`, turns those formulas into `#NAME?` at the next recalculation, and the Errors check
reports them once the file is saved. The gap there is a file saved without recalculating, so it
is Medium. Requiring every name in `names.md` is a reasonable remedy.

**Q3 — Unlocked formula cells.** Confirmed: the lock state is checked only while walking the
`FORMULAS` columns. `check.md` says "a formula cell that is unlocked" without that limit. Agree.

**Q4 — Investment Plan written with errors.** Confirmed: in `extract.rs`,
`convert_formulas` reaches `CellRawValue::Error` only for formulas that refer outside the two
kept tabs. A kept formula, or a constant, that shows an error is written to the plan. That
contradicts `docs/tools/investment-plan.md`'s "holds the error …" refusal. Agree, High: the plan
goes to the Board and the broker.

**Q5 — Hidden tabs not reported.** Reproduced: a copy with `RFS_info` set `state="hidden"` in
`xl/workbook.xml` gives "No differences". `model.rs` reads `ws.sheet_state()`, which
umya-spreadsheet never fills from the workbook part. *Severity disputed:* the guide promises
something the tool does not do, which is a real defect. But the Spatac workbook has no hidden
tabs and its procedures never hide one, so it cannot hide a workbook change. Medium.

**Q6 — The $750 investment.** Correct for `Spatac-20261202.xlsx`, and it was missed by the
builds of 2026-11-30 and 2026-12-02 (see `HANDOFF-20261202.md`). **Already fixed** in
`Spatac-20261202a.xlsx`: the user changed C15 (2027, 1-year) from 320,000 to 319,000 and D24
from 311 to 31, leaving D19 at 0.21. The review's two alternatives were not the only ones.

**Q7 — Duplicate names in the plan.** Reproduced from `Spatac-20261202a.xlsx`: `Inv_HeldFlows`,
`Inv_Years`, `MTC_NewInv` and `MTC_Years` each appear twice in the plan's `workbook.xml`, once
with `hidden="0"` (carried with the cloned sheets) and once without (added by `extract`). Agree,
including the proposed test.

**Q8 — "The study's last year".** Confirmed: `track-projects.md` and `future-funding.md`'s
summary span use 2053 (the 30-year span of `Exp_AdjustedYears`), while `future-funding.md`'s P6
example and `validate-funding.md` use 2073 (the 50 years of *RFS_cashflow* and `PB_Year`).
Agree that the guide needs two distinct terms. *Qualification:* which year P6 should take to
"follow the schedule throughout" depends on how far the RFS's contribution schedule runs. That
is a question for the user, not a wording fix, and it should be settled before the page is
corrected.

**Q9 — `install.md` build.** Confirmed: the maintainer section gives `cargo build --release`
without `bash scripts/gen-notices.sh`, which a fresh checkout needs. `build.rs`'s message says
what to run, so the step is recoverable. Agree, Medium as a documentation defect.

**Q10 — Problem order.** Confirmed: `Problem` derives `Ord` with the tab name first, so problems
sort alphabetically by tab, against `check.md`'s "in the order of the tabs". Agree.

**Q11 — "Nothing else reads the RFS block".** Confirmed: *Medium_Term_Cashflow* B34 is
`INDEX(PB_RFSBalance,…)`, and *Projected_Balances* V (`PB_Variance`) is `$U−$H`. The what-if's
inputs (O onwards) do not read the block. Agree with the review's wording.

**Q12 — README A27.** Confirmed: "item and element" twice. The `RFS_fvalues` key is item number
and description. Agree.

**Q13 — Notices.** Confirmed: `about.md.hbs` names `xlsx-diff` and `spatac-investment-plan`
only. Agree.

**Q14 — `#REF!` name reported twice.** Confirmed by code: a broken name is not entered in
`cx.names`, so the required-name pass also reports it missing. Agree.

**Q15 — Dead names in the plan.** Reproduced: `MTC_RFSBalance`, `MTC_ProjectedBalance` and
`MTC_BalanceVariance` (rows 34–36) remain in the plan, although `trim` removes those rows. Agree.
They come from the cloned sheets, the same cause as Q7, so one fix can cover both.

## Not covered by the review

- The review's "What was verified as working" agrees with this session's own checks: all ten
  alarms are detected, and the new row 49 and names are in place.
- The review raised no rule for planned investments under $1,000 in `spatac-check`. Q6 shows the
  gap; whether to add such a check is still open.

## Resolution

The user asked for all fifteen to be fixed, and for a check of planned investments under
$1,000. Done the same day (design 20): the workbook findings in `Spatac-20261202b.xlsx`, the rest
in the tools and the guide. For Q8, the terms are "the last year of the study's 30-year horizon"
(2053) and "the last year projected by the vendor" (2073); P6 takes the latter.

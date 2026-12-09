---
description: Show how the Slop Score of the current branch has evolved, from the reports sloplens saved. Use when the user asks whether the code is getting cleaner or for the slop history of a branch.
allowed-tools: Bash(git rev-parse:*), Read, Glob
---

# Slop trend

1. Reports live in `.sloplens/reports/` (or `reports.dir` in `.sloplens.json`). The latest report of a branch is `<branch>.md`; dated copies are in `<branch>/YYYY-MM-DD-HHMM.md` when `reports.history` is true. Branch names are normalized: `feature/login` becomes `feature-login`.
2. If there are no dated copies, say that history is off and how to turn it on (`"reports": { "history": true }` in `.sloplens.json`), then show the latest score only.
3. Read the `## Slop Score: X / 100` line and the errors/warnings counts of each dated report.
4. Show a small table, oldest first: date, score, band, errors, warnings, and the change from the previous run. Close with one sentence on the direction and the biggest jump.

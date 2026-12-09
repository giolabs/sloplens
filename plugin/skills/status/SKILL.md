---
description: One-line sloplens status for the current branch - Slop Score of the changes against the threshold, whether the hooks can run, and the installed version.
allowed-tools: Bash(sloplens:*), Bash(git merge-base:*), Bash(git rev-parse:*), Read
---

# sloplens status

1. `sloplens --version`. If it fails: "sloplens is not installed; the hooks are inactive" plus the install command, and stop.
2. Find the branch base with `git merge-base HEAD origin/main` (or `main`, `master`) and run `sloplens --diff <base> --format json`. Without git, scan the project.
3. Read the threshold from `.sloplens.json` (`max_score`, default 25) and whether `.sloplens-baseline.json` exists.
4. Answer in the user's language with at most three lines, for example:
   `🟢 12.4/100 (low) on the changes since main · threshold 25 · 0 errors, 3 warnings · baseline active · sloplens 0.1.0`
   Use 🟢 under the threshold with no errors, 🟡 under the threshold with errors, 🔴 above it. Suggest `/sloplens:review` when there are findings.

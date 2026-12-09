---
description: Score the AI slop a pull request adds and write a short quality section for its description. Use when the user is preparing or describing a pull request and wants the sloplens result in it.
argument-hint: "[base branch]"
allowed-tools: Bash(sloplens:*), Bash(git merge-base:*), Bash(git rev-parse:*), Read
---

# sloplens for a pull request

1. Base: `$ARGUMENTS`, or the result of `git merge-base HEAD origin/main` (fall back to `main` or `master`).
2. Run `sloplens --diff <base> --format json`.
3. Write a section in the user's language, ready to paste into the PR description:

   ```markdown
   ### Code quality (sloplens)
   Slop Score of this PR: **12.4/100 (low)** · threshold 25 · 0 errors · 3 warnings
   - SL052 generic-name ×2: `src/orders.ts:14`, `src/orders.ts:31`
   - SL040 obvious-comment ×1: `src/cart.ts:8`
   ```

   List at most 8 codes, errors first. With no findings, one line: "No slop found by sloplens."
4. If there are errors, recommend fixing them before opening the PR (`/sloplens:fix errors`). Do not open or edit the PR yourself unless asked.

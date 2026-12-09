---
description: Fix the AI slop sloplens finds, one finding at a time, until the score is under the project threshold. Use when the user asks to fix, clean up or remove slop, or accepts the fix offered at the end of a sloplens review.
argument-hint: "[errors | warnings | SL010 | path]"
allowed-tools: Bash(sloplens:*), Read, Edit, Write, Grep, Glob
---

# Fix the slop

1. **Scope.** `$ARGUMENTS` can be `errors` (default), `warnings`, a rule code such as `SL010`, or a path. Without arguments, fix errors first.
2. **Baseline score.** Run `sloplens --format json` with the same scope used in the review (prefer `--diff <base>` on a feature branch). Note the score and the findings that match the scope.
3. **Fix the cause of each finding,** heaviest first. Use the `fix` field and `sloplens --explain <code>` when the right fix is unclear. Keep behaviour the same.
4. **Never lower the score by cheating:** no `sloplens-ignore` comments, no deleting or weakening tests, no raising `max_score` in `.sloplens.json`, no renaming without changing the design. If a finding is a genuine false positive, stop and ask the user before suppressing it, with the reason.
5. **Verify.** Re-run sloplens and the project's tests (find the test command in package.json, Cargo.toml, pyproject.toml or the README). If tests fail, fix the code, not the tests.
6. **Report** before and after: score, errors and warnings, and the files you changed. If the score is still above the threshold, say what is left and offer to continue with the warnings.

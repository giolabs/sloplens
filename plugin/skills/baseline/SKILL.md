---
description: Freeze the slop a repository already has in a sloplens baseline so only new slop counts. Use when adopting sloplens on an existing codebase, or when the user asks to create, refresh or explain the baseline.
disable-model-invocation: true
allowed-tools: Bash(sloplens:*), Read
---

# sloplens baseline

1. Run `sloplens . --no-baseline --format json` and tell the user how many findings and what score the project has today, by category.
2. Explain the trade-off in two lines: with a baseline, existing findings stop counting and only new slop fails the hooks and CI; the frozen findings are still technical debt worth paying down.
3. Ask before writing. On yes, run `sloplens --write-baseline`. It writes `.sloplens-baseline.json`, which must be committed so CI uses it.
4. Confirm by running `sloplens --format json` (it should report no findings), and suggest committing the file.

To refresh an existing baseline after cleaning up, run the same command; never refresh it to hide new slop.

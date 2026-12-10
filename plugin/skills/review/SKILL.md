---
description: Review code for AI slop with sloplens and show a full report with the Slop Score, explanations, fixes and missing CLAUDE.md rules. Use when the user asks to review, audit or measure slop, asks how sloppy or clean the code or their changes are, or wants a sloplens report.
when_to_use: 'Requests like "revisá el slop", "review my changes for slop", "how clean is this branch", "sloplens report" or "what is my slop score".'
argument-hint: "[path | --diff <ref>]"
allowed-tools: Bash(sloplens:*), Bash(git rev-parse:*), Bash(git merge-base:*), Read
---

# Review the slop

1. **Check the binary.** Run `sloplens --version`. If it fails, tell the user the plugin needs the binary (`curl -fsSL https://raw.githubusercontent.com/giolabs/sloplens/main/install.sh | sh` (Windows: see https://github.com/giolabs/sloplens#install)) and stop.
2. **Pick the scope.**
   - If `$ARGUMENTS` names a path or a `--diff` ref, use it.
   - Otherwise review the branch's changes: find the base with `git merge-base HEAD origin/main` (or `main`, `master`) and use `--diff <base>`. If HEAD is the base itself or there is no git, scan the whole project.
3. **Run it:** `sloplens <scope> --format report --save`. The report goes to stdout and is saved to `.sloplens/reports/<branch>.md`; the saved path is printed on stderr. Exit code 1 only means slop was found.
4. **Show the report** in the user's language. Keep its structure, numbers, codes, file:line locations and code blocks exactly as produced; translate the prose. Do not invent findings or recompute the score.
5. **End with** the saved report path, then offer the next step from the report: fix the errors first (`/sloplens:fix errors`), then the warnings, and add the suggested rules to CLAUDE.md. Do not change any file until the user says yes.

If the report says "No slop found", say so in one line and mention the saved path.

---
description: Interactive sloplens setup for this project - asks a few questions in the console, then writes .sloplens.json, the baseline, the pre-commit hook, the CI workflow and the CLAUDE.md rules.
disable-model-invocation: true
allowed-tools: Bash(sloplens:*), Bash(git rev-parse:*), Bash(git merge-base:*), Bash(chmod:*), Read, Write, Edit, AskUserQuestion
---

# Set up sloplens in this project

Talk to the user in their language. Ask with the AskUserQuestion tool so they answer in the console with choices; never ask in a wall of text.

## 1. Look before asking

1. `sloplens --version`. If it fails, stop and give the install command: `curl -fsSL https://raw.githubusercontent.com/giolabs/sloplens/main/install.sh | sh` (Windows: see https://github.com/giolabs/sloplens#install).
2. Read what already exists: `.sloplens.json`, `.sloplens-baseline.json`, `CLAUDE.md` (or `.claude/CLAUDE.md`), `.github/workflows/`, `.git/hooks/pre-commit`. If sloplens is already set up, say what is there and only ask about what is missing or what the user wants to change.
3. Measure today's state: `sloplens . --no-baseline --format json`. Keep the score, band, error and warning counts and the top three categories.
4. Tell the user in two or three lines what you found, for example: "The project scores 41.2 (moderate) today: 12 errors, 58 warnings, mostly error handling and comments."

## 2. Ask (one AskUserQuestion call, up to four questions)

Mark the recommended option first and add "(Recommended)" to its label. Recommend based on step 1.

1. **Threshold** (header "Umbral" / "Threshold"): the score above which the Stop hook and CI fail.
   - 25 (Recommended): mature human-written code scores around 9–22.
   - 15: strict, for new projects.
   - 40: lenient, for a first rollout.
2. **Existing slop** (header "Existing code"), only if the project has findings:
   - Freeze it in a baseline (Recommended when the score is above the threshold): only new slop counts; the baseline is committed.
   - Count everything from now on: the hooks and CI see all findings.
   - Fix it now: run `/sloplens:fix` after setup.
3. **Gates** (header "Gates", multiSelect): where sloplens should block.
   - Pre-commit hook (local, not committed).
   - GitHub Action on pull requests.
   Recommend both when the project is on GitHub (`.github/` exists or the remote is github.com).
4. **CLAUDE.md** (header "CLAUDE.md"): add the rules for the patterns found, so the agent stops writing them.
   - Add the rules (Recommended).
   - Skip.

If reports history matters to the user, ask one more question in a second call: keep dated copies of every review (`reports.history`) yes or no. Otherwise default to no.

## 3. Show the plan, then apply it

List the files you will create or change in one short list and ask for a final yes. Then:

- **`.sloplens.json`**: `max_score`, `"fail_on": "error"`, and `"reports": { "history": <answer> }`. Merge into an existing file; never drop keys the user had.
- **Baseline**: `sloplens --write-baseline`, then remind them to commit `.sloplens-baseline.json`.
- **Pre-commit**: append to `.git/hooks/pre-commit` (create it with `#!/bin/sh` if missing) the line `sloplens --staged --quiet --max-score <threshold> || exit 1`, then `chmod +x .git/hooks/pre-commit`. Do not duplicate the line if it is already there.
- **GitHub Action**: create `.github/workflows/sloplens.yml` only if it does not exist:

  ```yaml
  name: sloplens
  on: pull_request
  permissions:
    contents: read
  jobs:
    slop:
      runs-on: ubuntu-latest
      steps:
        - uses: actions/checkout@v4
          with:
            fetch-depth: 0
        - uses: giolabs/sloplens@v0.3.0
          with:
            max-score: <threshold>
  ```

- **CLAUDE.md**: run `sloplens . --no-baseline --format report`, take the code block from the "Suggested rules for CLAUDE.md" section, translate the bullets to the language CLAUDE.md is written in, and append it as a "Code quality (sloplens)" section. Create CLAUDE.md if it does not exist. Keep every existing line.

## 4. Close

Summarize in the user's language: what was created or changed, the threshold, whether a baseline is active, and the next step (`/sloplens:review` to see the full report, or `/sloplens:fix` if they chose to fix the existing slop). Mention that `.sloplens/` reports stay out of git automatically.

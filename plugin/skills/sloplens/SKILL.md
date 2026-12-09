---
name: sloplens
description: Measure and remove AI slop in TypeScript/JavaScript, Python and Rust with sloplens (0-100 Slop Score, ESLint-style findings, linter insights). Use when the user asks to audit or measure slop, get a slop score, clean up AI-generated code, set up the sloplens gate in CI or pre-commit, or when a sloplens hook blocked your edit or your task close.
---

# sloplens

Slop is code that compiles and passes tests but nobody would write by hand: empty catches, `as any`, comments that restate the code, stubs, pass-through wrappers, duplicated blocks, undeclared (possibly hallucinated) dependencies, chat text left in the source. `sloplens` measures it deterministically; this plugin's hooks block it while you work.

Prompts reduce slop; a check that fails removes it. Run the tool instead of promising to be careful.

## Check the binary first

```bash
sloplens --version || cargo install --git https://github.com/giolabs/sloplens
```

If neither works, tell the user the hooks are inactive until the binary is installed, and point them to the README install section.

## Modes

| The user asks for | Do |
| --- | --- |
| "measure / audit the slop", "how sloppy is this" | Audit |
| "clean up the slop", "lower the score" | Clean |
| "add the gate to CI / pre-commit" | Gate |
| A sloplens hook blocked you | Fix the listed findings, then continue |

### Audit

```bash
sloplens <path>                       # whole tree
sloplens --diff origin/main           # only what this branch added
sloplens <path> --format json         # machine-readable, includes a fix per finding
```

Report: the Slop Score and band, the top 3 categories, the hotspot files, and the "Linter insights" block (which ESLint/Ruff rules to enable). Summarize by rule when there are more than 15 findings instead of pasting them all.

Bands: 0-10 clean · 10-25 low · 25-50 moderate · 50-75 high · 75-100 critical. Mature human-written code (httpx, NestJS, ripgrep) scores 9-22.

### Clean

1. Run `sloplens --format json` and sort by severity, then weight.
2. Fix the cause of each finding using its `fix` field.
3. Re-run until there are no errors and the diff score is under the threshold (25 unless `.sloplens.json` says otherwise).
4. Run the project's tests.

Never lower the score by adding `sloplens-ignore` comments, deleting or weakening tests, raising `max_score`, or renaming without changing the design. If a finding is a real false positive, tell the user and propose `// sloplens-ignore-next-line SL0xx` with the reason; do not add it silently.

### Gate

- Pre-commit: `sloplens --staged --quiet --max-score 25`
- CI on pull requests: `sloplens --diff origin/<base> --format markdown --max-score 25 >> "$GITHUB_STEP_SUMMARY"`, or the `giolabs/sloplens` GitHub Action.
- SARIF for GitHub code scanning: `--format sarif`.

## Configuration

`.sloplens.json` at the project root:

```json
{
  "max_score": 25,
  "fail_on": "error",
  "exclude": ["scripts/legacy/**"],
  "ignore": ["generic-name"],
  "severity": {"explicit-any": "error"},
  "weights": {"long-function": 1}
}
```

Rules can be named by ID (`SL010`) or name (`swallowed-error`). `sloplens --list-rules` prints the catalogue.

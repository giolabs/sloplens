# sloplens

**A deterministic linter for AI slop, with a 0–100 Slop Score.** It catches the code that compiles and passes tests but nobody would write by hand: swallowed errors, `as any`, comments that restate the code, stubs, pass-through wrappers, duplicated blocks, hallucinated dependencies, and chat text left in the source.

It runs on TypeScript, JavaScript, Python and Rust, parses them with [tree-sitter](https://tree-sitter.github.io/), reports like ESLint, and ships as a **Claude Code plugin** whose hooks make the agent fix its own slop before a task can close.

sloplens is checked with sloplens: its own source scores **0.0** (`sloplens .` in this repository).

```text
src/order.service.ts  score 82.6
     6:1   error    Chat residue: "Here's the updated OrderService with improved error handling"  SL002/chat-residue
    27:12  error    "as any" disables type checking  SL020/type-escape
    30:9   warning  "findOrder" only forwards to "this.getOrder"  SL050/pass-through-wrapper
    38:7   error    catch only logs and carries on  SL010/swallowed-error
    56:3   error    Elision: "... rest of the methods unchanged"  SL001/elision-comment

✖ 23 problems (10 errors, 13 warnings)

Slop Score: 82.6/100 (critical)  █████████████████████████░░░░░
1 files · 55 lines of code · 84 weighted points

Where the slop is
  AI artifacts          26%  █████░░░░░░░░░░░░░░░
  Types                 21%  ████░░░░░░░░░░░░░░░░
  Error handling        17%  ███░░░░░░░░░░░░░░░░░

Linter insights: enable these rules to prevent it
  SL020 type-escape ×3  →  @typescript-eslint/no-explicit-any, ban-ts-comment, no-unsafe-*
  SL010 swallowed-error ×2  →  eslint no-empty · ruff S110, BLE001, SIM105
```

## Why

Asking a model to write cleaner code does not remove slop; a check that fails does.

- In a study of agent-written code, prompt specificity had no significant effect on any smell category, while total lines of code correlated with architectural smells at ρ = 0.94 ([Zhu, Tsantalis & Rigby, 2026](https://arxiv.org/html/2605.02741v1)).
- LLM-generated code shows 63% more code smells than professionally written reference solutions on average ([Paul, Zhu & Bayley, 2025](https://arxiv.org/abs/2510.03029v1)).
- About 20% of packages recommended in 576,000 generated samples did not exist, a supply-chain risk known as slopsquatting ([CSO Online](https://www.csoonline.com/article/3961304/ai-hallucinations-lead-to-a-new-cyber-threat-slopsquatting.html)).
- GitClear's vendor data reports duplicated blocks rising and refactoring falling as AI assistants spread ([GitClear](https://www.gitclear.com/ai_assistant_code_quality_2025_research)).

sloplens turns those findings into a gate: it measures slop per thousand lines, normalizes it to a score, and fails when the score of a diff crosses a threshold.

## Install

macOS and Linux (glibc 2.39 or newer, such as Ubuntu 24.04 or Debian 13):

```bash
curl -fsSL https://raw.githubusercontent.com/giolabs/sloplens/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/giolabs/sloplens/main/install.ps1 | iex
```

Both scripts download the latest release binary, check its SHA-256 checksum and install it to `~/.local/bin` (Windows: `%LOCALAPPDATA%\Programs\sloplens`, added to your user `PATH`). Run them again to upgrade. Set `SLOPLENS_VERSION` (for example `v0.2.0`) to pin a release and `SLOPLENS_INSTALL_DIR` to change the directory.

Other ways:

```bash
mise use -g github:giolabs/sloplens                          # release binary through mise
cargo install --git https://github.com/giolabs/sloplens   # build from source
```

Prebuilt binaries for Linux, macOS and Windows are attached to each [release](https://github.com/giolabs/sloplens/releases), with a SHA-256 checksum and a build provenance attestation. Verify one with `gh attestation verify <file> --repo giolabs/sloplens` (see [SECURITY.md](SECURITY.md)). From source: `cargo build --release` (Rust 1.90+).

## Usage

```bash
sloplens                          # scan the current directory
sloplens src/                     # scan a folder
sloplens --diff origin/main       # only lines this branch added
sloplens --staged                 # only staged lines (pre-commit)
sloplens --max-score 25           # exit 1 when the score is above 25
sloplens --format json            # machine-readable, with a fix per finding
sloplens --format markdown        # for PR comments and job summaries
sloplens --format sarif           # GitHub code scanning
sloplens --format report --save   # full report, saved to .sloplens/reports/<branch>.md
sloplens --explain SL010          # what a code means, why it matters, how to fix it
sloplens --write-baseline         # freeze the slop the repo already has
sloplens --list-rules             # rule catalogue
sloplens --help                   # what sloplens is, with examples
```

### Report

`--format report` writes one Markdown document per run:

- the Slop Score with its band and the project threshold
- where the slop is, by category
- each error with its location, why it matters, how to fix it and a fixed example
- warnings, the linter rules that prevent each finding, and the rules missing from your `CLAUDE.md`
- next steps, with the score you get once the errors are fixed

A rule counts as covered when `CLAUDE.md` (or `.claude/CLAUDE.md`) mentions its code, for example `(SL010)`.

With `--save` the report is also written to `.sloplens/reports/<branch>.md` (`feature/login` becomes `feature-login.md`). sloplens creates `.sloplens/.gitignore`, so reports never end up in a commit.

### Baseline

On an existing codebase, `sloplens --write-baseline` writes `.sloplens-baseline.json` with a fingerprint of every current finding. Commit it: from then on, only new slop counts, locally, in the hooks and in CI. Findings are matched by file, rule and the normalized text of the line, so they survive edits elsewhere in the file. `--no-baseline` shows everything again.

Exit codes: `0` ok, `1` errors found or score above `--max-score`, `2` usage or configuration error.

## Claude Code plugin

The plugin adds two hooks and a set of commands:

- **PostToolUse** on `Edit|Write|MultiEdit`: when the edited file has slop errors, the agent gets the findings and the fix for each, and corrects them while it still has the context.
- **Stop**: before the agent can finish, sloplens scores the whole diff against `HEAD` (new files included). Above the threshold, the agent keeps working until the score drops. A retry that does not improve the score is let through, so the session never loops.

| Command | What it does |
| --- | --- |
| `/sloplens:review [path]` | Full report with explanations, fixes and CLAUDE.md rules, in your language; saved to `.sloplens/reports/` |
| `/sloplens:fix [errors\|warnings\|SL010\|path]` | Fixes findings until the score is under the threshold, then runs the tests |
| `/sloplens:explain SL010` | What a code means, and why it fired in your code |
| `/sloplens:init` | Interactive setup in the console: threshold, baseline, pre-commit, GitHub Action, CLAUDE.md rules |
| `/sloplens:status` | One line: score of your changes, threshold, version |
| `/sloplens:baseline` | Freezes existing slop so only new slop counts |
| `/sloplens:trend` | How the score of the branch evolved, from saved reports |
| `/sloplens:pr [base]` | Quality section for a pull request description |
| `/sloplens:help` | What sloplens is and how it works |

You can also ask in plain language, for example "review my changes for slop"; Claude runs `/sloplens:review`.

Install the binary first, then in a Claude Code session:

```text
/plugin marketplace add giolabs/sloplens
/plugin install sloplens@sloplens
```

Without the binary on `PATH` the hooks stay inactive and never break a session. Point them at a specific binary with `SLOPLENS_BIN`.

## CI

GitHub Action:

```yaml
on: pull_request
jobs:
  slop:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0
      - uses: giolabs/sloplens@v0.3.0
        with:
          max-score: 25
```

The action downloads the release binary, verifies its checksum, scores the pull request diff, and writes the report to the job summary. Any other CI works with `sloplens --diff origin/<base> --max-score 25`.

Pre-commit hook (`.git/hooks/pre-commit`):

```sh
#!/bin/sh
sloplens --staged --quiet --max-score 25
```

## Rules

| Rule | Name | Severity | Weight | Languages | Catches |
| --- | --- | --- | --- | --- | --- |
| [SL001](docs/rules.md#sl001) | `elision-comment` | error | 8 | ts, py, rs | Elision comment: the agent truncated code ("... rest of code unchanged"). |
| [SL002](docs/rules.md#sl002) | `chat-residue` | error | 8 | ts, py, rs | Assistant chat text left in the code ("Here's the updated...", "Certainly!"). |
| [SL003](docs/rules.md#sl003) | `markdown-fence` | error | 8 | ts, py, rs | Markdown code fence (```) inside a source file. |
| [SL004](docs/rules.md#sl004) | `placeholder-secret` | error | 6 | ts, py, rs | Placeholder credential or value in a string literal. |
| [SL010](docs/rules.md#sl010) | `swallowed-error` | error | 7 | ts, py, rs | Empty catch, a catch that only logs and carries on, or (Rust) `let _ =` on a call, `.ok();`, `Err(_) => {}`: the error disappears. |
| [SL011](docs/rules.md#sl011) | `bare-except` | error | 6 | py | Bare except: also catches KeyboardInterrupt and SystemExit. |
| [SL012](docs/rules.md#sl012) | `broad-except` | warning | 2 | py | except Exception: broad handlers tend to hide bugs. |
| [SL020](docs/rules.md#sl020) | `type-escape` | error | 5 | ts, rs | Type-system escape hatch (as any, as unknown as T, @ts-ignore; unsafe without a SAFETY comment). |
| [SL021](docs/rules.md#sl021) | `explicit-any` | warning | 1 | ts, py | Explicit any / Any type. |
| [SL022](docs/rules.md#sl022) | `blanket-suppression` | warning | 3 | ts, py, rs | Suppression without a specific rule (eslint-disable, # type: ignore, # noqa, crate-wide #![allow(...)]). |
| [SL030](docs/rules.md#sl030) | `stub-body` | error | 6 | ts, py, rs | Unimplemented function (pass, NotImplementedError, throw new Error('Not implemented'), todo!(), unimplemented!()). |
| [SL040](docs/rules.md#sl040) | `obvious-comment` | warning | 1 | ts, py, rs | The comment restates the next line of code. |
| [SL041](docs/rules.md#sl041) | `narrative-comment` | warning | 2 | ts, py, rs | Narrative or diff-anchored comment ("Now we...", "Step 1:", "Added error handling"). |
| [SL042](docs/rules.md#sl042) | `hedging-comment` | warning | 3 | ts, py, rs | Comment admitting a shortcut ("for now", "should work", "in a real app..."). |
| [SL043](docs/rules.md#sl043) | `todo-left` | warning | 1 | ts, py, rs | TODO/FIXME/HACK/XXX without a ticket reference. |
| [SL044](docs/rules.md#sl044) | `commented-out-code` | warning | 2 | ts, py, rs | Block of commented-out code. |
| [SL045](docs/rules.md#sl045) | `comment-density` | warning | 3 | ts, py, rs | Line-comment density far above normal for the file size. |
| [SL050](docs/rules.md#sl050) | `pass-through-wrapper` | warning | 3 | ts, py, rs | Function that only forwards its arguments to a sibling function. |
| [SL051](docs/rules.md#sl051) | `single-impl-interface` | warning | 3 | ts, py, rs | I-prefixed interface, abstract class, ABC or trait with a single implementation. |
| [SL052](docs/rules.md#sl052) | `generic-name` | warning | 1 | ts, py, rs | Filler name (processData, handleData, result2). |
| [SL053](docs/rules.md#sl053) | `long-function` | warning | 3 | ts, py, rs | Function longer than 60 lines (the dominant smell in agent-written code). |
| [SL054](docs/rules.md#sl054) | `defensive-overcheck` | warning | 2 | py | isinstance/None check on a parameter already typed as non-optional. |
| [SL060](docs/rules.md#sl060) | `duplicate-block` | warning | 4 | ts, py, rs | Block of 6+ lines duplicated elsewhere in the scanned code. |
| [SL070](docs/rules.md#sl070) | `undeclared-import` | error | 6 | ts, py, rs | Import of a package not declared in package.json, requirements/pyproject or Cargo.toml: possibly hallucinated (slopsquatting). |
| [SL080](docs/rules.md#sl080) | `debug-leftover` | warning | 1 | ts, rs | Leftover console.log, debugger statement or dbg!(). |

Every code links to [docs/rules.md](docs/rules.md), which explains it with an example of the slop, the fixed version, how to fix it and the ESLint, Ruff or Clippy rule that prevents it upstream. Test files skip the rules that are noise there (mocks, fixtures, deliberate `try/catch`).

## The Slop Score

```text
score   = 100 × (1 − e^(−density / 160))
density = Σ weights / (max(LOC, 300) / 1000)
```

Density normalizes by size, so five errors in 50 lines weigh more than in 5,000. The 300-line floor keeps one finding in a tiny file from reading as 90. In diff mode, LOC counts only the added lines.

| Band | Score |
| --- | --- |
| clean | 0–10 |
| low | 10–25 |
| moderate | 25–50 |
| high | 50–75 |
| critical | 75–100 |

The constant 160 is calibrated so that mature, human-written code lands in the *low* band or below:

| Code | Lines | Errors | Warnings | Score |
| --- | --- | --- | --- | --- |
| [encode/httpx](https://github.com/encode/httpx) (Python) | 6,220 | 0 | 119 | 22.4 low |
| [nestjs/nest](https://github.com/nestjs/nest) `packages/` (TypeScript) | 156,856 | 210 | 1,947 | 14.6 low |
| [BurntSushi/ripgrep](https://github.com/BurntSushi/ripgrep) (Rust) | 39,448 | 6 | 162 | 9.1 clean |
| sloplens itself (Rust) | 3,323 | 0 | 0 | 0.0 clean |
| `tests/fixtures/ts-sloppy` | 55 | 10 | 13 | 82.6 critical |
| `tests/fixtures/py-sloppy` | 31 | 6 | 9 | 67.5 high |
| `tests/fixtures/rs-sloppy` | 46 | 10 | 9 | 82.6 critical |
| `tests/fixtures/*-clean` | 12–47 | 0 | 0 | 0.0 clean |

## Configuration

`.sloplens.json` at the project root:

```json
{
  "max_score": 25,
  "fail_on": "error",
  "exclude": ["scripts/legacy/**"],
  "ignore": ["generic-name"],
  "severity": { "explicit-any": "error", "long-function": "off" },
  "weights": { "duplicate-block": 2 },
  "baseline": ".sloplens-baseline.json",
  "reports": { "dir": ".sloplens/reports", "history": false }
}
```

`reports.history` also keeps a dated copy of every saved report in `<dir>/<branch>/`, which `/sloplens:trend` reads. Set `reports.dir` to a tracked folder such as `docs/sloplens` to commit reports instead.

`.gitignore` is respected, and `node_modules`, `dist`, `build`, `.venv`, `*.d.ts` and minified files are always skipped.

Suppress a single finding with a comment, naming the rule by ID or name:

```ts
// sloplens-ignore-next-line SL010
try { optionalWarmup(); } catch {}
```

`sloplens-ignore-line` works on the same line, and `sloplens-ignore-file` in the first five lines skips the file.

## How it works

Each file is parsed with tree-sitter (Python, TypeScript, TSX/JavaScript, Rust). Rules run on the syntax tree, so strings and comments are never mistaken for code. Comment rules use classifiers for elision, chat residue, narration, hedging, and restating the next line. Cross-file passes find duplicate blocks, interfaces with a single implementation, and imports missing from `package.json`, `requirements*.txt`, `pyproject.toml` or `Cargo.toml` (monorepo workspaces, Cargo workspaces and tsconfig path aliases included). In Rust, `#[cfg(test)]` modules and `#[test]` functions count as test code. The same input always produces the same score: no model runs at scan time.

## Related tools

[stopslop](https://github.com/mgiovani/stopslop), [sloplint](https://github.com/dannote/sloplint), [sloppylint](https://github.com/rsionnach/sloppylint), [AntiSlop](https://github.com/skew202/antislop), [deslop](https://github.com/chinmay-sawant/deslop) and [agent-slop-lint](https://github.com/JordanGunn/agent-slop-lint) attack the same problem from different angles. sloplens focuses on a size-normalized score for diffs and on feeding the result back to the coding agent through hooks.

## Limitations

sloplens detects symptoms, not intent. A low score does not prove good design, and it says nothing about who wrote the code. Import checks compare against the manifest; they do not query npm or PyPI. Cohesion problems (logic split across files that belong together) need a human or an architect-style review.

## Contributing

Bug reports with a minimal snippet, and false positives from real code, are the most useful contributions. Every change goes through a reviewed pull request; [CONTRIBUTING.md](CONTRIBUTING.md) describes the flow. Report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

The licenses cover the code. They do not grant permission to use the sloplens name or logo to identify a different product.

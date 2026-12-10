---
description: Explain what sloplens is, how the Slop Score works and which /sloplens commands exist. Use when the user asks what sloplens is, how to use it, or for help with the plugin.
allowed-tools: Bash(sloplens:*)
---

# sloplens help

Answer in the user's language, in this order and briefly:

1. **What it is.** sloplens is a deterministic linter for AI slop: code that compiles and passes tests but nobody would write by hand (swallowed errors, `as any`, comments that restate the code, stubs, wrappers that only forward arguments, duplicated blocks, packages that don't exist, chat text in the source). It runs on TypeScript, JavaScript, Python and Rust.
2. **The score.** Every finding has a code (SL001–SL080) and a weight. The Slop Score is weighted findings per thousand lines on 0–100: 0–10 clean, 10–25 low, 25–50 moderate, 50–75 high, 75–100 critical. Mature human-written code scores around 9–22.
3. **What runs automatically.** After every edit, a hook blocks errors in the edited file. When the agent tries to finish, another hook checks the score of all the changes and keeps working until it is under the threshold (25 by default, `max_score` in `.sloplens.json`).
4. **Commands:**

   | Command | What it does |
   | --- | --- |
   | `/sloplens:review` | Full report with explanations, fixes and CLAUDE.md rules; saved to `.sloplens/reports/` |
   | `/sloplens:fix` | Fixes findings until the score is under the threshold |
   | `/sloplens:explain SL010` | What a code means and why it fired |
   | `/sloplens:init` | Interactive setup for this project |
   | `/sloplens:status` | One-line score of your changes |
   | `/sloplens:baseline` | Freeze existing slop so only new slop counts |
   | `/sloplens:trend` | How the score evolved on this branch |
   | `/sloplens:pr` | Quality section for a pull request |

   You can also just ask, for example "revisá el slop de mis cambios".
5. **Status line.** Run `sloplens --version`; if it fails, say the hooks are inactive and give the install command `curl -fsSL https://raw.githubusercontent.com/giolabs/sloplens/main/install.sh | sh` (Windows: see https://github.com/giolabs/sloplens#install).

Links: README https://github.com/giolabs/sloplens · all codes https://github.com/giolabs/sloplens/blob/main/docs/rules.md

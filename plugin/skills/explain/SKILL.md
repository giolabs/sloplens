---
description: Explain what a sloplens code (SL001-SL080) means, why it matters and how to fix it, and why it fired at a specific line of this project. Use when the user asks what an SL code means or why sloplens flagged something.
argument-hint: "<SL010 | swallowed-error> [file:line]"
allowed-tools: Bash(sloplens:*), Read
---

# Explain a sloplens code

1. Run `sloplens --explain $0`. If the rule is unknown, show `sloplens --list-rules` and ask which one they meant.
2. Present it in the user's language: what it catches, why it matters, the slop and fixed examples, how to fix it, the linter rule that prevents it, and the rule to add to CLAUDE.md.
3. If a location was given (`$1`), or the code appears in this project (`sloplens --format json` and look for the code), read that line and explain why it fired there and what the fix would look like in that exact code. Do not edit anything unless asked.

# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-09

### Added

- 25 rules across AI artifacts, error handling, types, stubs, comments, design, duplication, dependencies and debug leftovers, for TypeScript, JavaScript and Python.
- tree-sitter parsing for Python, TypeScript and TSX/JavaScript.
- Slop Score (0–100), normalized per KLOC and calibrated against httpx and NestJS.
- Output formats: stylish, JSON, Markdown and SARIF 2.1.0, with linter insights.
- `--diff`, `--staged` and `--max-score` for pull requests and pre-commit.
- `.sloplens.json` configuration and `sloplens-ignore` suppression comments.
- Claude Code hook modes (`--hook post-tool-use`, `--hook stop`) and a Claude Code plugin with a marketplace manifest.
- GitHub Action and release workflow with prebuilt binaries for Linux, macOS and Windows.

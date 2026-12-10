# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.3.0] - 2026-12-10

### Added

- `install.sh` (Linux, macOS) and `install.ps1` (Windows) download the release binary, verify its SHA-256 checksum and install it without a Rust toolchain.

### Changed

- The Claude Code hooks also look for the binary in `~/.local/bin`.

## [0.2.0] - 2026-12-09

### Added

- `--format report`: a full Markdown report with the score, bands, categories, each error explained with a fixed example, warnings, linter rules and the rules missing from `CLAUDE.md`.
- `--save` writes the report to `.sloplens/reports/<branch>.md`, kept out of git; `reports.dir` and `reports.history` in `.sloplens.json`.
- `--write-baseline` and `.sloplens-baseline.json`, so only new slop counts on an existing codebase; `--no-baseline`.
- `--explain <rule>` with why it matters, a slop and a fixed example, and the rule for `CLAUDE.md`.
- `--help` explains what sloplens is, with examples.
- Claude Code commands: `/sloplens:review`, `fix`, `explain`, `init` (interactive), `status`, `baseline`, `trend`, `pr` and `help`.

### Fixed

- The closing line of a multi-line string no longer counts as code.
- Chat prose detection skips lines that contain a string literal.

## [0.1.0] - 2026-12-09

### Added

- 25 rules across AI artifacts, error handling, types, stubs, comments, design, duplication, dependencies and debug leftovers, for TypeScript, JavaScript, Python and Rust.
- tree-sitter parsing for Python, TypeScript, TSX/JavaScript and Rust.
- Slop Score (0–100), normalized per KLOC and calibrated against httpx, NestJS and ripgrep. sloplens scores 0.0 on its own source.
- Output formats: stylish, JSON, Markdown and SARIF 2.1.0, with linter insights.
- `--diff`, `--staged` and `--max-score` for pull requests and pre-commit.
- `.sloplens.json` configuration and `sloplens-ignore` suppression comments.
- Claude Code hook modes (`--hook post-tool-use`, `--hook stop`) and a Claude Code plugin with a marketplace manifest.
- GitHub Action and release workflow with prebuilt binaries for Linux, macOS and Windows, SHA-256 checksums and build provenance attestations.
- Contribution flow, code of conduct, security policy, issue and pull request templates, CODEOWNERS and Dependabot.

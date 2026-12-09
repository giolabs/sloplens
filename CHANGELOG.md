# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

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

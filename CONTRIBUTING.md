# Contributing to sloplens

Thanks for helping. The most valuable contributions are reports of false positives and false negatives from real code, because every rule is a heuristic.

## Reporting a false positive or a missed case

Open an issue with:

1. The rule ID (for example `SL050`).
2. A minimal snippet that reproduces it.
3. Why the finding is wrong, or which slop it should have caught.

## Development

```bash
cargo build
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
```

CI runs the same checks on Linux, macOS and Windows, plus a build on the minimum supported Rust version (1.90).

## Keep sloplens free of slop

`sloplens .` must report nothing on this repository; CI checks it. Fix the cause of a finding rather than suppressing it.

## Adding or changing a rule

1. Add the rule to `RULES` in `src/rules.rs`: ID, name, category, severity, weight, description, fix, and the existing linter rules that cover it.
2. Implement it in `src/analyze/python.rs`, `src/analyze/typescript.rs`, `src/analyze/rust.rs`, or `src/analyze/mod.rs` when it is shared.
3. Add a case to a sloppy fixture in `tests/fixtures/` and assert it in `tests/integration.rs`. Make sure the clean fixtures still score 0.
4. Run sloplens on a couple of mature human-written repositories and check the rule does not flood them. Mention the numbers in the pull request.
5. Regenerate `docs/rules.md` from `sloplens --list-rules --format json` and update the table in the README.

Weights matter: they move the score. Errors are reserved for findings with no legitimate reading; anything that needs judgment is a warning.

## License

By contributing, you agree that your contributions are dual licensed under MIT OR Apache-2.0, as described in the README.

## What and why

<!-- What this changes and the problem it solves. Link the issue: "Closes #123". -->

## Checklist

- [ ] `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass locally
- [ ] `cargo run -- . --fail-on warning` reports nothing (sloplens stays free of slop)
- [ ] New or changed rules have a case in `tests/fixtures/` and an assertion in `tests/integration.rs`
- [ ] For rule changes: results on a mature human-written repository are in the description
- [ ] README, `docs/rules.md` and `CHANGELOG.md` are updated when behaviour changes
- [ ] No new dependency, or the reason for it is explained below

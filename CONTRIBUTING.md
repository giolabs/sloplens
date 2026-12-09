# Contributing to sloplens

Thanks for helping. The most valuable contributions are reports of false positives and missed slop from real code, because every rule is a heuristic.

By taking part you agree to follow the [code of conduct](CODE_OF_CONDUCT.md). Security problems go through [SECURITY.md](SECURITY.md), never a public issue.

## How a contribution flows

1. **Start with an issue.** For anything bigger than a typo, open or comment on an issue first and say you want to take it. That avoids two people building the same thing, and a rule idea that would misfire gets caught before code is written. Small fixes can go straight to a pull request.
2. **Fork and branch.** Fork the repository and branch from `main`: `fix/…`, `feat/…`, `rules/…` or `docs/…`.
3. **Make the change and check it locally** (see below). Keep a pull request to one concern; two unrelated changes are two pull requests.
4. **Open a pull request** against `main` and fill in the template. Title it `type: summary`, where type is `feat`, `fix`, `rules`, `docs`, `ci` or `chore`; the title becomes the commit message.
5. **CI runs.** For a first-time contributor, a maintainer approves the run before it starts; that is a GitHub safeguard, not a judgement on the change. Lint, tests on Linux, macOS and Windows, the MSRV build and the sloplens self-scan must all pass.
6. **Review.** A code owner reviews every pull request. Changes to `.github/`, `plugin/`, `action.yml` and the Cargo files get extra scrutiny because they run on users' machines or publish releases. Answer or resolve every review comment; pushing new commits dismisses earlier approvals.
7. **Merge.** A maintainer squash-merges once it is approved and green. `main` only moves through reviewed pull requests; nobody pushes to it directly.

## Development

```bash
cargo build
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo run -- . --fail-on warning     # sloplens on its own source: must report nothing
```

The minimum supported Rust version is 1.90.

## Keep sloplens free of slop

sloplens must pass its own scan with zero findings, and CI enforces it. Fix the cause of a finding instead of suppressing it. A `sloplens-ignore` comment needs a reason in the pull request, and a reviewer has to agree with it.

Using an AI assistant is fine. You are responsible for every line: it must pass the self-scan, and you should be able to explain any part of it in review.

## Reporting a false positive or a missed case

Use the "False positive or missed slop" issue form with the rule ID, a minimal snippet, and why the result is wrong.

## Adding or changing a rule

1. Add the rule to `RULES` in `src/rules.rs`: ID, name, category, severity, weight, languages, description, fix, and the existing linter rules that cover it.
2. Implement it in `src/analyze/python.rs`, `src/analyze/typescript.rs`, `src/analyze/rust.rs`, or `src/analyze/mod.rs` when it is shared.
3. Add a case to a sloppy fixture in `tests/fixtures/` and assert it in `tests/integration.rs`. The clean fixtures must still score 0.
4. Run sloplens on a couple of mature human-written repositories and check the rule does not flood them. Put the numbers in the pull request.
5. Document the rule in `docs/rules.md` with a "Slop" and a "Fixed" example (check that the first triggers the rule and the second does not), and add its row to the table in the README.

Weights move the score. Errors are reserved for findings with no legitimate reading; anything that needs judgement is a warning.

## Dependencies

Every dependency is code that runs on users' machines. Propose a new one in the pull request description with the reason, and prefer the standard library when it is close enough. Dependabot opens weekly update pull requests for Cargo and GitHub Actions; they go through the same review.

## Releases

Maintainers release by pushing a protected `v*` tag; see [RELEASING.md](RELEASING.md).

## License

Contributions are dual licensed under MIT OR Apache-2.0, as described in the README, without any additional terms or conditions.

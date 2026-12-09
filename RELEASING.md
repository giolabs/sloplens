# Releasing

Only maintainers can release: `v*` tags are protected, and the release workflow runs only from those tags.

1. Make sure `main` is green and up to date locally: `git switch main && git pull`.
2. Bump `version` in `Cargo.toml` and `plugin/.claude-plugin/plugin.json`, run `cargo build` so `Cargo.lock` follows, and move the `Unreleased` notes in `CHANGELOG.md` under the new version with today's date. Write the release notes in `.github/release-notes/vX.Y.Z.md` (without a title; the workflow names the release "sloplens vX.Y.Z"). Land all of this through a pull request like any other change. Without a notes file, GitHub generates the notes from merged pull requests.
3. Tag the merged commit and push the tag:

   ```bash
   git tag -a v0.2.0 -m "sloplens 0.2.0"
   git push origin v0.2.0
   ```

4. The release workflow creates a draft release, builds binaries for five targets, attaches checksums and build provenance attestations, then publishes it. Check one binary:

   ```bash
   gh release download v0.2.0 --repo giolabs/sloplens --pattern 'sloplens-x86_64-unknown-linux-gnu.tar.gz'
   gh attestation verify sloplens-x86_64-unknown-linux-gnu.tar.gz --repo giolabs/sloplens
   ```

5. Optional: publish the crate with `cargo publish` from a maintainer's machine.

Never move or delete a published tag. If a release is broken, ship a new patch version.

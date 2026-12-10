# Release Checklist

- Review changes since the previous release and choose the version. For pre-1.0
  versions, increment the patch for compatible changes and the minor for breaking
  changes. The first release is `0.1.0`.
- Upgrade compatible dependencies with `cargo upgrade` from
  [cargo-edit](https://crates.io/crates/cargo-edit). Use `cargo upgrade --dry-run`
  to review available updates first.
- Update the version in `Cargo.toml` and any current version examples in the README.
- Run the checks:

  ```sh
  cargo fmt --all -- --check
  cargo clippy --all-targets -- -D warnings
  cargo test
  cargo build --examples
  cargo doc --no-deps
  ```

- Review the package contents with `cargo package --list` and prepare release
  notes describing the changes and any migration steps. Link associated merged
  pull requests where available. Start the notes with `Changes in this release:`.
- Make a release commit, for example `Release unftp-site-mime-type version 0.1.0`.
  Ensure the release files are committed, then run `cargo publish --dry-run`.
- Push the release commit to `master`. Create and push an annotated tag matching
  the version, using `v` followed by the version number:

  ```sh
  git push origin master
  git tag -a v0.1.0 -m "Release unftp-site-mime-type version 0.1.0"
  git push origin v0.1.0
  ```

- Create a GitHub release from that tag, titled `unftp-site-mime-type 0.1.0`, with
  the prepared release notes. Do not repeat the title as a heading in the notes.
- Publish the same committed version to crates.io with `cargo publish`. Verify
  that the version is available on crates.io and check its docs.rs build.

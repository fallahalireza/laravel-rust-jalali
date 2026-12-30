# Releasing

1. Ensure `cargo fmt --check`, `cargo test` and `cargo doc --no-deps` pass.
2. Update `CHANGELOG.md` and the version in `Cargo.toml`, then commit.
3. Run `cargo publish --dry-run` and inspect `cargo package --list`.
4. Tag the release: `git tag rust-v0.1.0 && git push origin rust-v0.1.0`.
5. Run `cargo publish` (crates.io versions are immutable; use `cargo yank` if needed).

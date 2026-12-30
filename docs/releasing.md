# Releasing

Maintainers should follow this checklist for every release.

## Pre-release checks

```bash
cargo fmt --check
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo package --list
```

All must pass. Any calendar, parsing or formatting change must update the shared `spec/`
vectors and keep the PHP and Go siblings in sync.

## Prepare the release

1. Update `CHANGELOG.md` under a new version heading following
   [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and Semantic Versioning.
2. Update `version` in `Cargo.toml`; run `cargo test` once more so `Cargo.lock` stays in
   sync (the lock file is committed and included in the package).
3. Commit the changes.

## Dry run

```bash
cargo publish --dry-run
```

Inspect the packaged file list (`cargo package --list`) and confirm it includes `src/`,
`tests/`, `lang/`, `spec/`, `examples/`, docs and metadata files listed in `Cargo.toml`.

## Tag, push and publish

```bash
git tag rust-v0.1.0
git push origin main
git push origin rust-v0.1.0
cargo publish
```

Tag names use the `rust-v` prefix to avoid collisions with the PHP and Go sibling repos.
crates.io versions are immutable; if a defective release is published, yank it with
`cargo yank --vers <version>` and release a patch version.

## GitHub release

Create a GitHub release from the tag with the relevant changelog section. If automated
publishing is desired, configure `CARGO_REGISTRY_TOKEN` as a repository secret and enable
the publish step in `.github/workflows/release.yml.stub` (renamed to `release.yml`).

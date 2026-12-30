# Contributing

Thanks for considering a contribution! Please open an issue first for significant changes.

## Development setup

```bash
git clone https://github.com/fallahalireza/laravel-rust-jalali.git
cd laravel-rust-jalali
cargo test
```

Requires Rust 1.99+ (see `rust-toolchain.toml`) and Git.

## Checks

```bash
cargo fmt --check
cargo test
cargo doc --no-deps
```

## Rules for changes

- **Calendar core:** any conversion, leap-year or formatting change requires updating
  `spec/SPEC.md` and the shared conformance vectors in `spec/conformance/v1/`.
- **Spec sync:** `spec/` is shared with `fallahalireza/laravel-php-jalali` and
  `fallahalireza/laravel-go-jalali`; keep all three in sync.
- **Laravel Rust layer:** keep the integration idiomatic and aligned with
  `spatie/package-template-laravel-rust`.
- **Documentation:** public items must be documented (`missing_docs` is enabled).
- **Guides:** update the relevant page in `docs/` when behaviour or public APIs change.
- **Backwards compatibility:** follow SemVer.

## Commit messages

Use short imperative summaries, e.g. `Add jdate MiniJinja filter`.

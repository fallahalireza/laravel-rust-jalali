# Testing

## Commands

```bash
cargo fmt --check
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo run --release --example benchmark
```

## Test layout

| Path | Coverage |
|---|---|
| `tests/conformance.rs` | Shared spec vectors, locale sync, DST and full-range round trip |
| `tests/provider.rs` | Laravel Rust provider: config/env, filters/service, validation, Jiff conversions |
| `src/lib.rs` doctest | Registers `service_provider()` |
| `examples/benchmark.rs` | Cross-language benchmark harness (not a test) |

### Conformance tests (`tests/conformance.rs`)

- `locale_data_matches_spec` — embedded locales equal `spec/data/locales/*.json`.
- `calendar_year_table` — every row of `spec/data/calendar.json`.
- `conversion_vectors` — all 8,295 conversion vectors.
- `arithmetic_vectors` — addDays, addMonths, addYears, boundaries, calendar info and diffs.
- `format_vectors` — all 462 format vectors.
- `parse_vectors` — all 49 parse vectors.
- `error_vectors` — all 16 error vectors.
- `full_range_round_trip` — all 1,183,020 days of the supported range.
- `tehran_dst_behaviour` — spring-forward gap, fall-back overlap, elapsed vs calendar
  arithmetic.

### Provider tests (`tests/provider.rs`)

- `registers_package_defaults` — default config and HTTP response through `Inject<Service>`.
- `environment_settings_reach_the_service` — `JALALI_LOCALE` / `JALALI_DIGITS`.
- `application_configuration_overrides_environment_settings`.
- `validation_rules_accept_and_reject_jalali_values`.
- `converts_between_jiff_types`.

Last recorded run: 9 conformance tests, 5 provider tests and 1 doctest pass. Note that on
memory-constrained machines, linking the doctest with the full Laravel dependency graph can
be slow; use `cargo test --tests` to run only the integration/unit test targets when needed.
CI runs the full `cargo test`.

## CI

- `ci.yml`: `cargo fmt --check`, `cargo test`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`
  on Rust 1.99.0.
- `laravel-compatibility.yml`: weekly run that updates `laravel-rust` to the latest
  compatible release and runs `cargo test`.
- `release.yml.stub`: release workflow skeleton (dry-run `cargo publish`; token publish
  step can be enabled after configuring `CARGO_REGISTRY_TOKEN`).

## Verification reports

See [Correctness](correctness.md) for shared vector totals and extended external
verification, and [Benchmarks](benchmarks.md) for performance data and checksum integrity.

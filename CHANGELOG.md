# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added

- Framework-independent Jalali calendar core:
  - Borkowski Solar Hijri engine exact for Jalali years -61..3177.
  - Immutable `Date`, `DateTime`, `Gregorian` and `Period` types.
  - `Weekday`, `MonthOverflow` and `Digits` types.
  - Conversion, calendar, weekday, day-of-year and week-of-year helpers.
  - Explicit `Clamp`/`Overflow` month and year arithmetic.
  - Signed differences (`diff_in_days`, `diff_in_months`, `diff_in_years`, `diff`).
  - Timezone-aware `DateTime` with `Zone` (IANA via `chrono-tz` or fixed offset), DST
    gap/overlap handling and default `Asia/Tehran`.
  - ICU-style formatter and strict/flexible parser with Persian/Arabic digit
    normalization, quoted literals, localized names, weekday validation and offsets.
  - Built-in locales `fa-IR`, `fa-AF` and `en`; digit styles `latin`, `persian`, `arabic`.
  - Typed `Error` enum and `Result` alias.
- Laravel Rust integration:
  - `Config` section with `JALALI_LOCALE` and `JALALI_DIGITS` environment settings.
  - `Service` singleton built from configuration, with `format_date`,
    `format_datetime` and `format_datetime_with`.
  - `service_provider()` using `spatie-laravel-package-tools`.
  - MiniJinja filters `jdate`, `jdateFa` and `jdateJalali`.
  - Validation rules `JalaliDate`, `JalaliDateTime` and `JalaliFormat` with embedded
    English and Persian translations (`lang/en.json`, `lang/fa.json`).
  - Jiff interoperability: `Date::from_civil` / `to_civil`,
    `DateTime::from_jiff_timestamp` / `to_jiff_timestamp`.
- Shared language-agnostic specification (`spec/SPEC.md`), year table, locale data and
  conformance vectors in `spec/conformance/v1/`.
- Tests: 9 conformance tests (including full 1,183,020-day round trip and Tehran DST),
  5 provider/integration tests and 1 doctest.
- Examples: `examples/benchmark.rs` cross-language benchmark harness.
- Documentation set under `docs/`, CI and Laravel-compatibility workflows, release
  workflow stub, dependabot config, issue templates, changelog, contributing guide,
  security policy and MIT license.

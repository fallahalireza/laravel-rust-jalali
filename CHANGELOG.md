# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added

- Jalali calendar core (`Date`, `DateTime`, formatting, parsing, timezone-aware arithmetic).
- Laravel Rust package: `Config` section with `JALALI_LOCALE` and `JALALI_DIGITS`,
  singleton `Service`, `service_provider()`, MiniJinja filters `jdate`, `jdateJalali`,
  `jdateFa`, embedded `en`/`fa` translations.
- Validation rules `JalaliDate`, `JalaliDateTime`, `JalaliFormat`.
- Jiff conversions: `Date::from_civil`, `Date::to_civil`,
  `DateTime::from_jiff_timestamp`, `DateTime::to_jiff_timestamp`.
- Shared conformance suite (`spec/conformance/v1/`), DST tests and full-range round-trip.

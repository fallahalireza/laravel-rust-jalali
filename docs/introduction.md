# Introduction

`laravel-rust-jalali` brings the Jalali (Solar Hijri) calendar to Laravel Rust
applications. It combines a framework-independent core for conversion, arithmetic,
formatting, parsing and timezone handling with a native Laravel Rust package providing a
configurable service, MiniJinja filters, validation rules, embedded translations and Jiff
interoperability.

The calendar rules, formatting tokens, parsing rules, locale data and conformance vectors
are shared with the PHP and Go sibling packages.

## Design principles

- **Correct and explicit.** Calendar arithmetic uses Borkowski's algorithm with the
  complete leap-year table for Jalali years **-61 through 3177** (3,239 years, 1,183,020
  days). Month and year arithmetic take an explicit `MonthOverflow` mode (`Clamp` or
  `Overflow`).
- **Immutable values.** `Date` is `Copy`; `DateTime` stores its instant and components
  immutably; arithmetic and modification methods return new values.
- **Civil date vs exact instant.** `Date` is a civil date without time or timezone.
  `DateTime` stores the exact UTC instant (`chrono::DateTime<Utc>`) and the Jalali civil
  components in its `Zone` (IANA zone via `chrono-tz` or fixed offset).
- **Spec driven.** All three language packages pass the same `spec/conformance/v1/`
  vectors, Tehran DST checks and full-range round-trip test.
- **Laravel Rust idiomatic integration.** `#[derive(Section)]` config, a singleton
  `Service`, `spatie-package-tools` provider registration, MiniJinja filters,
  `ValidationRule` implementations and `laravel::embed!` translations.

## Features

- Conversion between Jalali, Gregorian and JDN for Jalali years `-61..3177`.
- Leap years, month lengths, Nowruz Gregorian date, weekdays, day of year and week of year.
- Immutable `Date` and `DateTime` with `Clamp`/`Overflow` month and year arithmetic.
- Signed differences (`diff_in_days`, `diff_in_months`, `diff_in_years`, `diff`) and
  `Period`.
- Comparisons and ranges (`equal`, `before`, `after`, `is_between`, `min`, `max`, `clamp`).
- Timezone-aware `DateTime` with DST gap/overlap handling and default `Asia/Tehran`.
- ICU-style formatter and strict/flexible parser with Persian/Arabic digit normalization,
  quoted literals, localized month/weekday names and timezone offsets.
- Locales `fa-IR`, `fa-AF` (Afghan month names) and `en`; digit styles `latin`,
  `persian`, `arabic`.
- Laravel Rust integration: `Config` (`JALALI_LOCALE`, `JALALI_DIGITS`), `Service`,
  MiniJinja filters `jdate`, `jdateJalali`, `jdateFa`; validation rules `JalaliDate`,
  `JalaliDateTime`, `JalaliFormat`; embedded English/Persian validation messages.
- Jiff interoperability: `Date::from_civil` / `to_civil`,
  `DateTime::from_jiff_timestamp` / `to_jiff_timestamp`.

## Requirements

- Rust 1.99 or newer (edition 2024).
- `laravel-rust >=0.7.0, <1.0` with the `minijinja` feature (declared by this crate).
- `spatie-laravel-package-tools >=0.1.11, <1.0`, `chrono`, `chrono-tz` (declared by this
  crate).

## Sibling packages

| Language | Repository | Package |
|---|---|---|
| PHP / Laravel PHP | `fallahalireza/laravel-php-jalali` | `fallahalireza/laravel-php-jalali` |
| Go / Laravel Go | `fallahalireza/laravel-go-jalali` | `github.com/fallahalireza/laravel-go-jalali` |
| Rust / Laravel Rust | `fallahalireza/laravel-rust-jalali` | crate `laravel-rust-jalali` |

Next: [Installation and setup](installation-and-setup.md).

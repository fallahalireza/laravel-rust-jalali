# laravel-rust-jalali

Jalali (Solar Hijri) calendar package for [Laravel Rust](https://laravel.com/rust).

<p dir="rtl"><a href="README.fa.md">مستندات فارسی</a></p>

- **Laravel Rust package:** `Config` section (`JALALI_LOCALE`, `JALALI_DIGITS`), singleton
  `Service`, MiniJinja filters (`jdate`, `jdateJalali`, `jdateFa`), validation rules
  (`JalaliDate`, `JalaliDateTime`, `JalaliFormat`) and embedded `en`/`fa` translations.
- **Framework-independent core:** conversion, arithmetic, formatting, parsing and
  timezone-aware `DateTime` for Jalali years `-61` through `3177` (3,239 years, 1,183,020
  days, Borkowski algorithm).
- **Jiff interoperability:** conversions with `laravel::time::civil::Date` and
  `laravel::time::Timestamp`.
- **Spec driven:** passes every vector in the shared `spec/conformance/v1/` suite (15,193
  vectors), the Tehran DST checks and the full 1,183,020-day round-trip; verified against
  `jalaali-js` for all 3,239 years and day-by-day against `morilog/jalali` and
  `hekmatinasser/verta` for 166,550 days with 0 mismatches.

Requires Rust 1.99+ and Laravel Rust `laravel-rust >=0.7.0, <1.0`.

## Installation

```toml
[dependencies]
laravel-rust-jalali = "0.1"
```

Register the package in the application configuration:

```rust
use laravel_rust_jalali::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

### Configuration

```ini
JALALI_LOCALE=fa-IR    # fa-IR | fa-AF | en
JALALI_DIGITS=latin    # latin | persian | arabic
```

Settings are read from the environment by the `Config` section and can be overridden in
the application:

```rust
use laravel_rust_jalali::Config;

Application::configure()
    .with_config(|config, _| {
        let jalali = config.section_mut::<Config>();
        jalali.locale = "fa-IR".to_string();
        jalali.digits = "persian".to_string();
    });
```

## Usage

### Service

```rust
use laravel::container::Inject;
use laravel_rust_jalali::{Date, Service};

async fn show(service: Inject<Service>) -> String {
    let date = Date::new(1403, 1, 1).expect("valid date");

    service.format_date(date, "yyyy/MM/dd").unwrap_or_default()
}
```

`Service` exposes:

- `format_date(Date, pattern)` — formats with the configured locale and digits.
- `format_datetime(&DateTime, pattern)` — formats a date-time.
- `format_datetime_with(&DateTime, pattern, Locale, Digits)` — explicit locale/digits.
- `locale()` and `digits()` — the resolved settings.

Core types can be used without a Laravel application:

```rust
use laravel_rust_jalali::{Date, MonthOverflow};

let date = Date::new(1403, 1, 1).unwrap();
assert_eq!(date.to_string(), "1403-01-01");
assert_eq!(date.to_date_string(), "2024-03-20");

let next = date.add_months(1, MonthOverflow::Clamp).unwrap();
assert_eq!(next.to_string(), "1403-02-01");
```

### MiniJinja filters

- `{{ "2024-03-20"|jdate }}` → `1403/01/01` (ISO Gregorian dates/timestamps from models,
  converted to Jalali; optional pattern argument).
- `{{ "1403-01-01"|jdateJalali }}` → formats a Jalali string.
- `{{ "2024-03-20"|jdateFa }}` → always formats with `fa-IR` and Persian digits.

### Validation rules

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_jalali::{JalaliDate, JalaliDateTime, JalaliFormat};

let rules = Rules::new()
    .field("starts_on", [Rule::custom(JalaliDate)])
    .field("starts_at", [Rule::custom(JalaliDateTime)])
    .field("formatted", [Rule::custom(JalaliFormat::new("yyyy/MM/dd"))]);
```

Messages are translated through the package's embedded `lang/en.json` and `lang/fa.json`.

### Jiff interoperability

```rust
use laravel::time::{Timestamp, civil};
use laravel_rust_jalali::{Date, DateTime};

let civil_date = civil::Date::new(2024, 3, 20).unwrap();
let jalali = Date::from_civil(civil_date).unwrap(); // 1403-01-01
let back = jalali.to_civil().unwrap();

let timestamp = Timestamp::from_second(1_710_880_200).unwrap();
let date_time = DateTime::from_jiff_timestamp(timestamp, None).unwrap();
let timestamp = date_time.to_jiff_timestamp().unwrap();
```

## Documentation

- [فارسی](README.fa.md)
- [Documentation index](docs/_index.md)
- [Introduction](docs/introduction.md)
- [Installation and setup](docs/installation-and-setup.md)
- [Usage](docs/usage.md)
- [Laravel integration](docs/laravel-integration.md)
- [Formatting and parsing](docs/formatting-and-parsing.md)
- [Arithmetic and timezones](docs/arithmetic-and-timezones.md)
- [Correctness](docs/correctness.md)
- [Benchmarks](docs/benchmarks.md)
- [API reference](docs/api-reference.md)
- [Testing](docs/testing.md)
- [Releasing](docs/releasing.md)
- [Specification](spec/SPEC.md)

## Testing

```sh
cargo fmt --check
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
cargo run --release --example benchmark
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md).

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md).

## Security

Please see [SECURITY](SECURITY.md).

## License

MIT © Alireza Fallah

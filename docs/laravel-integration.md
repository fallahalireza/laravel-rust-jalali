# Laravel integration

The crate implements a native Laravel Rust package through
`laravel-rust` and `spatie-laravel-package-tools`. Register `service_provider()` in the
application:

```rust
use laravel_rust_jalali::service_provider;

Application::configure()
    .with_providers(|providers| {
        providers.add(service_provider());
    });
```

## Configuration

`Config` is a Laravel Rust config section:

```rust
use laravel::config::Section;

#[derive(Clone, Debug, Section)]
pub struct Config {
    #[env("JALALI_LOCALE", default = "fa-IR")]
    pub locale: String,
    #[env("JALALI_DIGITS", default = "latin")]
    pub digits: String,
}
```

| Environment variable | Default | Allowed values |
|---|---|---|
| `JALALI_LOCALE` | `fa-IR` | `fa-IR`, `fa-AF`, `en` (aliases such as `fa`/`fa_IR` accepted) |
| `JALALI_DIGITS` | `latin` | `latin`, `persian`, `arabic` |

Override discovered values through application configuration:

```rust
use laravel_rust_jalali::Config;

Application::configure()
    .with_config(|config, _| {
        let jalali = config.section_mut::<Config>();
        jalali.locale = "fa-IR".to_string();
        jalali.digits = "persian".to_string();
    });
```

`Service::from_config` validates the locale and digit style and returns an error for
unknown values; the singleton binding maps that error into a Laravel error. The view
filters are built from the resolved configuration at application boot and fall back to the
service defaults if configuration is invalid, so template rendering never panics.

## Service

`Service` is registered as a singleton. Resolve it through the container:

```rust
use laravel::container::Inject;
use laravel_rust_jalali::{Date, Service};

async fn show(service: Inject<Service>) -> String {
    let date = Date::new(1403, 1, 1).expect("valid date");

    match service.format_date(date, "yyyy/MM/dd") {
        Ok(value) => value,
        Err(error) => format!("error: {error}"),
    }
}
```

Service API:

| Method | Description |
|---|---|
| `Service::from_config(&Config) -> Result<Service>` | Build and validate a service |
| `Service::default()` | `fa-IR` and Latin digits |
| `locale() -> Locale` | Configured locale |
| `digits() -> Digits` | Configured digit style |
| `format_date(Date, pattern) -> Result<String>` | Format a Jalali date with configured locale and digits |
| `format_datetime(&DateTime, pattern) -> Result<String>` | Format a date-time |
| `format_datetime_with(&DateTime, pattern, Locale, Digits) -> Result<String>` | Format with explicit locale and digits |

`Service` is `Clone`, `Copy`, `Debug` and `Default`.

## MiniJinja filters

The provider registers three filters on the MiniJinja environment:

```jinja
{{ post.published_on|jdate }}
{{ post.published_on|jdate("yyyy-MM-dd") }}

{{ "2024-03-20"|jdateFa("yyyy/MM/dd") }}

{{ event.starts_on|jdateJalali }}
{{ event.starts_at|jdateJalali("yyyy/MM/dd HH:mm") }}
```

### `jdate`

- Converts a **Gregorian** ISO civil date (`YYYY-MM-DD`) or ISO timestamp string to Jalali
  and formats it using the configured locale and digits.
- Default patterns: `yyyy/MM/dd` for civil dates, `yyyy/MM/dd HH:mm` for timestamps.
- Optional second argument: pattern string.
- `none` or empty input renders as an empty string. Unparseable values return a MiniJinja
  invalid-operation error.

### `jdateFa`

- Same input handling as `jdate`, but always formats with `fa-IR` and Persian digits.
- Default pattern: `yyyy/MM/dd` for dates (pass a pattern explicitly for date-times).

### `jdateJalali`

- Parses **Jalali** input (not Gregorian): strings containing `:` are parsed as flexible
  Jalali date-times, otherwise as flexible Jalali dates.
- Formats with the configured locale and digits.
- Default patterns: `yyyy/MM/dd` for dates, `yyyy/MM/dd HH:mm` for date-times.
- `none` or empty input renders as an empty string.

## Validation rules

The crate implements `laravel::validation::ValidationRule` for three rules:

| Rule | Constructor | Accepts | Error message key |
|---|---|---|---|
| `JalaliDate` | unit struct | Flexible Jalali date (`YYYY-MM-DD`, `YYYY/MM/DD`, `YYYY.MM.DD`, Persian/Arabic digits accepted) | `The :attribute field must be a valid Jalali date.` |
| `JalaliDateTime` | unit struct | Flexible Jalali date-time | `The :attribute field must be a valid Jalali datetime.` |
| `JalaliFormat` | `JalaliFormat::new(pattern)` and `.locale(code)` | Date matching a strict pattern; default locale `fa-IR` | `The :attribute field does not match the Jalali date format.` |

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_jalali::{JalaliDate, JalaliDateTime, JalaliFormat};

let rules = Rules::new()
    .field("starts_on", [Rule::custom(JalaliDate)])
    .field("starts_at", [Rule::custom(JalaliDateTime)])
    .field("formatted", [Rule::custom(JalaliFormat::new("yyyy/MM/dd"))]);
```

Non-string or missing values fail the rules with the corresponding message.

## Translations

The provider embeds `lang/en.json` and `lang/fa.json`:

```rust
app.translations(laravel::embed!("lang"));
```

Both files map the three English message keys above to English or Persian translations
(`مقدار :attribute باید یک تاریخ شمسی معتبر باشد.`, etc.), so Laravel's translator can
localize validation errors.

## Jiff interoperability

Laravel Rust re-exports Jiff types through `laravel::time`:

```rust
use laravel::time::{Timestamp, civil};
use laravel_rust_jalali::{Date, DateTime, Zone};

let civil_date = civil::Date::new(2024, 3, 20).expect("valid civil date");
let jalali = Date::from_civil(civil_date)?; // 1403-01-01
let back = jalali.to_civil()?;              // 2024-03-20

let timestamp = Timestamp::from_second(1_710_880_200).expect("valid timestamp");
let dt = DateTime::from_jiff_timestamp(timestamp, None)?; // None = Asia/Tehran
let timestamp = dt.to_jiff_timestamp()?;

let dt = DateTime::from_jiff_timestamp(timestamp, Some(Zone::parse("UTC")?))?;
```

`Date::from_civil` / `to_civil` convert civil dates; `DateTime::from_jiff_timestamp`
accepts an optional zone (Jiff timestamps are exact instants, so the zone only affects
display components) and `to_jiff_timestamp` returns the exact instant.

## Provider lifecycle

`service_provider()` returns a `spatie_package_tools::Package<Config>` configured with:

1. Name `"jalali"` and config discovery for the crate's `Config` section.
2. A singleton binding for `Service`, built from the final `Config` in the application
   container and mapped to a Laravel error on invalid values.
3. MiniJinja filters `jdate`, `jdateFa` and `jdateJalali`.
4. Embedded translations from `lang/`.

The same instantiation pattern is used by the package's tests with
`laravel::testing::prelude::*` and `#[laravel::test]`.

# API reference

The crate name is `laravel-rust-jalali`; the library crate is `laravel_rust_jalali`.
Public items are re-exported at the crate root unless noted.

## Crate root exports

```rust
pub use config::Config;
pub use date::Date;
pub use datetime::{DateTime, Zone};
pub use error::{Error, Result};
pub use locale::{Locale, get_locale};
pub use package::service_provider;
pub use service::Service;
pub use types::{Digits, Gregorian, MonthOverflow, Period, Weekday};
pub use validation::{JalaliDate, JalaliDateTime, JalaliFormat};
```

Public modules: `calendar`, `error`, `format`, `types`.

## `Date`

`#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]`; implements
`Display` and `FromStr`.

| Group | Methods |
|---|---|
| Construction | `new(year, month, day) -> Result<Self>`, `from_jdn(jdn) -> Result<Self>`, `from_gregorian(y, m, d) -> Result<Self>`, `from_gregorian_date(Gregorian) -> Result<Self>`, `parse(input) -> Result<Self>`, `parse_format(input, pattern, locale_code) -> Result<Self>`, `from_civil(laravel::time::civil::Date) -> Result<Self>` |
| Accessors | `year()`, `month()`, `day()`, `jdn()`, `to_gregorian()`, `to_date_string()`, `to_civil() -> Result<civil::Date>` |
| Calendar info | `weekday()`, `day_of_year()`, `week_of_year(week_start)`, `days_in_month()`, `days_in_year()`, `is_leap_year()`, `is_first_day_of_month()`, `is_last_day_of_month()` |
| Arithmetic | `add_days(i64)`, `sub_days(i64)`, `add_weeks(i32)`, `sub_weeks(i32)`, `add_months(i32, MonthOverflow)`, `sub_months(i32, MonthOverflow)`, `add_years(i32, MonthOverflow)`, `sub_years(i32, MonthOverflow)` — all return `Result<Self>` |
| Boundaries | `start_of_week(Weekday)`, `end_of_week(Weekday)`, `start_of_month()`, `end_of_month()`, `start_of_year()`, `end_of_year()` |
| Comparison | `compare(other)`, `equal(other)`, `before(other)`, `before_or_equal(other)`, `after(other)`, `after_or_equal(other)`, `is_between(start, end, inclusive)`, `min(other)`, `max(other)`, `clamp(min, max) -> Result<Self>` |
| Differences | `diff_in_days(other) -> i64`, `diff_in_months(other) -> i32`, `diff_in_years(other) -> i32`, `diff(other) -> Result<Period>` |
| Formatting | `format(pattern, locale_code, digits) -> Result<String>`, `to_persian_string(Option<pattern>) -> Result<String>` |
| Strings | `to_string()` (`Display`) → Jalali `YYYY-MM-DD`; `FromStr` parses flexible Jalali input |

## `DateTime` and `Zone`

`DateTime` is `Debug + Clone`; `PartialEq`/`Eq` compare exact instants; implements
`Display` and `FromStr`.

| Group | Methods |
|---|---|
| Construction | `new(year, month, day, hour, minute, second, nanosecond, Option<Zone>)`, `from_date(Date, h, m, s, ns, Option<Zone>)`, `from_instant(chrono::DateTime<Utc>, Option<Zone>)`, `from_unix(seconds, Option<Zone>)`, `now(Option<Zone>)`, `parse(input, Option<Zone>)`, `parse_format(input, pattern, locale_code, Option<Zone>)`, `from_jiff_timestamp(Timestamp, Option<Zone>)` — all return `Result<Self>` |
| Accessors | `date()`, `hour()`, `minute()`, `second()`, `nanosecond()`, `zone()`, `instant() -> chrono::DateTime<Utc>`, `unix()`, `offset_seconds()` |
| Modification | `with_zone(Zone)`, `with_date(Date)`, `with_time(h, m, s, ns)` — `Result<Self>` |
| Boundaries | `start_of_day()`, `end_of_day()`, `start_of_hour()`, `end_of_hour()`, `start_of_week(Weekday)`, `end_of_week(Weekday)`, `start_of_month()`, `end_of_month()`, `start_of_year()`, `end_of_year()` |
| Arithmetic | `add_days(i64)`, `sub_days(i64)`, `add_weeks(i32)`, `sub_weeks(i32)`, `add_months(i32, MonthOverflow)`, `sub_months(...)`, `add_years(i32, MonthOverflow)`, `sub_years(...)`, `add_hours(i64)`, `sub_hours(i64)`, `add_minutes(i64)`, `sub_minutes(i64)`, `add_seconds(i64)`, `sub_seconds(i64)` |
| Comparison | `compare(&other)`, `equal(&other)`, `before(&other)`, `before_or_equal(&other)`, `after(&other)`, `after_or_equal(&other)`, `is_between(&start, &end, inclusive)`, `min(other)`, `max(other)` |
| Differences | `diff_in_seconds(&other) -> i64`, `diff_in_minutes(&other) -> i64`, `diff_in_hours(&other) -> i64`, `diff_in_days(&other) -> i64`, `diff_in_calendar_days(&other) -> i64` |
| Formatting | `format(pattern, locale_code, digits)`, `to_persian_string(Option<pattern>)`, `to_jalali_string()` (canonical ISO-like Jalali string), `to_gregorian_iso8601()`, `to_jiff_timestamp() -> Result<Timestamp>` |

`DateTime` also implements `Display` (canonical Jalali string) and `FromStr` (flexible
parse with default zone).

`Zone`:

```rust
pub enum Zone {
    Named(chrono_tz::Tz),
    Fixed(chrono::FixedOffset),
}

impl Zone {
    pub fn default_tehran() -> Self;
    pub fn parse(name: &str) -> Result<Self>; // IANA name, "UTC"/"Z", or offset "+03:30"
    pub fn name(self) -> String;
}
```

`Zone` implements `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and `Display`.

## Calendar math (`laravel_rust_jalali::calendar`)

```rust
pub const MIN_YEAR: i32 = -61;
pub const MAX_YEAR: i32 = 3177;

pub fn is_supported_year(year: i32) -> bool
pub fn is_leap_year(year: i32) -> Result<bool>
pub fn days_in_year(year: i32) -> Result<i32>
pub fn days_in_month(year: i32, month: i32) -> Result<i32>
pub fn is_valid_date(year: i32, month: i32, day: i32) -> bool
pub fn gregorian_to_jdn(gy: i32, gm: i32, gd: i32) -> i64
pub fn jdn_to_gregorian(jdn: i64) -> Gregorian
pub fn nowruz_gregorian(year: i32) -> Result<Gregorian>
pub fn jalali_to_jdn(year: i32, month: i32, day: i32) -> Result<i64>
pub fn jdn_to_jalali(jdn: i64) -> Result<(i32, i32, i32)>
pub fn weekday_from_jdn(jdn: i64) -> Weekday
pub fn day_of_year(year: i32, month: i32, day: i32) -> Result<i32>
pub fn week_of_year(year: i32, month: i32, day: i32, week_start: Weekday) -> Result<i32>
pub fn shift_month(year: i32, month: i32, months: i32) -> (i32, i32)
```

## Formatting (`laravel_rust_jalali::format`)

```rust
pub fn format_date(date: &Date, pattern: &str, locale_code: &str, digits: Digits) -> Result<String>
pub fn format_datetime(dt: &DateTime, pattern: &str, locale_code: &str, digits: Digits) -> Result<String>
```

Date-specific helpers on `Date`/`DateTime` call these functions. Token and parsing rules
are documented in the specification and in
[Formatting and parsing](formatting-and-parsing.md).

## Locales

```rust
pub fn get_locale(code: &str) -> Result<Locale>

pub struct Locale(/* private */);
impl Locale {
    pub fn code(self) -> &'static str;
    pub fn label(self) -> &'static str;
    pub fn direction(self) -> &'static str;
    pub fn is_rtl(self) -> bool;
    pub fn month_name(self, month: i32) -> Result<&'static str>;
    pub fn month_short_name(self, month: i32) -> Result<&'static str>;
    pub fn weekday_name(self, weekday: Weekday) -> &'static str;
    pub fn weekday_short_name(self, weekday: Weekday) -> &'static str;
    pub fn weekday_narrow_name(self, weekday: Weekday) -> &'static str;
    pub fn month_by_name(self, name: &str) -> Option<i32>;
    pub fn weekday_by_name(self, name: &str) -> Option<Weekday>;
    pub fn digits_style(self) -> Digits;
    pub fn am_marker(self) -> &'static str;
    pub fn pm_marker(self) -> &'static str;
    pub fn week_start(self) -> Weekday;
    pub fn first_weekday(self) -> Weekday;
}
```

`Locale` implements `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`.

## Types (`laravel_rust_jalali::types`, re-exported at root)

### `Weekday`

```rust
pub enum Weekday { Saturday, Sunday, Monday, Tuesday, Wednesday, Thursday, Friday }

impl Weekday {
    pub const ALL: [Weekday; 7];
    pub fn name(self) -> &'static str;
    pub fn from_name(name: &str) -> Result<Self>;
    pub fn iso_number(self) -> u8;
    pub fn from_iso_number(iso: u8) -> Result<Self>;
    pub fn plus(self, days: i32) -> Self;
    pub fn is_weekend(self) -> bool;
}
```

### `MonthOverflow`

```rust
pub enum MonthOverflow { Clamp, Overflow }
impl MonthOverflow {
    pub fn parse(value: &str) -> Result<Self>;
}
```

### `Digits`

```rust
pub enum Digits { Latin, Persian, Arabic }
impl Digits {
    pub fn parse(value: &str) -> Result<Self>;
}
```

### `Period`

```rust
pub struct Period {
    pub years: i32,
    pub months: i32,
    pub days: i32,
}
impl Period {
    pub fn new(years: i32, months: i32, days: i32) -> Self;
    pub fn is_zero(self) -> bool;
    pub fn negate(self) -> Self;
}
```

Implements `Display` as `"{years}y {months}m {days}d"`.

### `Gregorian`

Public fields `year: i32`, `month: u8`, `day: u8`; implements `Display` and `FromStr`.

```rust
impl Gregorian {
    pub fn new(year: i32, month: i32, day: i32) -> Result<Self>;
    pub fn is_leap_year(year: i32) -> bool;
    pub fn days_in_month(year: i32, month: i32) -> u8;
    pub fn to_jdn(self) -> i64;
    pub fn to_jalali(self) -> Result<Date>;
}
```

## Laravel Rust integration

```rust
pub struct Config {
    pub locale: String, // env JALALI_LOCALE, default "fa-IR"
    pub digits: String, // env JALALI_DIGITS, default "latin"
}

pub fn service_provider() -> spatie_package_tools::Package<Config>

pub struct Service { /* private */ }
impl Service {
    pub fn from_config(config: &Config) -> Result<Self>;
    pub fn locale(&self) -> Locale;
    pub fn digits(&self) -> Digits;
    pub fn format_date(&self, date: Date, pattern: &str) -> Result<String>;
    pub fn format_datetime(&self, date_time: &DateTime, pattern: &str) -> Result<String>;
    pub fn format_datetime_with(&self, date_time: &DateTime, pattern: &str, locale: Locale, digits: Digits) -> Result<String>;
}
```

`Service` is `Clone`, `Copy`, `Debug`, `Default`.

Validation rules (implement `laravel::validation::ValidationRule`):

```rust
pub struct JalaliDate;        // Debug, Clone, Copy, Default
pub struct JalaliDateTime;    // Debug, Clone, Copy, Default
pub struct JalaliFormat { /* private */ } // Debug, Clone, Default
impl JalaliFormat {
    pub fn new(pattern: impl Into<String>) -> Self;
    pub fn locale(self, locale: impl Into<String>) -> Self;
}
```

MiniJinja filters registered by the provider: `jdate`, `jdateFa`, `jdateJalali`.

## Jiff interoperability (inherent methods)

```rust
impl Date {
    pub fn from_civil(value: laravel::time::civil::Date) -> Result<Self>;
    pub fn to_civil(self) -> Result<laravel::time::civil::Date>;
}

impl DateTime {
    pub fn from_jiff_timestamp(timestamp: laravel::time::Timestamp, zone: Option<Zone>) -> Result<Self>;
    pub fn to_jiff_timestamp(&self) -> Result<laravel::time::Timestamp>;
}
```

## Errors

```rust
pub enum Error {
    InvalidDate(String),
    UnsupportedYear(i32),
    Parse { input: String, pattern: Option<String>, reason: String },
    InvalidPattern { pattern: String, reason: String },
    InvalidLocale(String),
}

pub type Result<T> = std::result::Result<T, Error>;
```

`Error` implements `Debug`, `Clone`, `PartialEq`, `Eq`, `Display` and `std::error::Error`.

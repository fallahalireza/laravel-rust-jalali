# Usage

Import core types from the crate root:

```rust
use laravel_rust_jalali::{
    Date, DateTime, Digits, Error, Gregorian, MonthOverflow, Period, Result, Weekday, Zone,
};
```

All operations return `Result<T>` when they can fail (invalid components, unsupported
years, invalid patterns, unknown locales, invalid zones).

## Creating dates

```rust
let date = Date::new(1403, 1, 1)?;                         // validates components
let date = Date::from_jdn(2460390)?;                       // Julian Day Number
let date = Date::from_gregorian(2024, 3, 20)?;             // Gregorian Y/M/D
let gregorian = Gregorian::new(2024, 3, 20)?;
let date = Date::from_gregorian_date(gregorian)?;
let date = Date::parse("1403/01/01")?;                     // flexible: - / .
let date = Date::parse("۱۴۰۳/۰۱/۰۱")?;                     // Persian digits accepted
let date: Date = "1403-01-01".parse()?;                    // FromStr
let date = Date::parse_format("1403/01/01", "yyyy/MM/dd", "fa-IR")?;
let date = Date::parse_format("چهارشنبه ۱ فروردین ۱۴۰۳", "EEEE d MMMM yyyy", "fa-IR")?;
```

`Date` is `Copy` and immutable. Invalid components return `Error::InvalidDate`;
out-of-range years return `Error::UnsupportedYear(year)`.

## Converting and serialising

```rust
let date = Date::new(1403, 1, 1)?;

date.year();                    // 1403
date.month();                   // 1
date.day();                     // 1
date.to_string();               // "1403-01-01" (canonical Jalali string)
date.to_date_string();          // "2024-03-20" (Gregorian YYYY-MM-DD)
date.to_gregorian();            // Gregorian { year: 2024, month: 3, day: 20 }
date.to_gregorian().to_string();// "2024-03-20"
date.jdn();                     // 2460390

let g = Gregorian::new(2024, 3, 20)?;
g.to_jalali()?;                 // Date(1403, 1, 1)
g.to_jdn();                     // 2460390
g.to_string();                  // "2024-03-20"
gregorian.to_jalali()?;
```

`Gregorian` fields are `pub year: i32`, `pub month: u8`, `pub day: u8`; it implements
`Display` and `FromStr` (`"2024-03-20".parse::<Gregorian>()?`).

## Calendar information

```rust
let date = Date::new(1403, 1, 1)?;

date.is_leap_year();          // true
date.days_in_month();         // 31
date.days_in_year();          // 366
date.is_first_day_of_month(); // true
date.is_last_day_of_month();  // false
date.weekday();               // Weekday::Wednesday
date.day_of_year();           // 1
date.week_of_year(Weekday::Saturday); // 1 (week 1 contains 1 Farvardin)
```

Calendar module functions:

```rust
use laravel_rust_jalali::calendar;

calendar::MIN_YEAR; // -61
calendar::MAX_YEAR; // 3177
calendar::is_supported_year(1403);      // true
calendar::is_leap_year(1403)?;          // true
calendar::days_in_year(1403)?;          // 366
calendar::days_in_month(1403, 12)?;     // 30
calendar::is_valid_date(1404, 12, 30);  // false
calendar::nowruz_gregorian(1403)?;      // Gregorian(2024-03-20)
calendar::jalali_to_jdn(1403, 1, 1)?;   // 2460390
calendar::jdn_to_jalali(2460390)?;      // (1403, 1, 1)
calendar::weekday_from_jdn(2460390);    // Weekday::Wednesday
calendar::day_of_year(1403, 1, 1)?;     // 1
calendar::week_of_year(1403, 1, 1, Weekday::Saturday)?; // 1
calendar::shift_month(1403, 12, 2);     // (1404, 2)
```

## Arithmetic

Every method returns a new `Date` inside `Result` (the result could leave the supported
range).

```rust
let date = Date::new(1403, 1, 1)?;

date.add_days(100)?;                       // 1403-04-08
date.sub_days(1)?;                         // 1402-12-29
date.add_weeks(2)?;                        // 1403-01-15
date.sub_weeks(1)?;                        // 1402-12-23

let base = Date::new(1403, 6, 31)?;
base.add_months(1, MonthOverflow::Clamp)?;    // 1403-07-30
base.add_months(1, MonthOverflow::Overflow)?; // 1403-08-01
base.sub_months(1, MonthOverflow::Clamp)?;

let year = Date::new(1403, 12, 30)?;
year.add_years(1, MonthOverflow::Clamp)?;     // 1404-12-29

date.start_of_week(Weekday::Saturday)?;    // 1402-12-26
date.end_of_week(Weekday::Saturday)?;      // 1403-01-03
date.start_of_month();                     // 1403-01-01
date.end_of_month()?;                      // 1403-01-31
date.start_of_year();                      // 1403-01-01
date.end_of_year()?;                       // 1403-12-30
```

`MonthOverflow::parse("clamp")` and `MonthOverflow::parse("overflow")` accept string
aliases (including `no-overflow`/`no_overflow`).

## Comparisons and differences

Dates are ordered by `(year, month, day)`.

```rust
let a = Date::new(1403, 1, 1)?;
let b = Date::new(1403, 1, 11)?;

a.compare(b);                  // -1
a.equal(a);                    // true
a.before(b);                   // true
a.before_or_equal(a);          // true
a.after(b);                    // false
a.after_or_equal(b);           // false
a.is_between(a, b, true);      // true
a.min(b);                      // a
a.max(b);                      // b
a.clamp(b, Date::new(1404, 1, 1)?)?; // b

a.diff_in_days(b);             // 10 (i64; signed, positive when b is later)
b.diff_in_days(a);             // -10
a.diff_in_months(Date::new(1403, 2, 1)?); // 1 (i32)
a.diff_in_years(Date::new(1404, 1, 1)?);  // 1 (i32)
let period = a.diff(b)?;       // Period { years: 0, months: 0, days: 10 }
period.to_string();            // "0y 0m 10d"
```

`Period` has public fields `years`, `months`, `days` and methods `new(years, months, days)`,
`is_zero()` and `negate()`.

## Date-times and timezones

```rust
let dt = DateTime::new(1403, 1, 1, 12, 30, 45, 123456000, None)?; // None = Asia/Tehran
let dt = DateTime::from_date(Date::new(1403, 1, 1)?, 12, 30, 0, 0, None)?;
let dt = DateTime::from_unix(1_710_880_200, None)?;
let dt = DateTime::now(None)?;
let dt = DateTime::parse("1403-01-01 12:30", None)?;
let dt = DateTime::parse_format("1403/01/01 12:30", "yyyy/MM/dd HH:mm", "fa-IR", None)?;
let dt = DateTime::from_instant(chrono::Utc::now(), Some(Zone::parse("UTC")?))?;

dt.date();                    // Date(1403, 1, 1)
dt.hour(); dt.minute(); dt.second(); dt.nanosecond();
dt.zone();                    // Zone
dt.unix();                    // i64
dt.offset_seconds();          // 12600 (+03:30)
dt.instant();                 // chrono::DateTime<chrono::Utc>
dt.to_jalali_string();        // "1403-01-01T12:30:45.123456+03:30"
dt.to_gregorian_iso8601();    // "2024-03-20T12:30:45+03:30"
```

Zones:

```rust
let tehran = Zone::parse("Asia/Tehran")?; // empty or "Asia/Tehran" -> default
let utc = Zone::parse("UTC")?;
let offset = Zone::parse("+03:30")?;      // fixed offset
let default = Zone::default_tehran();
tehran.name();                            // "Asia/Tehran"
```

`Zone` has two public variants: `Zone::Named(chrono_tz::Tz)` and
`Zone::Fixed(chrono::FixedOffset)`. Add `chrono`/`chrono-tz` to your crate only if you
need to construct named variants directly; `Zone::parse` works without them.

Modification and boundary methods:

```rust
dt.with_zone(utc)?;
dt.with_date(Date::new(1403, 2, 1)?)?;
dt.with_time(8, 0, 0, 0)?;
dt.start_of_day()?; dt.end_of_day()?;
dt.start_of_hour()?; dt.end_of_hour()?;
dt.start_of_week(Weekday::Saturday)?; dt.end_of_week(Weekday::Saturday)?;
dt.start_of_month()?; dt.end_of_month()?;
dt.start_of_year()?; dt.end_of_year()?;
dt.add_days(1)?; dt.sub_days(1)?;
dt.add_weeks(1)?; dt.sub_weeks(1)?;
dt.add_months(1, MonthOverflow::Clamp)?; dt.sub_months(1, MonthOverflow::Clamp)?;
dt.add_years(1, MonthOverflow::Clamp)?; dt.sub_years(1, MonthOverflow::Clamp)?;
dt.add_hours(1)?; dt.sub_hours(1)?;
dt.add_minutes(1)?; dt.sub_minutes(1)?;
dt.add_seconds(1)?; dt.sub_seconds(1)?;
```

Timezone semantics:

- Wall-clock constructors (`DateTime::new`, `DateTime::from_date`, parsing, `with_date`,
  `with_time`, calendar arithmetic) interpret components in the supplied zone. DST gaps
  shift forward; ambiguous times resolve to the post-transition offset.
- Instant constructors (`from_instant`, `from_unix`, `now`) preserve the exact instant and
  display it in the target zone (default `Asia/Tehran`).
- `add_hours`, `add_minutes`, `add_seconds` add elapsed time; `add_days`, `add_weeks`,
  `add_months`, `add_years` preserve wall-clock time across DST changes.

```rust
let before_dst = DateTime::new(1400, 1, 1, 23, 30, 0, 0, None)?;
before_dst.add_hours(1)?.to_jalali_string(); // 1400-01-02T01:30:00+04:30
before_dst.add_days(1)?.to_jalali_string();  // 1400-01-02T23:30:00+04:30

let next_day = before_dst.add_days(1)?;
before_dst.diff_in_seconds(&next_day);       // 82_800 (23 elapsed hours)

let gap = DateTime::new(1400, 1, 2, 0, 30, 0, 0, None)?;
gap.hour();                                   // 1
gap.to_jalali_string();                       // 1400-01-02T01:30:00+04:30
```

Differences:

- `diff_in_seconds/minutes/hours/days` use elapsed time and truncate toward zero.
- `diff_in_calendar_days` compares civil dates (`self.date().diff_in_days(&other.date())`).
- Comparisons (`equal`, `before`, `after`, `is_between`, `min`, `max`) compare exact
  instants; `PartialEq` for `DateTime` compares instants only.

## Weekdays, digits and overflow helpers

```rust
Weekday::ALL;                          // all seven weekdays, Saturday first
Weekday::Wednesday.name();             // "Wednesday"
Weekday::from_name("Wednesday")?;      // Weekday::Wednesday
Weekday::Wednesday.iso_number();       // 3
Weekday::from_iso_number(3)?;          // Weekday::Wednesday
Weekday::Wednesday.plus(2);            // Weekday::Friday
Weekday::Friday.is_weekend();          // true

Digits::parse("persian")?;             // Digits::Persian
Digits::Arabic;
MonthOverflow::parse("clamp")?;        // MonthOverflow::Clamp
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
```

`Error` implements `std::fmt::Display` and `std::error::Error`. `laravel_rust_jalali::Result<T>`
is `std::result::Result<T, Error>`.

## Next steps

- [Laravel integration](laravel-integration.md)
- [Formatting and parsing](formatting-and-parsing.md)
- [Arithmetic and timezones](arithmetic-and-timezones.md)
- [API reference](api-reference.md)

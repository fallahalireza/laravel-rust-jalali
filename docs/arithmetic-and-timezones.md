# Arithmetic and timezones

All operations are immutable and return a new value (or `Result` when the result could
leave the supported range). The normative rules are in [`spec/SPEC.md`](../spec/SPEC.md).

## Months and years: `MonthOverflow`

`add_months`, `sub_months`, `add_years` and `sub_years` require an explicit mode:

| Mode | Behaviour | Example: `1403-06-31` + 1 month |
|---|---|---|
| `MonthOverflow::Clamp` | Clamp the day to the last day of the target month | `1403-07-30` |
| `MonthOverflow::Overflow` | Roll excess days into following months | `1403-08-01` |

```rust
use laravel_rust_jalali::{Date, MonthOverflow};

let base = Date::new(1403, 6, 31)?;

base.add_months(1, MonthOverflow::Clamp)?.to_string();    // "1403-07-30"
base.add_months(1, MonthOverflow::Overflow)?.to_string(); // "1403-08-01"
base.sub_months(1, MonthOverflow::Clamp)?;

let year = Date::new(1403, 12, 30)?;
year.add_years(1, MonthOverflow::Clamp)?.to_string();     // "1404-12-29"

MonthOverflow::parse("overflow")?;                         // MonthOverflow::Overflow
```

Algorithm for `add_months(n, mode)`:

1. Shift the month index with floor division to get the target `(year, month)`.
2. Compute `max_day = days_in_month(target_year, target_month)`.
3. If `day <= max_day`, the target day is `day`.
4. In `Clamp` mode, the target day is `max_day`.
5. In `Overflow` mode, the target is the last day of the target month plus
   `day - max_day` days, rolling into following months/years as needed.

`add_years(n, mode)` adds `n` to the year and applies the same clamp/overflow rule for
the month. Negative arguments subtract; `sub_months`/`sub_years` are explicit helpers. Any
result outside Jalali years `-61..3177` returns `Error::UnsupportedYear`.

## Days, weeks and boundaries

- `add_days(n)` / `sub_days(n)` use JDN arithmetic; `add_weeks(n)` is `add_days(7n)`.
- `start_of_week(week_start)` / `end_of_week(week_start)` are inclusive (start + 6 days).
  The default locale week start is Saturday; pass any `Weekday`.
- `start_of_month()` / `end_of_month()`, `start_of_year()` (1 Farvardin) and
  `end_of_year()` (last day of Esfand).
- On `DateTime`, start boundaries are `00:00:00.000000` and end boundaries are
  `23:59:59.999999` (microsecond precision) in the same zone.

```rust
use laravel_rust_jalali::{Date, DateTime, Weekday};

let date = Date::new(1403, 1, 1)?;
date.start_of_week(Weekday::Saturday)?.to_string(); // "1402-12-26"
date.end_of_week(Weekday::Saturday)?.to_string();   // "1403-01-03"
date.start_of_month().to_string();                  // "1403-01-01"
date.end_of_month()?.to_string();                   // "1403-01-31"
date.start_of_year().to_string();                   // "1403-01-01"
date.end_of_year()?.to_string();                    // "1403-12-30"

let dt = DateTime::new(1403, 1, 1, 15, 30, 0, 0, None)?;
dt.start_of_day()?.to_jalali_string();              // "1403-01-01T00:00:00+03:30"
```

## Differences and periods

`Date` differences are signed: positive when the argument is later, negative when earlier.

- `diff_in_days(other) -> i64` is `other.jdn() - self.jdn()`.
- `diff_in_months(other) -> i32`: for `other >= self`, the largest `n >= 0` such that
  `self.add_months(n, Clamp) <= other`; for `other < self`,
  `-other.diff_in_months(self)`.
- `diff_in_years(other) -> i32`: same definition using `add_years(n, Clamp)`.
- `diff(other) -> Result<Period>`:
  - if `other < self`, negate `other.diff(self)`;
  - `years = diff_in_years(other)`, `cursor = self.add_years(years, Clamp)`,
    `months = cursor.diff_in_months(other)`,
    `cursor = cursor.add_months(months, Clamp)`, `days = cursor.diff_in_days(other)`;
  - invariant: `self.add_years(years).add_months(months, Clamp).add_days(days) == other`;
  - non-zero components share the same sign.

```rust
use laravel_rust_jalali::Date;

let a = Date::new(1403, 1, 1)?;
let b = Date::new(1403, 1, 11)?;

a.diff_in_days(b);  // 10
b.diff_in_days(a);  // -10
a.diff_in_months(Date::new(1403, 2, 1)?); // 1
a.diff_in_years(Date::new(1404, 1, 1)?);  // 1

let period = a.diff(b)?; // Period { years: 0, months: 0, days: 10 }
period.to_string();      // "0y 0m 10d"
period.negate().to_string(); // "0y 0m -10d"
```

### DateTime differences

- `diff_in_seconds`, `diff_in_minutes`, `diff_in_hours`, `diff_in_days` use elapsed time
  (`other.unix() - self.unix()` and truncating division).
- `diff_in_calendar_days(&other)` compares civil dates
  (`self.date().diff_in_days(&other.date())`).

## Timezone model

`Date` is a civil date: it has no time and no timezone. `DateTime` stores both the exact
UTC instant (`chrono::DateTime<Utc>`) and the Jalali civil components in its `Zone`
(`Zone::Named(chrono_tz::Tz)` or `Zone::Fixed(chrono::FixedOffset)`). The default zone when
`None` is passed is `Asia/Tehran`.

```rust
use laravel_rust_jalali::Zone;

Zone::default_tehran();       // Asia/Tehran
Zone::parse("Asia/Tehran")?;  // same
Zone::parse("UTC")?;
Zone::parse("+03:30")?;       // fixed offset
Zone::parse("+0330")?;
Zone::parse("Z")?;            // UTC
```

### Wall-clock factories

`DateTime::new`, `DateTime::from_date`, parsing, `with_date`, `with_time` and calendar
arithmetic interpret local components in the supplied zone:

- **DST gap (non-existent local time):** shifts forward by the gap duration. In
  `Asia/Tehran`, `1400-01-02 00:30` becomes `01:30` at the jump from `+03:30` to `+04:30`.
- **DST overlap (ambiguous local time):** resolves to the offset in effect after the
  transition (the later UTC instant).

### Instant factories

`DateTime::from_instant` preserves the exact instant and displays it in the target zone
(default `Asia/Tehran`). `DateTime::from_unix` and `DateTime::now` are convenience wrappers
around it.

### Elapsed vs calendar arithmetic

- `add_hours`, `add_minutes`, `add_seconds` operate on the instant.
- `add_days`, `add_weeks`, `add_months`, `add_years` preserve wall-clock time, so a day
  across a DST transition can be 23 or 25 elapsed hours.

```rust
let before_dst = DateTime::new(1400, 1, 1, 23, 30, 0, 0, None)?;

before_dst.add_hours(1)?.to_jalali_string(); // "1400-01-02T01:30:00+04:30"
before_dst.add_days(1)?.to_jalali_string();  // "1400-01-02T23:30:00+04:30"

let next_day = before_dst.add_days(1)?;
before_dst.diff_in_seconds(&next_day);       // 82_800 (23 elapsed hours)

let gap = DateTime::new(1400, 1, 2, 0, 30, 0, 0, None)?;
gap.hour();                                   // 1
gap.to_jalali_string();                       // "1400-01-02T01:30:00+04:30"
```

Comparisons (`equal`, `before`, `after`, `is_between`, `min`, `max`) and `PartialEq`
compare exact instants; the same instant in different zones is equal.

Next: [Correctness](correctness.md).

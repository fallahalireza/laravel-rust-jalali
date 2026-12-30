# Jalali Core Specification — Version 1

This document is the normative specification of the Jalali core: a language-agnostic
Solar Hijri (Jalali) calendar engine. The PHP package is the reference implementation;
the Go module and the Rust crate are independent ports that all pass the shared
conformance vectors in `spec/conformance/v1/`.

## 1. Conformance

There are two conformance levels:

- **Level 1 (Core) — required:** calendar conversion, validation, arithmetic, formatting,
  parsing, serialization and error behaviour defined in this document, verified by every
  file in `spec/conformance/v1/`.
- **Level 2 (Extended) — optional:** localised long dates and Persian number-to-words,
  relative human-readable differences ("2 days ago"), and framework integrations
  (Laravel, Filament, …). Level 2 behaviour is language/ecosystem specific and is not part
  of the v1 conformance suite.

An implementation declares its conformance as `jalali-core/1`.

## 2. Supported range and calendar data

- Supported Jalali years: **-61 through 3177 inclusive** (`minYear = -61`, `maxYear = 3177`).
  Any operation that would produce or consume a year outside this range must fail with
  `UnsupportedYearException` (port: an `UnsupportedYear` error). Dates outside the range
  are never silently clamped.
- Leap years and Nowruz dates are defined by the **complete year table** in
  `spec/data/calendar.json`. Implementations may compute the table with Borkowski's
  algorithm and the break years below, but they **must** reproduce the table exactly.

```
BREAKS = [-61, 9, 38, 199, 426, 686, 756, 818, 1111, 1181, 1210, 1635,
          2060, 2097, 2192, 2262, 2324, 2394, 2456, 3178]
```

- Month lengths:
  - months 1–6: 31 days
  - months 7–11: 30 days
  - month 12: 30 days in a leap year, 29 days otherwise
- A date `(year, month, day)` is valid iff the year is supported, `1 <= month <= 12`
  and `1 <= day <= daysInMonth(year, month)`. Invalid dates fail with
  `InvalidDateException`.

### 2.1 Julian Day Number conversion

Let `intdiv(a, b)` be integer division truncating toward zero and `mod(a, b)` be the
remainder with the sign of `a` (as in C, PHP `%`, JavaScript `%`).

Gregorian → JDN:

```
d = intdiv((gy + intdiv(gm - 8, 6) + 100100) * 1461, 4)
  + intdiv(153 * mod(gm + 9, 12) + 2, 5)
  + gd - 34840408
jdn = d - intdiv(intdiv(gy + 100100 + intdiv(gm - 8, 6), 100) * 3, 4) + 752
```

JDN → Gregorian:

```
j = 4 * jdn + 139361631
j = j + intdiv(intdiv(4 * jdn + 183187720, 146097) * 3, 4) * 4 - 3908
i = intdiv(mod(j, 1461), 4) * 5 + 308
gd = intdiv(mod(i, 153), 5) + 1
gm = mod(intdiv(i, 153), 12) + 1
gy = intdiv(j, 1461) - 100100 + intdiv(8 - gm, 6)
```

Jalali → JDN (with `nowruz` computed by Borkowski as in `spec/data/calendar.json`):

```
jdn = gregorianToJdn(nowruzYear(jy), 3, nowruzMarch(jy))
    + (jm - 1) * 31
    - intdiv(jm, 7) * (jm - 7)
    + jd - 1
```

JDN → Jalali:

```
gy = gregorianYear(jdn)
jy = gy - 621
if jy > MAX_YEAR: jy = MAX_YEAR
if jy < MIN_YEAR: fail UnsupportedYear
r = jalCal(jy)
k = jdn - gregorianToJdn(r.gy, 3, r.march)
if k >= 0:
    if k >= daysInYear(jy): fail UnsupportedYear(jy + 1)
    if k <= 185:
        jm = 1 + intdiv(k, 31); jd = mod(k, 31) + 1; return
    k -= 186
else:
    jy -= 1
    if jy < MIN_YEAR: fail UnsupportedYear
    k += 179
    if r.leap == 1: k += 1
jm = 7 + intdiv(k, 30); jd = mod(k, 30) + 1
```

`jalCal(jy)` is the Borkowski algorithm (returning `leap`, `gy`, `march`) exactly as
implemented in the reference `SolarHijri` class; the year table is the normative result.

### 2.2 Weekday

Weekdays use the Persian week order, numbered 0–6:
`0 = Saturday, 1 = Sunday, 2 = Monday, 3 = Tuesday, 4 = Wednesday, 5 = Thursday, 6 = Friday`.

```
weekday(jdn) = ((mod(jdn, 7) + 7) mod 7 + 2) mod 7
```

ISO weekday numbers (Monday = 1 … Sunday = 7) are derived as
`iso = ((weekday + 5) mod 7) + 1`. Friday is the default weekend day.

### 2.3 Day of year and week of year

- `dayOfYear = jdn(date) - jdn(year, 1, 1) + 1` (1-based).
- `weekOfYear(date, weekStart = Saturday)`:
  `offset = (weekday(year-01-01) - weekStart + 7) mod 7`,
  `week = intdiv(dayOfYear - 1 + offset, 7) + 1`.
  Week 1 is the week containing 1 Farvardin; days of early Farvardin before the first
  `weekStart` also belong to week 1.

## 3. Values and semantics

### 3.1 Civil date

`JalaliDate` is an immutable civil date `(year, month, day)` with no time and no timezone.

### 3.2 Date-time and timezone

`JalaliDateTime` represents an exact instant together with its Jalali civil components in
a timezone (IANA zone or fixed offset):

- Wall-clock factories (`of`, wall `parse`, `fromFormat`, `withDate`, `withTime`, calendar
  arithmetic) interpret the given local components in the timezone.
  - **DST gap (non-existent local time):** shift forward by the gap duration
    (e.g. `00:30` becomes `01:30` in a `00:00 → 01:00` jump).
  - **DST overlap (ambiguous local time):** resolve to the offset in effect **after** the
    transition (the later occurrence, matching PHP `DateTimeImmutable`).
- Instant factories (`fromDateTime`, `fromInstant`, `fromTimestamp`, `now`) preserve the
  exact instant and convert display components into the target timezone. Adding elapsed
  hours/minutes/seconds uses the instant; adding days/weeks/months/years preserves the
  wall-clock time (so a day across a DST transition may be 23 or 25 elapsed hours).
- Comparisons (`equals`, `isBefore`, …) compare instants, not wall-clock strings.

### 3.3 Arithmetic

All arithmetic is immutable and returns a new value.

- `addDays(n)` / `subDays(n)`: JDN addition; `addWeeks(n) = addDays(7n)`.
- `addMonths(n, mode = Clamp)`:
  1. Compute the target `(year, month)` by shifting the month index with floor division.
  2. `maxDay = daysInMonth(targetYear, targetMonth)`.
  3. If `day <= maxDay`: the target day is `day`.
  4. **Clamp:** target day is `maxDay`.
  5. **Overflow:** target is the last day of the target month plus `day - maxDay` days
     (rolling into following months/years as needed).
- `addYears(n, mode = Clamp)`: add `n` to the year, then apply the same clamp/overflow
  rule for the month.
- `startOfWeek(firstDay = Saturday)`, `endOfWeek(firstDay)` (inclusive, start + 6 days),
  `startOfMonth`, `endOfMonth`, `startOfYear` (1 Farvardin), `endOfYear` (last day of
  Esfand). For `JalaliDateTime`, start boundaries use `00:00:00.000000` and end boundaries
  use `23:59:59.999999` with the same timezone.

### 3.4 Differences

- `diffInDays(other)` is **signed**: `jdn(other) - jdn(this)` (positive when `other` is
  later; negative when earlier).
- `diffInMonths(other)`: for `other` not before `this`, the largest `n >= 0` such that
  `this.addMonths(n, Clamp) <= other`. If `other < this`, the result is
  `-other.diffInMonths(this)`.
- `diffInYears(other)`: same definition with `addYears(n, Clamp)`.
- `diff(other)` returns a signed `Period(years, months, days)`:
  - If `other < this`, return `other.diff(this)` with all fields negated.
  - `years = this.diffInYears(other)`;
    `cursor = this.addYears(years, Clamp)`;
    `months = cursor.diffInMonths(other)`;
    `cursor = cursor.addMonths(months, Clamp)`;
    `days = cursor.diffInDays(other)`.
  - Invariant: `this.addYears(years).addMonths(months, Clamp).addDays(days) == other`.
  - All components of a period share the same sign (or are zero).
- `JalaliDateTime.diffInSeconds/Minutes/Hours/Days` are elapsed-time differences
  (`other.timestamp - this.timestamp`; minutes/hours/days use truncating division).
  `diffInCalendarDays(other)` is `this.date.diffInDays(other.date)`.

### 3.5 Comparison

Dates are ordered lexicographically by `(year, month, day)`. Date-times are ordered by
`(timestamp, microsecond)`. `min`, `max`, `clamp`, `equals`, `isBefore`,
`isBeforeOrEqual`, `isAfter`, `isAfterOrEqual`, `isBetween(start, end, inclusive = true)`
follow directly.

### 3.6 Canonical serialization

- `JalaliDate.toJalaliString()` / JSON / string form: `YYYY-MM-DD`, zero-padded month and
  day; years are zero-padded to 4 digits and negative years are prefixed with `-`
  (e.g. `1403-01-01`, `-0061-01-01`).
- `JalaliDate.toGregorian().toDateString()`: Gregorian `YYYY-MM-DD`.
- `JalaliDateTime.toJalaliString()` / JSON / string form:
  `YYYY-MM-DDTHH:MM:SS[.ffffff]±HH:MM`, where microseconds are included only when
  non-zero and the offset is the offset of the exact instant (`+00:00` for UTC, never `Z`).
- `JalaliDateTime.toGregorianIso8601()`: Gregorian RFC 3339 / ISO 8601 with offset.

## 4. Formatting

Patterns are composed of literal characters, tokens (maximal letter runs segmented into
supported tokens, longest match first; a repeated single-letter run that is not a valid
token such as `yyyyy` or `sss` is invalid) and quoted literals (`'...'`, with `''`
producing a literal apostrophe). An unterminated quote or unknown token fails with
`InvalidPatternException`.

| Token | Meaning |
|---|---|
| `y` | Year, no padding |
| `yy` | Last two digits of the year, zero-padded to 2 |
| `yyyy` | Year zero-padded to 4 (negative years: `-` + 4 digits) |
| `M` / `MM` | Month number, unpadded / 2-digit |
| `MMM` / `MMMM` | Month short name / full name from the locale |
| `d` / `dd` | Day of month, unpadded / 2-digit |
| `E` / `EEE` / `EEEE` | Weekday narrow / short / full name from the locale |
| `H` / `HH` | Hour 0–23, unpadded / 2-digit |
| `h` / `hh` | Hour 1–12, unpadded / 2-digit |
| `m` / `mm` | Minute, unpadded / 2-digit |
| `s` / `ss` | Second, unpadded / 2-digit |
| `S` … `SSSSSS` | Fractional second (first 1–6 digits of the 6-digit microsecond value) |
| `a` | Locale AM/PM marker |
| `z` | Timezone abbreviation/short offset as reported by the platform |
| `Z` | Offset with colon, e.g. `+03:30`, `+00:00` |
| `X` | Offset without colon (`+0330`), or `Z` when offset is zero |

Rules:

- Date-only values may not use time tokens (`H`, `HH`, `h`, `hh`, `m`, `mm`, `s`, `ss`,
  `S…`, `a`, `z`, `Z`, `X`); doing so fails with `InvalidPatternException`.
- Digits in numeric tokens are converted to the requested digit script: `latin`
  (`0-9`), `persian` (`۰-۹`, U+06F0–U+06F9) or `arabic` (`٠-٩`, U+0660–U+0669).
  Literal characters and localized names are never digit-converted.
- Default formatter locale is `fa-IR`; default digits are `latin` unless the caller or
  framework configuration selects otherwise.

### 4.1 Locales

Locale data lives in `spec/data/locales/{fa-IR,fa-AF,en}.json` (single source of truth for
all implementations). Each file defines:

- `months`, `monthsShort` (12 entries; month 1 … 12)
- `weekdays`, `weekdaysShort`, `weekdaysNarrow` (7 entries; index 0 = Saturday … 6 = Friday)
- `am`, `pm`
- `digits` (`persian` for `fa-IR`/`fa-AF`, `latin` for `en`)
- `weekStart` (`saturday`)
- `relative` (Level 2 phrases)

Locale aliases: `fa` and `fa_IR` → `fa-IR`; `fa_AF` → `fa-AF`; `en_US`, `en_GB`, `en`
→ `en`. Unknown locale codes fail with `InvalidLocaleException`.

## 5. Parsing

### 5.1 Input normalisation

Before matching, implementations trim surrounding whitespace and normalise the input:

1. Convert Persian and Arabic-Indic digits to ASCII digits.
2. Convert Arabic yeh/kaf (`ي`, `ك`) and alef maksura (`ى`) to Persian forms, remove
   tatweel (`ـ`) and ZWNJ (U+200C).
3. For name matching only, whitespace is removed and ASCII letters are compared
   case-insensitively.

Localised names are matched against the normalised forms of the appropriate locale lists.

### 5.2 Flexible parsing (no pattern)

- Date: `Y-M-D`, `Y/M/D` or `Y.M.D` with 1–4 year digits, 1–2 month digits and 1–2 day
  digits. Invalid dates → `ParseException`; unsupported years → `UnsupportedYearException`.
- Date-time: the date above, optionally followed by whitespace or `T` and
  `HH:MM[:SS[.f{1,6}]]`, optionally followed by an AM/PM marker
  (`ق.ظ`, `ب.ظ`, `AM`, `PM`, where the 12-hour value must be 1–12), optionally followed by
  a timezone offset `Z`, `±HH:MM` or `±HHMM`.
  - Without an AM/PM marker the hour is 24-hour (0–23).
  - Without an offset the supplied default timezone is used (`Asia/Tehran` in the PHP
    reference).
  - Minutes in flexible date-times require exactly two digits.

### 5.3 Pattern parsing

- `yy` is format-only and fails with `InvalidPatternException` when used for parsing.
- `z` is format-only.
- A pattern must contain exactly one year, one month and one day token. Duplicate fields
  (year, month, day, weekday, hour, minute, second, fraction, AM/PM, timezone), missing
  date fields, `h`/`hh` without `a`, and `a` without `h`/`hh` fail with
  `InvalidPatternException`.
- `y` matches 1–4 digits, `yyyy` exactly 4 digits. `M`/`d`/`H`/`h`/`m`/`s` match 1–2
  digits; their doubled forms and `MM`/`dd`/`HH`/`mm`/`ss` require exactly 2 digits.
  `S`…`SSSSSS` require exactly the token's number of digits and are right-padded to 6
  digits to form microseconds.
- `MMM` matches `monthsShort`, `MMMM` matches `months`, `E`/`EEE`/`EEEE` match narrow/short/
  full weekday names. A matched weekday name is validated against the parsed date; a
  mismatch fails with `ParseException`. Narrow names that are ambiguous (e.g. English
  `S`, `T`) accept any weekday they represent.
- `a` matches any of the locale's AM/PM markers (case-insensitive) or `AM`/`PM`;
  `h`/`hh` values must be 1–12.
- `Z` matches `Z` or `±HH:MM`; `X` matches `Z`, `±HHMM` or `±HH:MM`. Hours must be 0–23
  and minutes 0–59; `Z` maps to UTC.
- Time components must be in range (hour 0–23, minute/second 0–59); violations fail with
  `ParseException`.
- Date-only parsing with a pattern containing time tokens is allowed; the time part is
  parsed and ignored by date-only constructors.

## 6. Error codes

Every implementation exposes equivalent error categories (language-native exception
types or error values). Names used by the shared vectors:

| Code | Meaning |
|---|---|
| `InvalidDateException` | Invalid date/time components (including invalid month/day, invalid Gregorian date, invalid time ranges). |
| `UnsupportedYearException` | Jalali year outside `-61..3177`, or a JDN outside the supported date range. |
| `ParseException` | Input does not match the expected flexible format or pattern, or represents an invalid date/time. |
| `InvalidPatternException` | Malformed pattern, unknown token, double-repeat token like `yyyyy`, or format-only/invalid token used for parsing. |
| `InvalidLocaleException` | Unknown locale code. |

## 7. Conformance suite layout

All files are JSON under `spec/`:

- `spec/data/calendar.json` — complete year table.
- `spec/data/locales/*.json` — locale data.
- `spec/data/errors.json` — error catalogue.
- `spec/conformance/v1/conversion.json` — `columns` + `cases` of
  `[jy, jm, jd, gy, gm, gd, jdn, weekdayName]`.
- `spec/conformance/v1/arithmetic.json` — `addDays`, `addMonths`, `addYears`,
  `boundaries`, `calendarInfo`, `diffs`.
- `spec/conformance/v1/format.json` — `{kind, date, time?, timezone?, locale, digits,
  pattern, expected}`.
- `spec/conformance/v1/parse.json` — `{kind, input, pattern, locale, timezone?}` and
  either `expected` (`date`, optional `time`, optional `offsetSeconds`) or `error` (one of
  the error codes above).
- `spec/conformance/v1/errors.json` — `{kind, args, error}` constructor/operation cases.

A conforming implementation must pass every vector. Equivalent test locations are:
`tests/Conformance/ConformanceTest.php` (PHP), `conformance_test.go` (Go) and
`tests/conformance.rs` (Rust). The shared suite is complemented by Tehran DST and
full-range round-trip tests; see `docs/correctness.md` in each repository for the
complete verification report, including differential checks against ICU's Persian
calendar, `jalaali-js`, `morilog/jalali` and `hekmatinasser/verta`.

## 8. Versioning

This is spec version **1**. Additive, backward-compatible clarifications and new vector
files bump the minor version; any change to the meaning of existing vectors or the
calendar table requires a new major version.

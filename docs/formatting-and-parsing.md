# Formatting and parsing

Patterns, locales and parsing rules follow the shared specification in
[`spec/SPEC.md`](../spec/SPEC.md) and are identical across the PHP, Go and Rust packages.

## Pattern tokens

| Token | Meaning | Example (`1403-01-01`, Wednesday) |
|---|---|---|
| `y` | Year, no padding | `1403` |
| `yy` | Last two digits, zero-padded (format only) | `03` |
| `yyyy` | Year zero-padded to 4 | `1403` |
| `M` / `MM` | Month number, unpadded / 2-digit | `1` / `01` |
| `MMM` / `MMMM` | Month short / full name from the locale | `فروردین` / `فروردین` (fa-IR data) |
| `d` / `dd` | Day of month, unpadded / 2-digit | `1` / `01` |
| `E` / `EEE` / `EEEE` | Weekday narrow / short / full name | `چ` / `چهارشنبه` / `چهارشنبه` |
| `H` / `HH` | Hour 0–23, unpadded / 2-digit | `13` / `13` |
| `h` / `hh` | Hour 1–12, unpadded / 2-digit | `1` / `01` |
| `m` / `mm` | Minute, unpadded / 2-digit | `5` / `05` |
| `s` / `ss` | Second, unpadded / 2-digit | `9` / `09` |
| `S` … `SSSSSS` | Fractional seconds (1–6 digits) | `123456` |
| `a` | Locale AM/PM marker | `ق.ظ` / `ب.ظ` or `AM` / `PM` |
| `z` | Timezone abbreviation (format only) | platform/tzdata-dependent |
| `Z` | Offset with colon | `+03:30`, `+00:00` |
| `X` | Offset without colon, or `Z` for zero | `+0330`, `Z` |

Formatting rules:

- Non-ASCII-letter characters are literal. ASCII letter literals must be quoted with
  single quotes (e.g. `"yyyy-MM-dd'T'HH:mm:ss"`); inside quotes `''` produces an
  apostrophe.
- Unknown tokens and repeated invalid runs (`yyyyy`, `sss`, …) return
  `Error::InvalidPattern`.
- Date-only formatting rejects time tokens (`H`, `HH`, `h`, `hh`, `m`, `mm`, `s`, `ss`,
  `S…`, `a`, `z`, `Z`, `X`) with `Error::InvalidPattern`.
- Numeric tokens are converted to the requested `Digits`; localized names and literals are
  not.
- `Date::format` and `DateTime::format` take a locale code and a `Digits` explicitly. An
  empty locale code selects `fa-IR`.

```rust
use laravel_rust_jalali::{Date, DateTime, Digits};

let date = Date::new(1403, 1, 1)?;

date.format("yyyy/MM/dd", "fa-IR", Digits::Latin)?;          // "1403/01/01"
date.format("yyyy/MM/dd", "fa-IR", Digits::Persian)?;        // "۱۴۰۳/۰۱/۰۱"
date.format("yyyy/MM/dd", "fa-IR", Digits::Arabic)?;         // "١٤٠٣/٠١/٠١"
date.format("EEEE d MMMM yyyy", "fa-IR", Digits::Persian)?;  // "چهارشنبه ۱ فروردین ۱۴۰۳"
date.format("EEEE d MMMM yyyy", "fa-AF", Digits::Persian)?;  // "چهارشنبه ۱ حمل ۱۴۰۳"
date.format("'Year' yyyy", "en", Digits::Latin)?;            // "Year 1403"
date.to_persian_string(None)?;                               // "۱۴۰۳/۰۱/۰۱"
date.to_persian_string(Some("yyyy-MM-dd"))?;                 // "۱۴۰۳-۰۱-۰۱"

let dt = DateTime::new(1403, 1, 1, 13, 5, 9, 123456000, None)?;
dt.format("yyyy/MM/dd HH:mm:ss.SSS", "fa-IR", Digits::Latin)?; // "1403/01/01 13:05:09.123"
dt.format("hh:mm a Z", "fa-IR", Digits::Latin)?;               // "01:05 ب.ظ +03:30"
dt.format("yyyy-MM-dd'T'HH:mm:ssX", "en", Digits::Latin)?;     // "1403-01-01T13:05:09+0330"
dt.to_persian_string(None)?;                                   // "۱۴۰۳/۰۱/۰۱ ۱۳:۰۵"
```

Public formatting helpers are also available:

```rust
use laravel_rust_jalali::format::{format_date, format_datetime};

format_date(&date, "yyyy/MM/dd", "fa-IR", Digits::Latin)?;
format_datetime(&dt, "yyyy/MM/dd HH:mm", "fa-IR", Digits::Latin)?;
```

## Locales

| Code | Month names | Default locale digits | Notes |
|---|---|---|---|
| `fa-IR` | فروردین … اسفند | Persian | Iranian Solar Hijri |
| `fa-AF` | حمل … حوت | Persian | Afghan month names |
| `en` | Farvardin … Esfand | Latin | Transliterated names |

Aliases: `fa`, `fa_IR` → `fa-IR`; `fa_AF` → `fa-AF`; `en_US`, `en_GB`, `en` → `en`.
`get_locale("")` returns `fa-IR`; unknown codes return `Error::InvalidLocale`.

```rust
use laravel_rust_jalali::{get_locale, Locale, Weekday};

let locale = get_locale("fa-AF")?;
locale.code();                       // "fa-AF"
locale.is_rtl();                     // true
locale.month_name(1)?;               // "حمل"
locale.month_short_name(1)?;
locale.weekday_name(Weekday::Wednesday); // "چهارشنبه"
locale.weekday_short_name(Weekday::Wednesday);
locale.weekday_narrow_name(Weekday::Wednesday);
locale.month_by_name("حمل");         // Some(1)
locale.weekday_by_name("چهارشنبه");   // Some(Weekday::Wednesday)
locale.digits_style();               // Digits::Persian
locale.am_marker();                  // "ق.ظ"
locale.pm_marker();                  // "ب.ظ"
locale.week_start();                 // Weekday::Saturday
```

`Locale::digits_style()` returns the locale's preferred `Digits` value.

## Digit styles

```rust
Digits::Latin;    // 0-9
Digits::Persian;  // ۰-۹
Digits::Arabic;   // ٠-٩

Digits::parse("persian")?; // Digits::Persian
```

## Flexible parsing

`Date::parse` accepts `YYYY-MM-DD`, `YYYY/MM/DD` and `YYYY.MM.DD` with 1–4 year digits and
1–2 month/day digits. `DateTime::parse(input, zone)` accepts the date above plus optional
time:

```text
YYYY-MM-DD[ T]HH:MM[:SS[.f{1,6}]][ AM|PM|ق.ظ|ب.ظ][Z|±HH:MM|±HHMM]
```

- `zone` is the default zone when the input has no offset; `None` means `Asia/Tehran`.
- Minutes require exactly two digits in flexible date-time input.
- Without an AM/PM marker the hour is 24-hour (0–23); with a marker it is 1–12.
- Surrounding whitespace is trimmed and Persian/Arabic digits and Arabic letter variants
  are normalized before matching.

```rust
let date = Date::parse("1403/01/01")?;
let date = Date::parse("۱۴۰۳/۰۱/۰۱")?;

let dt = DateTime::parse("1403-01-01 12:30", None)?; // 1403-01-01T12:30:00+03:30
let dt = DateTime::parse("1403-01-01T12:30:45+03:30", None)?;
```

## Pattern parsing

```rust
let date = Date::parse_format("1403/01/01", "yyyy/MM/dd", "fa-IR")?;
let date = Date::parse_format("چهارشنبه ۱ فروردین ۱۴۰۳", "EEEE d MMMM yyyy", "fa-IR")?;
let dt = DateTime::parse_format("1403/01/01 12:30", "yyyy/MM/dd HH:mm", "fa-IR", None)?;
```

Pattern rules:

- `yy` and `z` are format-only; using them for parsing returns `Error::InvalidPattern`.
- Exactly one year, one month and one day token are required. Duplicate fields, missing
  date fields, `h`/`hh` without `a`, or `a` without `h`/`hh` are rejected.
- `y` matches 1–4 digits and `yyyy` exactly 4; `M`/`d`/`H`/`h`/`m`/`s` match 1–2 digits;
  doubled tokens require exactly 2 digits.
- `S` … `SSSSSS` require the token's exact number of digits.
- `MMM`/`MMMM` match localized month names; `E`/`EEE`/`EEEE` match weekday names and
  validate the weekday against the parsed date.
- `a` accepts locale markers or `AM`/`PM`; `Z` accepts `Z` or `±HH:MM`; `X` accepts `Z`,
  `±HHMM` or `±HH:MM`.
- Localized names are matched case-insensitively with whitespace ignored and Arabic letter
  variants normalized.

## Canonical serialisation

| Value | Method / trait | Output |
|---|---|---|
| `Date` | `to_string()` (`Display`) | `YYYY-MM-DD` (e.g. `1403-01-01`, `-0061-01-01`) |
| `Date` | `to_date_string()` | Gregorian `YYYY-MM-DD` |
| `Date` | `FromStr` | Parses flexible Jalali date strings |
| `DateTime` | `to_jalali_string()` / `Display` | `YYYY-MM-DDTHH:MM:SS[.ffffff]±HH:MM` (microseconds when non-zero, `+00:00` never `Z`) |
| `DateTime` | `to_gregorian_iso8601()` | Gregorian ISO 8601 with offset |
| `DateTime` | `FromStr` | Parses flexible Jalali date-time strings |
| `Gregorian` | `Display` / `FromStr` | Gregorian `YYYY-MM-DD` |
| `Period` | `Display` (manual formatting) | `"0y 0m 10d"` |

The crate does not require `serde`; serialize dates explicitly as strings with
`to_string()` / `to_jalali_string()` when using JSON APIs.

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

All core operations return `laravel_rust_jalali::Result<T>`, which is
`std::result::Result<T, Error>`.

# Correctness

Correctness is the primary design goal. The calendar rules are defined normatively in
[`spec/SPEC.md`](../spec/SPEC.md), implemented identically in Rust, PHP and Go, and checked
against independent implementations.

## Supported range and calendar table

- Supported Jalali years: **-61 through 3177 inclusive** — **3,239 years** and
  **1,183,020 days**.
- Every year's leap status, Nowruz Gregorian date and day count is stored in
  `spec/data/calendar.json` and reproduced by Borkowski's algorithm with the
  specification's break years.
- Dates outside the range are never silently clamped: operations return
  `Error::UnsupportedYear`.
- Months 1–6 have 31 days, months 7–11 have 30 days, and month 12 has 30 days in leap
  years and 29 otherwise.

## Shared conformance vectors

The same JSON vectors under `spec/conformance/v1/` are executed by all three packages:

| Suite | Vectors |
|---|---:|
| Calendar year table | 3,239 years |
| Conversion (Gregorian/Jalali/JDN/weekday) | 8,295 |
| Arithmetic (addDays, addMonths, addYears, boundaries, calendar info, diffs) | 3,132 |
| Format | 462 |
| Parse | 49 |
| Errors | 16 |
| **Total** | **15,193** |

Rust tests live in `tests/conformance.rs` and `tests/provider.rs`:

- `tests/conformance.rs` (9 tests): locale data sync, calendar year table, conversion,
  arithmetic, format, parse, error vectors, full-range round trip and Tehran DST
  behaviour.
- `tests/provider.rs` (5 tests): package defaults, environment settings reaching the
  service, application config overriding environment, validation rules accepting valid and
  rejecting invalid values, and Jiff conversions.
- One doctest in `src/lib.rs` exercises provider construction.

All pass with `cargo test`.

## External verification (2026-12-30)

Because all three packages pass the same vectors and share the calendar table, an extended
differential audit was run against independent implementations:

| Reference | Range | Scope | Result |
|---|---|---:|---|
| **jalaali-js 2.0.1** (Borkowski) | Jalali -61 … 3177 | 3,239 year rows (leap, Nowruz, length) | **0 mismatches** |
| **morilog/jalali 3.5.0** | Jalali 1178 … 1633 | 166,550 days, day by day | **0 mismatches** |
| **hekmatinasser/verta 9.3** | Jalali 1178 … 1633 | 166,550 days, day by day | **0 mismatches** |
| **ICU 78.2** Persian calendar | Jalali 1178 … 1633 | 166,550 days, day by day | **732 mismatched days**, only 1503 and 1602 |

The ICU difference comes from leap-year placement: ICU treats 1502 and 1601 as non-leap
(Nowruz 1503 = 2124-03-20 and Nowruz 1602 = 2223-03-21), while this crate, jalaali-js,
Morilog and Verta treat them as leap (Nowruz 1503 = 2124-03-21 and Nowruz 1602 =
2223-03-22). The one-day offset lasts for the whole of years 1503 and 1602 (366 days each,
732 days total) and resynchronises afterwards. In the other 454 of 456 years, ICU agrees
exactly.

## Automated checks

```bash
cargo fmt --check
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

CI runs formatting, tests and documentation on every push and pull request, plus a weekly
Laravel compatibility workflow that updates `laravel-rust` to the latest compatible
release and runs the tests.

Benchmark output is also checksum-verified across languages; see [Benchmarks](benchmarks.md).

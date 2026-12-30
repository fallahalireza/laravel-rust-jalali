//! Shared spec conformance, DST and full-range tests.

use chrono::{TimeZone, Utc};
use laravel_rust_jalali::{
    Date, DateTime, Digits, Error, Gregorian, MonthOverflow, Weekday, Zone, calendar, get_locale,
};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn spec_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("spec")
        .join(relative)
}

fn load_json(relative: &str) -> Value {
    let raw = fs::read_to_string(spec_path(relative))
        .unwrap_or_else(|error| panic!("read {relative}: {error}"));
    serde_json::from_str(&raw).unwrap_or_else(|error| panic!("decode {relative}: {error}"))
}

fn tuple(value: &Value) -> (i32, i32, i32) {
    let array = value.as_array().expect("date tuple");
    (
        array[0].as_i64().unwrap() as i32,
        array[1].as_i64().unwrap() as i32,
        array[2].as_i64().unwrap() as i32,
    )
}

fn date_from(value: &Value) -> Date {
    let (year, month, day) = tuple(value);
    Date::new(year, month, day).unwrap_or_else(|error| panic!("invalid date {value:?}: {error}"))
}

fn zone_from(name: &str) -> Option<Zone> {
    if name.is_empty() {
        None
    } else {
        Some(Zone::parse(name).unwrap_or_else(|error| panic!("invalid zone {name:?}: {error}")))
    }
}

fn error_code(error: &Error) -> &'static str {
    match error {
        Error::InvalidDate(_) => "InvalidDateException",
        Error::UnsupportedYear(_) => "UnsupportedYearException",
        Error::Parse { .. } => "ParseException",
        Error::InvalidPattern { .. } => "InvalidPatternException",
        Error::InvalidLocale(_) => "InvalidLocaleException",
    }
}

#[test]
fn locale_data_matches_spec() {
    for code in ["fa-IR", "fa-AF", "en"] {
        let json = load_json(&format!("data/locales/{code}.json"));
        let locale = get_locale(code).unwrap();

        assert_eq!(json["code"].as_str(), Some(locale.code()));
        assert_eq!(json["label"].as_str(), Some(locale.label()));
        assert_eq!(json["direction"].as_str(), Some(locale.direction()));
        assert_eq!(json["am"].as_str(), Some(locale.am_marker()));
        assert_eq!(json["pm"].as_str(), Some(locale.pm_marker()));

        for month in 1..=12 {
            assert_eq!(
                json["months"][(month - 1) as usize].as_str(),
                Some(locale.month_name(month).unwrap())
            );
            assert_eq!(
                json["monthsShort"][(month - 1) as usize].as_str(),
                Some(locale.month_short_name(month).unwrap())
            );
        }

        for weekday in Weekday::ALL {
            let index = weekday as usize;
            assert_eq!(
                json["weekdays"][index].as_str(),
                Some(locale.weekday_name(weekday))
            );
            assert_eq!(
                json["weekdaysShort"][index].as_str(),
                Some(locale.weekday_short_name(weekday))
            );
            assert_eq!(
                json["weekdaysNarrow"][index].as_str(),
                Some(locale.weekday_narrow_name(weekday))
            );
        }

        assert_eq!(
            json["digits"].as_str(),
            Some(match locale.digits_style() {
                Digits::Latin => "latin",
                Digits::Persian => "persian",
                Digits::Arabic => "arabic",
            })
        );
    }
}

#[test]
fn calendar_year_table() {
    let json = load_json("data/calendar.json");
    let years = json["years"].as_array().unwrap();

    assert_eq!(json["minYear"].as_i64(), Some(calendar::MIN_YEAR as i64));
    assert_eq!(json["maxYear"].as_i64(), Some(calendar::MAX_YEAR as i64));
    assert_eq!(
        years.len() as i32,
        calendar::MAX_YEAR - calendar::MIN_YEAR + 1
    );

    for row in years {
        let year = row["year"].as_i64().unwrap() as i32;
        assert_eq!(
            calendar::is_leap_year(year).unwrap(),
            row["leap"].as_bool().unwrap(),
            "leap mismatch for {year}"
        );
        assert_eq!(
            calendar::nowruz_gregorian(year).unwrap().to_string(),
            row["nowruz"].as_str().unwrap(),
            "nowruz mismatch for {year}"
        );
        assert_eq!(
            calendar::days_in_year(year).unwrap() as i64,
            row["days"].as_i64().unwrap(),
            "days mismatch for {year}"
        );
    }
}

#[test]
fn conversion_vectors() {
    let json = load_json("conformance/v1/conversion.json");

    for row in json["cases"].as_array().unwrap() {
        let row = row.as_array().unwrap();
        let jy = row[0].as_i64().unwrap() as i32;
        let jm = row[1].as_i64().unwrap() as i32;
        let jd = row[2].as_i64().unwrap() as i32;
        let gy = row[3].as_i64().unwrap() as i32;
        let gm = row[4].as_i64().unwrap() as i32;
        let gd = row[5].as_i64().unwrap() as i32;
        let jdn = row[6].as_i64().unwrap();
        let weekday = row[7].as_str().unwrap();

        let date = Date::new(jy, jm, jd).unwrap();
        assert_eq!(date.jdn(), jdn);
        assert_eq!(date.weekday().name(), weekday);

        let gregorian = date.to_gregorian();
        assert_eq!(
            (gregorian.year, gregorian.month as i32, gregorian.day as i32),
            (gy, gm, gd)
        );

        let back = Gregorian::new(gy, gm, gd).unwrap().to_jalali().unwrap();
        assert_eq!(back, date);

        assert_eq!(
            calendar::jdn_to_gregorian(jdn).to_string(),
            gregorian.to_string()
        );
    }
}

#[test]
fn arithmetic_vectors() {
    let json = load_json("conformance/v1/arithmetic.json");

    for case in json["addDays"].as_array().unwrap() {
        let from = date_from(&case["from"]);
        let to = date_from(&case["to"]);
        assert_eq!(from.add_days(case["days"].as_i64().unwrap()).unwrap(), to);
    }

    for case in json["addMonths"].as_array().unwrap() {
        let from = date_from(&case["from"]);
        let to = date_from(&case["to"]);
        let mode = MonthOverflow::parse(case["mode"].as_str().unwrap()).unwrap();
        assert_eq!(
            from.add_months(case["months"].as_i64().unwrap() as i32, mode)
                .unwrap(),
            to
        );
    }

    for case in json["addYears"].as_array().unwrap() {
        let from = date_from(&case["from"]);
        let to = date_from(&case["to"]);
        let mode = MonthOverflow::parse(case["mode"].as_str().unwrap()).unwrap();
        assert_eq!(
            from.add_years(case["years"].as_i64().unwrap() as i32, mode)
                .unwrap(),
            to
        );
    }

    for case in json["boundaries"].as_array().unwrap() {
        let date = date_from(&case["date"]);

        assert_eq!(
            date.start_of_week(Weekday::Saturday).unwrap(),
            date_from(&case["startOfWeek"])
        );
        assert_eq!(
            date.end_of_week(Weekday::Saturday).unwrap(),
            date_from(&case["endOfWeek"])
        );
        assert_eq!(
            date.start_of_week(Weekday::Monday).unwrap(),
            date_from(&case["startOfWeekMonday"])
        );
        assert_eq!(
            date.end_of_week(Weekday::Monday).unwrap(),
            date_from(&case["endOfWeekMonday"])
        );
        assert_eq!(date.start_of_month(), date_from(&case["startOfMonth"]));
        assert_eq!(date.end_of_month().unwrap(), date_from(&case["endOfMonth"]));
        assert_eq!(date.start_of_year(), date_from(&case["startOfYear"]));
        assert_eq!(date.end_of_year().unwrap(), date_from(&case["endOfYear"]));
    }

    for case in json["calendarInfo"].as_array().unwrap() {
        let date = date_from(&case["date"]);
        assert_eq!(date.weekday().name(), case["weekday"].as_str().unwrap());
        assert_eq!(
            date.day_of_year() as i64,
            case["dayOfYear"].as_i64().unwrap()
        );
        assert_eq!(
            date.week_of_year(Weekday::Saturday) as i64,
            case["weekOfYear"].as_i64().unwrap()
        );
        assert_eq!(
            date.week_of_year(Weekday::Monday) as i64,
            case["weekOfYearMonday"].as_i64().unwrap()
        );
        assert_eq!(
            date.days_in_month() as i64,
            case["daysInMonth"].as_i64().unwrap()
        );
        assert_eq!(
            date.days_in_year() as i64,
            case["daysInYear"].as_i64().unwrap()
        );
        assert_eq!(date.is_leap_year(), case["isLeapYear"].as_bool().unwrap());
    }

    for case in json["diffs"].as_array().unwrap() {
        let from = date_from(&case["from"]);
        let to = date_from(&case["to"]);
        let period = from.diff(to).unwrap();

        assert_eq!(from.diff_in_days(to), case["days"].as_i64().unwrap());
        assert_eq!(
            from.diff_in_months(to) as i64,
            case["months"].as_i64().unwrap()
        );
        assert_eq!(
            from.diff_in_years(to) as i64,
            case["years"].as_i64().unwrap()
        );
        assert_eq!(
            period.years as i64,
            case["period"]["years"].as_i64().unwrap()
        );
        assert_eq!(
            period.months as i64,
            case["period"]["months"].as_i64().unwrap()
        );
        assert_eq!(period.days as i64, case["period"]["days"].as_i64().unwrap());
    }
}

#[test]
fn format_vectors() {
    let json = load_json("conformance/v1/format.json");

    for case in json["cases"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let (year, month, day) = tuple(&case["date"]);
        let locale = case["locale"].as_str().unwrap();
        let digits = Digits::parse(case["digits"].as_str().unwrap()).unwrap();
        let pattern = case["pattern"].as_str().unwrap();
        let expected = case["expected"].as_str().unwrap();

        let actual = if kind == "datetime" {
            let time = case["time"].as_array().unwrap();
            let hour = time[0].as_i64().unwrap() as i32;
            let minute = time[1].as_i64().unwrap() as i32;
            let second = time[2].as_i64().unwrap() as i32;
            let micro = time[3].as_i64().unwrap() as i32;
            let zone = zone_from(case["timezone"].as_str().unwrap_or(""));
            let date_time =
                DateTime::new(year, month, day, hour, minute, second, micro * 1000, zone).unwrap();
            date_time.format(pattern, locale, digits).unwrap()
        } else {
            Date::new(year, month, day)
                .unwrap()
                .format(pattern, locale, digits)
                .unwrap()
        };

        assert_eq!(
            actual, expected,
            "format mismatch ({kind}, {locale}, {pattern})"
        );
    }
}

#[test]
fn parse_vectors() {
    let json = load_json("conformance/v1/parse.json");

    for case in json["cases"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let input = case["input"].as_str().unwrap();
        let pattern = case["pattern"].as_str();
        let locale = case["locale"].as_str().unwrap_or("fa-IR");
        let expected_error = case["error"].as_str();

        enum Parsed {
            Date(Date),
            DateTime(DateTime),
        }

        let result: laravel_rust_jalali::Result<Parsed> = match kind {
            "date" => match pattern {
                Some(pattern) => Date::parse_format(input, pattern, locale).map(Parsed::Date),
                None => Date::parse(input).map(Parsed::Date),
            },
            "dateFormat" => Date::parse_format(input, pattern.unwrap(), locale).map(Parsed::Date),
            "datetime" => {
                let zone = zone_from(case["timezone"].as_str().unwrap_or(""));
                DateTime::parse(input, zone).map(Parsed::DateTime)
            }
            "datetimeFormat" => {
                let zone = zone_from(case["timezone"].as_str().unwrap_or(""));
                DateTime::parse_format(input, pattern.unwrap(), locale, zone).map(Parsed::DateTime)
            }
            other => panic!("unknown parse kind {other}"),
        };

        match (result, expected_error) {
            (Ok(_), Some(expected)) => {
                panic!("{kind} {input:?}: expected {expected} but parsing succeeded")
            }
            (Err(error), Some(expected)) => {
                assert_eq!(error_code(&error), expected, "{kind} {input:?}: {error}");
            }
            (Err(error), None) => panic!("{kind} {input:?}: unexpected error: {error}"),
            (Ok(parsed), None) => {
                let expected = &case["expected"];

                let expected_date = tuple(&expected["date"]);

                match parsed {
                    Parsed::Date(date) => {
                        assert_eq!((date.year(), date.month(), date.day()), expected_date);
                    }
                    Parsed::DateTime(date_time) => {
                        let date = date_time.date();
                        assert_eq!((date.year(), date.month(), date.day()), expected_date);

                        if let Some(expected_time) = expected["time"].as_array() {
                            let actual_time = [
                                date_time.hour(),
                                date_time.minute(),
                                date_time.second(),
                                date_time.nanosecond() / 1000,
                            ];
                            let expected_time: Vec<i32> = expected_time
                                .iter()
                                .map(|value| value.as_i64().unwrap() as i32)
                                .collect();
                            assert_eq!(
                                actual_time.to_vec(),
                                expected_time,
                                "{kind} {input:?}: time mismatch"
                            );
                        }

                        if let Some(offset) = expected["offsetSeconds"].as_i64() {
                            assert_eq!(
                                date_time.offset_seconds() as i64,
                                offset,
                                "{kind} {input:?}: offset mismatch"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn error_vectors() {
    let json = load_json("conformance/v1/errors.json");

    for case in json["cases"].as_array().unwrap() {
        let kind = case["kind"].as_str().unwrap();
        let args = case["args"].as_array().unwrap();
        let expected = case["error"].as_str().unwrap();
        let int_arg = |index: usize| args[index].as_i64().unwrap() as i32;

        let result: laravel_rust_jalali::Result<()> = match kind {
            "jalaliDate" => Date::new(int_arg(0), int_arg(1), int_arg(2)).map(|_| ()),
            "monthLength" => calendar::days_in_month(int_arg(0), int_arg(1)).map(|_| ()),
            "isLeapYear" => calendar::is_leap_year(int_arg(0)).map(|_| ()),
            "dateTime" => DateTime::new(
                int_arg(0),
                int_arg(1),
                int_arg(2),
                int_arg(3),
                int_arg(4),
                int_arg(5),
                int_arg(6) * 1000,
                None,
            )
            .map(|_| ()),
            "gregorianDate" => Gregorian::new(int_arg(0), int_arg(1), int_arg(2)).map(|_| ()),
            "locale" => get_locale(args[0].as_str().unwrap()).map(|_| ()),
            "pattern" => Date::new(1403, 1, 1)
                .unwrap()
                .format(args[0].as_str().unwrap(), "fa-IR", Digits::Latin)
                .map(|_| ()),
            other => panic!("unknown error kind {other}"),
        };

        match result {
            Ok(()) => panic!("error case {kind} {args:?} did not fail"),
            Err(error) => assert_eq!(error_code(&error), expected, "error case {kind}: {error}"),
        }
    }
}

#[test]
fn full_range_round_trip() {
    let start = calendar::jalali_to_jdn(calendar::MIN_YEAR, 1, 1).unwrap();
    let leap = calendar::is_leap_year(calendar::MAX_YEAR).unwrap();
    let last_day = if leap { 30 } else { 29 };
    let end = calendar::jalali_to_jdn(calendar::MAX_YEAR, 12, last_day).unwrap();

    assert_eq!(end - start + 1, 1_183_020);

    for jdn in start..=end {
        let (year, month, day) = calendar::jdn_to_jalali(jdn).unwrap();
        assert_eq!(
            calendar::jalali_to_jdn(year, month, day).unwrap(),
            jdn,
            "round-trip failed for jdn {jdn}"
        );
    }
}

#[test]
fn tehran_dst_behaviour() {
    let before_spring = DateTime::new(1400, 1, 1, 23, 30, 0, 0, None).unwrap();
    assert_eq!(before_spring.offset_seconds(), 12600);

    let after_hour = before_spring.add_hours(1).unwrap();
    assert_eq!(after_hour.to_jalali_string(), "1400-01-02T01:30:00+04:30");
    assert_eq!(after_hour.offset_seconds(), 16200);

    let next_day = before_spring.add_days(1).unwrap();
    assert_eq!(next_day.to_jalali_string(), "1400-01-02T23:30:00+04:30");
    assert_eq!(before_spring.diff_in_seconds(&next_day), 82_800);

    let gap = DateTime::new(1400, 1, 2, 0, 30, 0, 0, None).unwrap();
    assert_eq!(gap.hour(), 1);
    assert_eq!(gap.minute(), 30);
    assert_eq!(gap.offset_seconds(), 16200);

    let instant = Utc.with_ymd_and_hms(2021, 9, 21, 19, 0, 0).unwrap();
    let before_fall = DateTime::from_instant(instant, None).unwrap();
    assert_eq!(before_fall.to_jalali_string(), "1400-06-30T23:30:00+04:30");

    let plus_hour = before_fall.add_minutes(60).unwrap();
    assert_eq!(plus_hour.to_jalali_string(), "1400-06-30T23:30:00+03:30");
    assert_eq!(plus_hour.offset_seconds(), 12600);
}

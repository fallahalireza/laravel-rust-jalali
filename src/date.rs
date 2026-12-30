#![allow(missing_docs)]

use crate::calendar::{
    assert_supported_year, day_of_year, days_in_month, days_in_year, is_leap_year, is_valid_date,
    jalali_to_jdn, jdn_to_gregorian, jdn_to_jalali, shift_month, week_of_year, weekday_from_jdn,
};
use crate::error::{Result, invalid_date};
use crate::format::{format_date, parse_date_flexible, parse_date_pattern};
use crate::locale::pad_int;
use crate::types::{Digits, Gregorian, MonthOverflow, Period, Weekday};
use std::fmt;
use std::str::FromStr;

/// An immutable Solar Hijri civil date (year, month, day).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Validates and creates a Jalali date.
    pub fn new(year: i32, month: i32, day: i32) -> Result<Self> {
        assert_supported_year(year)?;

        if !is_valid_date(year, month, day) {
            return Err(invalid_date(format!(
                "Invalid Jalali date: {year}-{month:02}-{day:02}."
            )));
        }

        Ok(Self {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> i32 {
        self.month as i32
    }

    pub fn day(self) -> i32 {
        self.day as i32
    }

    pub fn from_jdn(jdn: i64) -> Result<Self> {
        let (year, month, day) = jdn_to_jalali(jdn)?;
        Self::new(year, month, day)
    }

    pub fn from_gregorian(year: i32, month: i32, day: i32) -> Result<Self> {
        Gregorian::new(year, month, day)?.to_jalali()
    }

    pub fn from_gregorian_date(date: Gregorian) -> Result<Self> {
        date.to_jalali()
    }

    pub fn jdn(self) -> i64 {
        jalali_to_jdn(self.year, self.month as i32, self.day as i32).expect("valid date")
    }

    pub fn to_gregorian(self) -> Gregorian {
        jdn_to_gregorian(self.jdn())
    }

    /// Gregorian date string in YYYY-MM-DD form.
    pub fn to_date_string(self) -> String {
        self.to_gregorian().to_string()
    }

    pub fn weekday(self) -> Weekday {
        weekday_from_jdn(self.jdn())
    }

    pub fn day_of_year(self) -> i32 {
        day_of_year(self.year, self.month as i32, self.day as i32).expect("valid date")
    }

    pub fn week_of_year(self, week_start: Weekday) -> i32 {
        week_of_year(self.year, self.month as i32, self.day as i32, week_start).expect("valid date")
    }

    pub fn days_in_month(self) -> i32 {
        days_in_month(self.year, self.month as i32).expect("valid date")
    }

    pub fn days_in_year(self) -> i32 {
        days_in_year(self.year).expect("valid date")
    }

    pub fn is_leap_year(self) -> bool {
        is_leap_year(self.year).unwrap_or(false)
    }

    pub fn is_first_day_of_month(self) -> bool {
        self.day == 1
    }

    pub fn is_last_day_of_month(self) -> bool {
        self.day as i32 == self.days_in_month()
    }

    pub fn add_days(self, days: i64) -> Result<Self> {
        Self::from_jdn(self.jdn() + days)
    }

    pub fn sub_days(self, days: i64) -> Result<Self> {
        self.add_days(-days)
    }

    pub fn add_weeks(self, weeks: i32) -> Result<Self> {
        self.add_days(weeks as i64 * 7)
    }

    pub fn sub_weeks(self, weeks: i32) -> Result<Self> {
        self.add_days(-(weeks as i64) * 7)
    }

    pub fn add_months(self, months: i32, mode: MonthOverflow) -> Result<Self> {
        if months == 0 {
            return Ok(self);
        }

        let (new_year, new_month) = shift_month(self.year, self.month as i32, months);
        assert_supported_year(new_year)?;

        let max_day = days_in_month(new_year, new_month)?;

        if self.day as i32 <= max_day {
            return Self::new(new_year, new_month, self.day as i32);
        }

        let clamped = Self::new(new_year, new_month, max_day)?;

        match mode {
            MonthOverflow::Clamp => Ok(clamped),
            MonthOverflow::Overflow => clamped.add_days((self.day as i32 - max_day) as i64),
        }
    }

    pub fn sub_months(self, months: i32, mode: MonthOverflow) -> Result<Self> {
        self.add_months(-months, mode)
    }

    pub fn add_years(self, years: i32, mode: MonthOverflow) -> Result<Self> {
        if years == 0 {
            return Ok(self);
        }

        let new_year = self.year + years;
        assert_supported_year(new_year)?;

        let max_day = days_in_month(new_year, self.month as i32)?;

        if self.day as i32 <= max_day {
            return Self::new(new_year, self.month as i32, self.day as i32);
        }

        let clamped = Self::new(new_year, self.month as i32, max_day)?;

        match mode {
            MonthOverflow::Clamp => Ok(clamped),
            MonthOverflow::Overflow => clamped.add_days((self.day as i32 - max_day) as i64),
        }
    }

    pub fn sub_years(self, years: i32, mode: MonthOverflow) -> Result<Self> {
        self.add_years(-years, mode)
    }

    pub fn start_of_week(self, week_start: Weekday) -> Result<Self> {
        let diff = (self.weekday() as i32 - week_start as i32 + 7) % 7;

        self.sub_days(diff as i64)
    }

    pub fn end_of_week(self, week_start: Weekday) -> Result<Self> {
        let start = self.start_of_week(week_start)?;
        start.add_days(6)
    }

    pub fn start_of_month(self) -> Self {
        Self {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    pub fn end_of_month(self) -> Result<Self> {
        let days = days_in_month(self.year, self.month as i32)?;
        Self::new(self.year, self.month as i32, days)
    }

    pub fn start_of_year(self) -> Self {
        Self {
            year: self.year,
            month: 1,
            day: 1,
        }
    }

    pub fn end_of_year(self) -> Result<Self> {
        let days = days_in_month(self.year, 12)?;
        Self::new(self.year, 12, days)
    }

    pub fn compare(self, other: Self) -> i32 {
        match (self.year, self.month, self.day).cmp(&(other.year, other.month, other.day)) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    pub fn equal(self, other: Self) -> bool {
        self == other
    }

    pub fn before(self, other: Self) -> bool {
        self < other
    }

    pub fn before_or_equal(self, other: Self) -> bool {
        self <= other
    }

    pub fn after(self, other: Self) -> bool {
        self > other
    }

    pub fn after_or_equal(self, other: Self) -> bool {
        self >= other
    }

    pub fn is_between(self, start: Self, end: Self, inclusive: bool) -> bool {
        if inclusive {
            self >= start && self <= end
        } else {
            self > start && self < end
        }
    }

    pub fn min(self, other: Self) -> Self {
        self.min_by_ord(other)
    }

    pub fn max(self, other: Self) -> Self {
        self.max_by_ord(other)
    }

    fn min_by_ord(self, other: Self) -> Self {
        if self <= other { self } else { other }
    }

    fn max_by_ord(self, other: Self) -> Self {
        if self >= other { self } else { other }
    }

    pub fn clamp(self, min: Self, max: Self) -> Result<Self> {
        if min > max {
            return Err(invalid_date(
                "The minimum date must not be after the maximum date.",
            ));
        }

        Ok(if self < min {
            min
        } else if self > max {
            max
        } else {
            self
        })
    }

    /// Signed number of days from this date to `other` (positive when `other` is later).
    pub fn diff_in_days(self, other: Self) -> i64 {
        other.jdn() - self.jdn()
    }

    /// Signed number of complete months using clamped month arithmetic.
    pub fn diff_in_months(self, other: Self) -> i32 {
        if self == other {
            return 0;
        }

        if other < self {
            return -other.diff_in_months(self);
        }

        let mut months = (other.year - self.year) * 12 + (other.month as i32 - self.month as i32);

        if let Ok(candidate) = self.add_months(months, MonthOverflow::Clamp) {
            if candidate > other {
                months -= 1;
            }
        }

        loop {
            match self.add_months(months + 1, MonthOverflow::Clamp) {
                Ok(candidate) if candidate <= other => months += 1,
                _ => break,
            }
        }

        months
    }

    /// Signed number of complete years using clamped year arithmetic.
    pub fn diff_in_years(self, other: Self) -> i32 {
        if self == other {
            return 0;
        }

        if other < self {
            return -other.diff_in_years(self);
        }

        let mut years = other.year - self.year;

        if let Ok(candidate) = self.add_years(years, MonthOverflow::Clamp) {
            if candidate > other {
                years -= 1;
            }
        }

        loop {
            match self.add_years(years + 1, MonthOverflow::Clamp) {
                Ok(candidate) if candidate <= other => years += 1,
                _ => break,
            }
        }

        years
    }

    /// Signed calendar period from this date to `other`.
    pub fn diff(self, other: Self) -> Result<Period> {
        if other < self {
            return Ok(other.diff(self)?.negate());
        }

        let years = self.diff_in_years(other);
        let cursor = self.add_years(years, MonthOverflow::Clamp)?;
        let months = cursor.diff_in_months(other);
        let cursor = cursor.add_months(months, MonthOverflow::Clamp)?;
        let days = cursor.diff_in_days(other) as i32;

        Ok(Period::new(years, months, days))
    }

    pub fn format(self, pattern: &str, locale_code: &str, digits: Digits) -> Result<String> {
        format_date(&self, pattern, locale_code, digits)
    }

    pub fn to_persian_string(self, pattern: Option<&str>) -> Result<String> {
        format_date(
            &self,
            pattern.unwrap_or("yyyy/MM/dd"),
            "fa-IR",
            Digits::Persian,
        )
    }

    /// Flexible parse: YYYY-MM-DD, YYYY/MM/DD or YYYY.MM.DD (Persian/Arabic digits accepted).
    pub fn parse(input: &str) -> Result<Self> {
        parse_date_flexible(input)
    }

    /// Strict pattern parse.
    pub fn parse_format(input: &str, pattern: &str, locale_code: &str) -> Result<Self> {
        parse_date_pattern(input, pattern, locale_code)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}-{:02}-{:02}",
            pad_int(self.year, 4),
            self.month,
            self.day
        )
    }
}

impl FromStr for Date {
    type Err = crate::Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::parse(value)
    }
}

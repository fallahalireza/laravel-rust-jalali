#![allow(missing_docs)]

use crate::calendar::{gregorian_to_jdn, jdn_to_jalali};
use crate::error::{Error, Result};
use std::fmt;
use std::str::FromStr;

/// Days of the week in Persian week order (Saturday = 0 .. Friday = 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Weekday {
    Saturday = 0,
    Sunday = 1,
    Monday = 2,
    Tuesday = 3,
    Wednesday = 4,
    Thursday = 5,
    Friday = 6,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Saturday,
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Weekday::Saturday => "Saturday",
            Weekday::Sunday => "Sunday",
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
        }
    }

    pub fn from_name(name: &str) -> Result<Self> {
        match name.trim().to_lowercase().as_str() {
            "saturday" | "sat" => Ok(Weekday::Saturday),
            "sunday" | "sun" => Ok(Weekday::Sunday),
            "monday" | "mon" => Ok(Weekday::Monday),
            "tuesday" | "tue" => Ok(Weekday::Tuesday),
            "wednesday" | "wed" => Ok(Weekday::Wednesday),
            "thursday" | "thu" => Ok(Weekday::Thursday),
            "friday" | "fri" => Ok(Weekday::Friday),
            other => Err(Error::InvalidDate(format!("Unknown weekday {other:?}."))),
        }
    }

    pub fn iso_number(self) -> u8 {
        ((self as u8 + 5) % 7) + 1
    }

    pub fn from_iso_number(iso: u8) -> Result<Self> {
        if !(1..=7).contains(&iso) {
            return Err(Error::InvalidDate(format!(
                "ISO weekday must be between 1 and 7, got {iso}."
            )));
        }
        Self::from_u8((iso + 1) % 7)
    }

    pub fn plus(self, days: i32) -> Self {
        let value = ((self as i32 + days) % 7 + 7) % 7;
        Self::from_u8(value as u8).expect("weekday index is always valid")
    }

    pub fn is_weekend(self) -> bool {
        self == Weekday::Friday
    }

    pub(crate) fn from_u8(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Weekday::Saturday),
            1 => Ok(Weekday::Sunday),
            2 => Ok(Weekday::Monday),
            3 => Ok(Weekday::Tuesday),
            4 => Ok(Weekday::Wednesday),
            5 => Ok(Weekday::Thursday),
            6 => Ok(Weekday::Friday),
            _ => Err(Error::InvalidDate(format!(
                "Invalid weekday index {value}."
            ))),
        }
    }
}

impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Controls how AddMonths / AddYears resolve a day overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthOverflow {
    /// Clamp the day to the last day of the target month.
    Clamp,
    /// Roll excess days into the following months.
    Overflow,
}

impl MonthOverflow {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_lowercase().as_str() {
            "clamp" | "no-overflow" | "no_overflow" => Ok(MonthOverflow::Clamp),
            "overflow" => Ok(MonthOverflow::Overflow),
            other => Err(Error::InvalidDate(format!(
                "Unknown month overflow mode {other:?}."
            ))),
        }
    }
}

/// Digit script for formatted numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digits {
    Latin,
    Persian,
    Arabic,
}

impl Digits {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_lowercase().as_str() {
            "latin" | "en" | "ascii" | "english" => Ok(Digits::Latin),
            "persian" | "fa" | "farsi" => Ok(Digits::Persian),
            "arabic" | "arabic-indic" | "arabic_indic" | "ar" => Ok(Digits::Arabic),
            other => Err(Error::InvalidDate(format!(
                "Unknown digit style {other:?}."
            ))),
        }
    }
}

/// A signed calendar period. All components share the same sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    pub years: i32,
    pub months: i32,
    pub days: i32,
}

impl Period {
    pub fn new(years: i32, months: i32, days: i32) -> Self {
        Self {
            years,
            months,
            days,
        }
    }

    pub fn is_zero(self) -> bool {
        self.years == 0 && self.months == 0 && self.days == 0
    }

    pub fn negate(self) -> Self {
        Self {
            years: -self.years,
            months: -self.months,
            days: -self.days,
        }
    }
}

impl fmt::Display for Period {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}y {}m {}d", self.years, self.months, self.days)
    }
}

/// A proleptic Gregorian civil date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Gregorian {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Gregorian {
    pub fn new(year: i32, month: i32, day: i32) -> Result<Self> {
        if !(1..=12).contains(&month) || day < 1 || day > Self::days_in_month(year, month) as i32 {
            return Err(Error::InvalidDate(format!(
                "Invalid Gregorian date: {year}-{month:02}-{day:02}."
            )));
        }
        Ok(Self {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    pub fn days_in_month(year: i32, month: i32) -> u8 {
        match month {
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    pub fn to_jdn(self) -> i64 {
        gregorian_to_jdn(self.year, self.month as i32, self.day as i32)
    }

    pub fn to_jalali(self) -> Result<crate::Date> {
        let (year, month, day) = jdn_to_jalali(self.to_jdn())?;
        crate::Date::new(year, month, day)
    }
}

impl fmt::Display for Gregorian {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Gregorian {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        let parts: Vec<&str> = value.split('-').collect();
        if parts.len() != 3 {
            return Err(Error::InvalidDate(format!(
                "Invalid Gregorian date {value:?}."
            )));
        }
        let year = parts[0]
            .parse::<i32>()
            .map_err(|_| Error::InvalidDate(format!("Invalid Gregorian date {value:?}.")))?;
        let month = parts[1]
            .parse::<i32>()
            .map_err(|_| Error::InvalidDate(format!("Invalid Gregorian date {value:?}.")))?;
        let day = parts[2]
            .parse::<i32>()
            .map_err(|_| Error::InvalidDate(format!("Invalid Gregorian date {value:?}.")))?;
        Self::new(year, month, day)
    }
}

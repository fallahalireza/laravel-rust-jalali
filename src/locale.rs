#![allow(missing_docs)]

use crate::error::{Error, Result};
use crate::locales::{LOCALES, LocaleData};
use crate::types::{Digits, Weekday};

/// Default locale used when none is specified.
pub const DEFAULT_LOCALE: &str = "fa-IR";

/// A handle to one of the built-in locales (fa-IR, fa-AF, en).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale(pub(crate) &'static LocaleData);

pub fn get_locale(code: &str) -> Result<Locale> {
    let code = if code.trim().is_empty() {
        DEFAULT_LOCALE
    } else {
        code
    };

    let key = code.trim().to_lowercase().replace('_', "-");
    let canonical = match key.as_str() {
        "fa" | "fa-ir" => "fa-IR",
        "fa-af" => "fa-AF",
        "en" | "en-us" | "en-gb" => "en",
        _ => return Err(Error::InvalidLocale(code.to_string())),
    };

    LOCALES
        .iter()
        .find(|locale| locale.code == canonical)
        .map(Locale)
        .ok_or_else(|| Error::InvalidLocale(code.to_string()))
}

impl Locale {
    pub fn code(self) -> &'static str {
        self.0.code
    }

    pub fn label(self) -> &'static str {
        self.0.label
    }

    pub fn direction(self) -> &'static str {
        self.0.direction
    }

    pub fn is_rtl(self) -> bool {
        self.0.direction == "rtl"
    }

    pub fn month_name(self, month: i32) -> Result<&'static str> {
        if !(1..=12).contains(&month) {
            return Err(Error::InvalidDate(format!(
                "Month must be between 1 and 12, got {month}."
            )));
        }
        Ok(self.0.months[(month - 1) as usize])
    }

    pub fn month_short_name(self, month: i32) -> Result<&'static str> {
        if !(1..=12).contains(&month) {
            return Err(Error::InvalidDate(format!(
                "Month must be between 1 and 12, got {month}."
            )));
        }
        Ok(self.0.months_short[(month - 1) as usize])
    }

    pub fn weekday_name(self, weekday: Weekday) -> &'static str {
        self.0.weekdays[weekday as usize]
    }

    pub fn weekday_short_name(self, weekday: Weekday) -> &'static str {
        self.0.weekdays_short[weekday as usize]
    }

    pub fn weekday_narrow_name(self, weekday: Weekday) -> &'static str {
        self.0.weekdays_narrow[weekday as usize]
    }

    pub fn month_by_name(self, name: &str) -> Option<i32> {
        let needle = normalize_name(name);

        for (index, label) in self.0.months.iter().enumerate() {
            if normalize_name(label) == needle {
                return Some(index as i32 + 1);
            }
        }

        for (index, label) in self.0.months_short.iter().enumerate() {
            if normalize_name(label) == needle {
                return Some(index as i32 + 1);
            }
        }

        None
    }

    pub fn weekday_by_name(self, name: &str) -> Option<Weekday> {
        let needle = normalize_name(name);

        for weekday in Weekday::ALL {
            for candidate in [
                self.weekday_name(weekday),
                self.weekday_short_name(weekday),
                self.weekday_narrow_name(weekday),
            ] {
                if normalize_name(candidate) == needle {
                    return Some(weekday);
                }
            }
        }

        None
    }

    pub fn digits_style(self) -> Digits {
        Digits::parse(self.0.digits).unwrap_or(Digits::Latin)
    }

    pub fn am_marker(self) -> &'static str {
        self.0.am
    }

    pub fn pm_marker(self) -> &'static str {
        self.0.pm
    }

    pub fn week_start(self) -> Weekday {
        self.first_weekday()
    }

    pub fn first_weekday(self) -> Weekday {
        Weekday::from_name(self.0.week_start).unwrap_or(Weekday::Saturday)
    }
}

// ---------------------------------------------------------------------------
// Digit conversion and text normalisation
// ---------------------------------------------------------------------------

pub(crate) fn digit_char(digits: Digits, value: u8) -> char {
    let code = match digits {
        Digits::Latin => '0' as u32 + value as u32,
        Digits::Persian => '۰' as u32 + value as u32,
        Digits::Arabic => '٠' as u32 + value as u32,
    };
    char::from_u32(code).expect("valid digit code point")
}

/// Convert ASCII digits in `value` to the requested digit script.
pub fn convert_digits(value: &str, target: Digits) -> String {
    if target == Digits::Latin {
        return value.to_string();
    }

    value
        .chars()
        .map(|c| match c {
            '0'..='9' => digit_char(target, (c as u8) - b'0'),
            other => other,
        })
        .collect()
}

/// Convert Persian and Arabic-Indic digits to ASCII digits.
pub fn normalize_digits(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            '۰'..='۹' => char::from_u32('0' as u32 + (c as u32 - '۰' as u32)).unwrap(),
            '٠'..='٩' => char::from_u32('0' as u32 + (c as u32 - '٠' as u32)).unwrap(),
            other => other,
        })
        .collect()
}

pub(crate) fn normalize_letters(value: &str) -> String {
    value
        .chars()
        .filter_map(|c| match c {
            'ي' | 'ى' => Some('ی'),
            'ك' => Some('ک'),
            'ـ' | '\u{200c}' => None,
            other => Some(other),
        })
        .collect()
}

pub(crate) fn normalize_input(value: &str) -> String {
    normalize_letters(&normalize_digits(value.trim()))
}

pub(crate) fn normalize_name(value: &str) -> String {
    let normalized = normalize_letters(value.trim());
    normalized
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn pad_int(value: i32, width: usize) -> String {
    if value < 0 {
        format!("-{:0width$}", value.unsigned_abs(), width = width)
    } else {
        format!("{:0width$}", value, width = width)
    }
}

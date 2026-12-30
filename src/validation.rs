use laravel::validation::{Field, RuleError, ValidationRule};

use crate::date::Date;
use crate::datetime::DateTime;
use crate::format::parse_date_pattern;

const MESSAGE_INVALID_DATE: &str = "The :attribute field must be a valid Jalali date.";
const MESSAGE_INVALID_DATETIME: &str = "The :attribute field must be a valid Jalali datetime.";
const MESSAGE_INVALID_FORMAT: &str = "The :attribute field does not match the Jalali date format.";

/// Validation rule for a flexible Jalali date string (YYYY-MM-DD, YYYY/MM/DD or YYYY.MM.DD).
#[derive(Debug, Clone, Copy, Default)]
pub struct JalaliDate;

impl ValidationRule for JalaliDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if Date::parse(value).is_ok() => Ok(()),
            _ => Err(field.reject(MESSAGE_INVALID_DATE)),
        }
    }
}

/// Validation rule for a flexible Jalali date-time string.
#[derive(Debug, Clone, Copy, Default)]
pub struct JalaliDateTime;

impl ValidationRule for JalaliDateTime {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(value) if DateTime::parse(value, None).is_ok() => Ok(()),
            _ => Err(field.reject(MESSAGE_INVALID_DATETIME)),
        }
    }
}

/// Validation rule for a Jalali date matching a strict pattern.
#[derive(Debug, Clone, Default)]
pub struct JalaliFormat {
    pattern: String,
    locale: Option<String>,
}

impl JalaliFormat {
    /// Creates a format rule, for example `JalaliFormat::new("yyyy/MM/dd")`.
    pub fn new(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            locale: None,
        }
    }

    /// Sets the locale used for localized month and weekday names.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
}

impl ValidationRule for JalaliFormat {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.and_then(|value| value.as_str()) else {
            return Err(field.reject(MESSAGE_INVALID_FORMAT));
        };

        let locale = self.locale.as_deref().unwrap_or("fa-IR");

        match parse_date_pattern(value, &self.pattern, locale) {
            Ok(_) => Ok(()),
            Err(_) => Err(field.reject(MESSAGE_INVALID_FORMAT)),
        }
    }
}

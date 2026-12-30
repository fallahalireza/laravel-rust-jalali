use std::fmt;

use crate::config::Config;
use crate::date::Date;
use crate::datetime::DateTime;
use crate::error::Result;
use crate::locale::{Locale, get_locale};
use crate::types::Digits;

/// An injectable service initialized from the application's final package settings.
#[derive(Clone, Copy)]
pub struct Service {
    locale: Locale,
    digits: Digits,
}

impl fmt::Debug for Service {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Service")
            .field("locale", &self.locale.code())
            .field("digits", &self.digits)
            .finish()
    }
}

impl Default for Service {
    fn default() -> Self {
        Self {
            locale: get_locale("fa-IR").expect("fa-IR is a built-in locale"),
            digits: Digits::Latin,
        }
    }
}

impl Service {
    /// Builds a service from package settings, validating the locale and digit style.
    pub fn from_config(config: &Config) -> Result<Self> {
        let locale = get_locale(&config.locale)?;
        let digits = Digits::parse(&config.digits)?;

        Ok(Self { locale, digits })
    }

    /// Returns the configured locale.
    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// Returns the configured digit style.
    pub fn digits(&self) -> Digits {
        self.digits
    }

    /// Formats a Jalali date using the configured locale and digits.
    pub fn format_date(&self, date: Date, pattern: &str) -> Result<String> {
        date.format(pattern, self.locale.code(), self.digits)
    }

    /// Formats a Jalali date-time using the configured locale and digits.
    pub fn format_datetime(&self, date_time: &DateTime, pattern: &str) -> Result<String> {
        date_time.format(pattern, self.locale.code(), self.digits)
    }

    /// Formats a date-time with an explicit locale and digit style.
    pub fn format_datetime_with(
        &self,
        date_time: &DateTime,
        pattern: &str,
        locale: Locale,
        digits: Digits,
    ) -> Result<String> {
        date_time.format(pattern, locale.code(), digits)
    }
}

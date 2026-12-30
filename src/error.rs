#![allow(missing_docs)]

use std::fmt;

/// All errors returned by this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Invalid date or time components.
    InvalidDate(String),
    /// Jalali year outside -61..3177 (or JDN outside the supported range).
    UnsupportedYear(i32),
    /// Input could not be parsed.
    Parse {
        input: String,
        pattern: Option<String>,
        reason: String,
    },
    /// Malformed or unsupported format pattern.
    InvalidPattern { pattern: String, reason: String },
    /// Unknown locale code.
    InvalidLocale(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidDate(message) => write!(f, "{message}"),
            Error::UnsupportedYear(year) => write!(
                f,
                "Jalali year {year} is outside the supported range (-61 to 3177)."
            ),
            Error::Parse {
                input,
                pattern,
                reason,
            } => match pattern {
                Some(pattern) => {
                    write!(
                        f,
                        "Unable to parse input {input:?} with pattern {pattern:?}: {reason}."
                    )
                }
                None => write!(f, "Unable to parse input {input:?}: {reason}."),
            },
            Error::InvalidPattern { pattern, reason } => {
                write!(f, "Invalid date pattern {pattern:?}: {reason}.")
            }
            Error::InvalidLocale(code) => {
                write!(
                    f,
                    "Unknown locale {code:?}. Supported locales: fa-IR, fa-AF, en."
                )
            }
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn invalid_date(message: impl Into<String>) -> Error {
    Error::InvalidDate(message.into())
}

pub(crate) fn parse_error(input: &str, pattern: Option<&str>, reason: impl Into<String>) -> Error {
    Error::Parse {
        input: input.to_string(),
        pattern: pattern.map(str::to_string),
        reason: reason.into(),
    }
}

pub(crate) fn invalid_pattern(pattern: &str, reason: impl Into<String>) -> Error {
    Error::InvalidPattern {
        pattern: pattern.to_string(),
        reason: reason.into(),
    }
}

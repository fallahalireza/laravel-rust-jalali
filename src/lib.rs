//! # laravel-rust-jalali
//!
//! Jalali (Solar Hijri) calendar package for [Laravel Rust](https://laravel.com/rust).
//!
//! The crate combines a framework-independent Jalali calendar core (conversion, arithmetic,
//! formatting, parsing and timezone handling) with a native Laravel Rust package:
//!
//! - `Config` (`#[derive(Section)]`) with `JALALI_LOCALE` and `JALALI_DIGITS` environment settings.
//! - `Service` registered as a singleton and resolved through the container.
//! - MiniJinja filters `jdate`, `jdateJalali` and `jdateFa`.
//! - Validation rules `JalaliDate`, `JalaliDateTime` and `JalaliFormat`.
//! - Conversions between Jalali types and Jiff types re-exported by `laravel::time`.
//! - Embedded `en` and `fa` translations for validation messages.
//!
//! Register the package in the application:
//!
//! ```
//! use laravel_rust_jalali::service_provider;
//!
//! let provider = service_provider();
//! # let _ = provider;
//! ```

#![warn(missing_docs)]

/// Solar Hijri calendar arithmetic and JDN conversions.
pub mod calendar;
mod config;
mod convert;
mod date;
mod datetime;
/// Error and result types.
pub mod error;
/// Pattern-based formatting and parsing.
pub mod format;
mod locale;
mod locales;
mod package;
mod service;
/// Weekdays, Gregorian dates, periods and digit styles.
pub mod types;
mod validation;

pub use config::Config;
pub use date::Date;
pub use datetime::{DateTime, Zone};
pub use error::{Error, Result};
pub use locale::{Locale, get_locale};
pub use package::service_provider;
pub use service::Service;
pub use types::{Digits, Gregorian, MonthOverflow, Period, Weekday};
pub use validation::{JalaliDate, JalaliDateTime, JalaliFormat};

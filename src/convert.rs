use crate::date::Date;
use crate::datetime::DateTime;
use crate::error::{Result, invalid_date};
use laravel::time::{Timestamp, civil};

impl Date {
    /// Converts a Jiff civil date (re-exported as `laravel::time::civil::Date`) to a Jalali date.
    pub fn from_civil(value: civil::Date) -> Result<Self> {
        Self::from_gregorian(
            value.year() as i32,
            value.month() as i32,
            value.day() as i32,
        )
    }

    /// Converts this Jalali date to a Jiff civil date.
    pub fn to_civil(self) -> Result<civil::Date> {
        let gregorian = self.to_gregorian();
        let year = i16::try_from(gregorian.year)
            .map_err(|_| invalid_date("Year is outside the Jiff civil date range."))?;

        civil::Date::new(year, gregorian.month as i8, gregorian.day as i8)
            .map_err(|error| invalid_date(error.to_string()))
    }
}

impl DateTime {
    /// Converts a Jiff timestamp into a Jalali date-time in the given zone
    /// (default `Asia/Tehran`).
    pub fn from_jiff_timestamp(timestamp: Timestamp, zone: Option<crate::Zone>) -> Result<Self> {
        let instant = chrono::DateTime::<chrono::Utc>::from_timestamp(
            timestamp.as_second(),
            timestamp.subsec_nanosecond() as u32,
        )
        .ok_or_else(|| invalid_date("Timestamp is outside the supported range."))?;

        Self::from_instant(instant, zone)
    }

    /// Converts this date-time to a Jiff timestamp (the exact instant).
    pub fn to_jiff_timestamp(&self) -> Result<Timestamp> {
        Timestamp::new(self.unix(), self.nanosecond())
            .map_err(|error| invalid_date(error.to_string()))
    }
}

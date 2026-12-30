#![allow(missing_docs)]

use crate::Date;
use crate::error::{Result, invalid_date};
use crate::format::{
    format_datetime, parse_datetime_flexible, parse_datetime_pattern, parse_offset_seconds,
};
use crate::types::{Digits, Gregorian, MonthOverflow, Weekday};
use chrono::{
    DateTime as ChronoDateTime, Datelike, Duration, FixedOffset, LocalResult, NaiveDate,
    NaiveDateTime, NaiveTime, Offset, TimeZone, Timelike, Utc,
};
use chrono_tz::Tz;
use std::fmt;
use std::str::FromStr;

const DEFAULT_ZONE: Tz = chrono_tz::Asia::Tehran;

/// A timezone: either an IANA zone from chrono-tz or a fixed UTC offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Named(Tz),
    Fixed(FixedOffset),
}

impl Zone {
    pub fn default_tehran() -> Self {
        Zone::Named(DEFAULT_ZONE)
    }

    /// Parses an IANA zone name ("Asia/Tehran", "UTC", …) or a fixed offset ("+03:30", "+0330", "Z").
    pub fn parse(name: &str) -> Result<Self> {
        let trimmed = name.trim();

        if trimmed.is_empty() || trimmed == "Asia/Tehran" {
            return Ok(Self::default_tehran());
        }

        if trimmed.eq_ignore_ascii_case("UTC") || trimmed == "Z" {
            return Ok(Zone::Named(chrono_tz::UTC));
        }

        if let Some(seconds) = parse_offset_seconds(trimmed) {
            let offset = FixedOffset::east_opt(seconds)
                .ok_or_else(|| invalid_date(format!("Invalid timezone offset {trimmed:?}.")))?;

            return Ok(Zone::Fixed(offset));
        }

        trimmed
            .parse::<Tz>()
            .map(Zone::Named)
            .map_err(|_| invalid_date(format!("Unknown timezone {trimmed:?}.")))
    }

    pub(crate) fn offset_at(self, instant: ChronoDateTime<Utc>) -> FixedOffset {
        match self {
            Zone::Named(tz) => tz.offset_from_utc_datetime(&instant.naive_utc()).fix(),
            Zone::Fixed(offset) => offset,
        }
    }

    pub fn name(self) -> String {
        match self {
            Zone::Named(tz) => tz.name().to_string(),
            Zone::Fixed(offset) => crate::format::format_offset_colon(offset.local_minus_utc()),
        }
    }
}

impl fmt::Display for Zone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

/// An immutable Jalali date-time storing the exact instant and its civil components in a timezone.
#[derive(Debug, Clone)]
pub struct DateTime {
    pub(crate) instant: ChronoDateTime<Utc>,
    pub(crate) date: Date,
    pub(crate) hour: u8,
    pub(crate) minute: u8,
    pub(crate) second: u8,
    pub(crate) nanosecond: u32,
    pub(crate) zone: Zone,
}

impl PartialEq for DateTime {
    fn eq(&self, other: &Self) -> bool {
        self.instant == other.instant
    }
}

impl Eq for DateTime {}

fn pick_local(result: LocalResult<ChronoDateTime<Tz>>) -> Result<ChronoDateTime<Tz>> {
    match result {
        LocalResult::Single(dt) => Ok(dt),
        LocalResult::Ambiguous(a, b) => {
            // Post-transition offset corresponds to the later UTC instant.
            let a_utc = a.with_timezone(&Utc);
            let b_utc = b.with_timezone(&Utc);
            Ok(if a_utc <= b_utc { b } else { a })
        }
        LocalResult::None => Err(invalid_date("Non-existent local time.")),
    }
}

fn resolve_named(tz: Tz, naive: NaiveDateTime) -> Result<ChronoDateTime<Tz>> {
    match tz.from_local_datetime(&naive) {
        LocalResult::None => {
            // DST gap: shift forward by the gap duration (offset after - offset before).
            let before = tz
                .offset_from_utc_datetime(&(naive - Duration::hours(24)))
                .fix();
            let after = tz
                .offset_from_utc_datetime(&(naive + Duration::hours(24)))
                .fix();
            let shift = after.local_minus_utc() - before.local_minus_utc();

            if shift <= 0 {
                return Err(invalid_date("Non-existent local time."));
            }

            pick_local(tz.from_local_datetime(&(naive + Duration::seconds(shift as i64))))
        }
        other => pick_local(other),
    }
}

impl DateTime {
    /// Wall-clock constructor. Non-existent local times are shifted forward and ambiguous
    /// local times resolve to the post-transition offset.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        year: i32,
        month: i32,
        day: i32,
        hour: i32,
        minute: i32,
        second: i32,
        nanosecond: i32,
        zone: Option<Zone>,
    ) -> Result<Self> {
        let date = Date::new(year, month, day)?;
        Self::from_date(date, hour, minute, second, nanosecond, zone)
    }

    pub fn from_date(
        date: Date,
        hour: i32,
        minute: i32,
        second: i32,
        nanosecond: i32,
        zone: Option<Zone>,
    ) -> Result<Self> {
        from_wall(
            date,
            hour,
            minute,
            second,
            nanosecond,
            zone.unwrap_or_else(Zone::default_tehran),
        )
    }

    /// Preserves the exact instant and converts it into `zone` (default Asia/Tehran).
    pub fn from_instant(instant: ChronoDateTime<Utc>, zone: Option<Zone>) -> Result<Self> {
        Self::from_resolved(instant, zone.unwrap_or_else(Zone::default_tehran))
    }

    pub fn from_unix(seconds: i64, zone: Option<Zone>) -> Result<Self> {
        let instant = ChronoDateTime::<Utc>::from_timestamp(seconds, 0)
            .ok_or_else(|| invalid_date("Invalid Unix timestamp."))?;

        Self::from_instant(instant, zone)
    }

    pub fn now(zone: Option<Zone>) -> Result<Self> {
        Self::from_instant(Utc::now(), zone)
    }

    pub(crate) fn from_resolved(instant: ChronoDateTime<Utc>, zone: Zone) -> Result<Self> {
        let offset = zone.offset_at(instant.clone());
        let local = instant.with_timezone(&offset);
        let gregorian = Gregorian::new(local.year(), local.month() as i32, local.day() as i32)?;
        let date = gregorian.to_jalali()?;

        Ok(Self {
            instant,
            date,
            hour: local.hour() as u8,
            minute: local.minute() as u8,
            second: local.second() as u8,
            nanosecond: local.nanosecond(),
            zone,
        })
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn hour(&self) -> i32 {
        self.hour as i32
    }

    pub fn minute(&self) -> i32 {
        self.minute as i32
    }

    pub fn second(&self) -> i32 {
        self.second as i32
    }

    pub fn nanosecond(&self) -> i32 {
        self.nanosecond as i32
    }

    pub fn zone(&self) -> Zone {
        self.zone
    }

    pub fn instant(&self) -> ChronoDateTime<Utc> {
        self.instant.clone()
    }

    pub fn unix(&self) -> i64 {
        self.instant.timestamp()
    }

    pub fn offset_seconds(&self) -> i32 {
        self.zone.offset_at(self.instant.clone()).local_minus_utc()
    }

    pub fn with_zone(&self, zone: Zone) -> Result<Self> {
        Self::from_resolved(self.instant.clone(), zone)
    }

    pub fn with_date(&self, date: Date) -> Result<Self> {
        from_wall(
            date,
            self.hour as i32,
            self.minute as i32,
            self.second as i32,
            self.nanosecond as i32,
            self.zone,
        )
    }

    pub fn with_time(&self, hour: i32, minute: i32, second: i32, nanosecond: i32) -> Result<Self> {
        from_wall(self.date, hour, minute, second, nanosecond, self.zone)
    }

    pub fn start_of_day(&self) -> Result<Self> {
        from_wall(self.date, 0, 0, 0, 0, self.zone)
    }

    pub fn end_of_day(&self) -> Result<Self> {
        from_wall(self.date, 23, 59, 59, 999_999_000, self.zone)
    }

    pub fn start_of_hour(&self) -> Result<Self> {
        from_wall(self.date, self.hour as i32, 0, 0, 0, self.zone)
    }

    pub fn end_of_hour(&self) -> Result<Self> {
        from_wall(self.date, self.hour as i32, 59, 59, 999_999_000, self.zone)
    }

    pub fn start_of_week(&self, week_start: Weekday) -> Result<Self> {
        let date = self.date.start_of_week(week_start)?;
        from_wall(date, 0, 0, 0, 0, self.zone)
    }

    pub fn end_of_week(&self, week_start: Weekday) -> Result<Self> {
        let date = self.date.end_of_week(week_start)?;
        from_wall(date, 23, 59, 59, 999_999_000, self.zone)
    }

    pub fn start_of_month(&self) -> Result<Self> {
        from_wall(self.date.start_of_month(), 0, 0, 0, 0, self.zone)
    }

    pub fn end_of_month(&self) -> Result<Self> {
        from_wall(
            self.date.end_of_month()?,
            23,
            59,
            59,
            999_999_000,
            self.zone,
        )
    }

    pub fn start_of_year(&self) -> Result<Self> {
        from_wall(self.date.start_of_year(), 0, 0, 0, 0, self.zone)
    }

    pub fn end_of_year(&self) -> Result<Self> {
        from_wall(self.date.end_of_year()?, 23, 59, 59, 999_999_000, self.zone)
    }

    pub fn add_days(&self, days: i64) -> Result<Self> {
        let date = self.date.add_days(days)?;
        from_wall(
            date,
            self.hour as i32,
            self.minute as i32,
            self.second as i32,
            self.nanosecond as i32,
            self.zone,
        )
    }

    pub fn sub_days(&self, days: i64) -> Result<Self> {
        self.add_days(-days)
    }

    pub fn add_weeks(&self, weeks: i32) -> Result<Self> {
        self.add_days(weeks as i64 * 7)
    }

    pub fn sub_weeks(&self, weeks: i32) -> Result<Self> {
        self.add_days(-(weeks as i64) * 7)
    }

    pub fn add_months(&self, months: i32, mode: MonthOverflow) -> Result<Self> {
        let date = self.date.add_months(months, mode)?;
        from_wall(
            date,
            self.hour as i32,
            self.minute as i32,
            self.second as i32,
            self.nanosecond as i32,
            self.zone,
        )
    }

    pub fn sub_months(&self, months: i32, mode: MonthOverflow) -> Result<Self> {
        self.add_months(-months, mode)
    }

    pub fn add_years(&self, years: i32, mode: MonthOverflow) -> Result<Self> {
        let date = self.date.add_years(years, mode)?;
        from_wall(
            date,
            self.hour as i32,
            self.minute as i32,
            self.second as i32,
            self.nanosecond as i32,
            self.zone,
        )
    }

    pub fn sub_years(&self, years: i32, mode: MonthOverflow) -> Result<Self> {
        self.add_years(-years, mode)
    }

    fn add_elapsed(&self, duration: Duration) -> Result<Self> {
        Self::from_resolved(self.instant.clone() + duration, self.zone)
    }

    pub fn add_hours(&self, hours: i64) -> Result<Self> {
        self.add_elapsed(Duration::hours(hours))
    }

    pub fn sub_hours(&self, hours: i64) -> Result<Self> {
        self.add_elapsed(Duration::hours(-hours))
    }

    pub fn add_minutes(&self, minutes: i64) -> Result<Self> {
        self.add_elapsed(Duration::minutes(minutes))
    }

    pub fn sub_minutes(&self, minutes: i64) -> Result<Self> {
        self.add_elapsed(Duration::minutes(-minutes))
    }

    pub fn add_seconds(&self, seconds: i64) -> Result<Self> {
        self.add_elapsed(Duration::seconds(seconds))
    }

    pub fn sub_seconds(&self, seconds: i64) -> Result<Self> {
        self.add_elapsed(Duration::seconds(-seconds))
    }

    pub fn compare(&self, other: &Self) -> i32 {
        match self.instant.cmp(&other.instant) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }

    pub fn equal(&self, other: &Self) -> bool {
        self.instant == other.instant
    }

    pub fn before(&self, other: &Self) -> bool {
        self.instant < other.instant
    }

    pub fn before_or_equal(&self, other: &Self) -> bool {
        self.instant <= other.instant
    }

    pub fn after(&self, other: &Self) -> bool {
        self.instant > other.instant
    }

    pub fn after_or_equal(&self, other: &Self) -> bool {
        self.instant >= other.instant
    }

    pub fn is_between(&self, start: &Self, end: &Self, inclusive: bool) -> bool {
        if inclusive {
            self.after_or_equal(start) && self.before_or_equal(end)
        } else {
            self.after(start) && self.before(end)
        }
    }

    pub fn min(self, other: Self) -> Self {
        if self.compare(&other) <= 0 {
            self
        } else {
            other
        }
    }

    pub fn max(self, other: Self) -> Self {
        if self.compare(&other) >= 0 {
            self
        } else {
            other
        }
    }

    /// Signed elapsed seconds from this instant to `other` (positive when `other` is later).
    pub fn diff_in_seconds(&self, other: &Self) -> i64 {
        other.instant.timestamp() - self.instant.timestamp()
    }

    pub fn diff_in_minutes(&self, other: &Self) -> i64 {
        self.diff_in_seconds(other) / 60
    }

    pub fn diff_in_hours(&self, other: &Self) -> i64 {
        self.diff_in_seconds(other) / 3600
    }

    /// Complete elapsed 24-hour periods.
    pub fn diff_in_days(&self, other: &Self) -> i64 {
        self.diff_in_seconds(other) / 86_400
    }

    /// Difference between the civil dates, ignoring times and timezones.
    pub fn diff_in_calendar_days(&self, other: &Self) -> i64 {
        self.date.diff_in_days(other.date)
    }

    pub fn format(&self, pattern: &str, locale_code: &str, digits: Digits) -> Result<String> {
        format_datetime(self, pattern, locale_code, digits)
    }

    pub fn to_persian_string(&self, pattern: Option<&str>) -> Result<String> {
        format_datetime(
            self,
            pattern.unwrap_or("yyyy/MM/dd HH:mm"),
            "fa-IR",
            Digits::Persian,
        )
    }

    /// Canonical Jalali representation: 1403-01-01T12:30:00+03:30.
    pub fn to_jalali_string(&self) -> String {
        let fraction = if self.nanosecond > 0 {
            format!(".{:06}", self.nanosecond / 1000)
        } else {
            String::new()
        };

        format!(
            "{}T{:02}:{:02}:{:02}{}{}",
            self.date,
            self.hour,
            self.minute,
            self.second,
            fraction,
            crate::format::format_offset_colon(self.offset_seconds())
        )
    }

    pub fn to_gregorian_iso8601(&self) -> String {
        self.instant.format("%Y-%m-%dT%H:%M:%S%:z").to_string()
    }

    /// Flexible parse. `zone` is used when the input has no offset (default Asia/Tehran).
    pub fn parse(input: &str, zone: Option<Zone>) -> Result<Self> {
        parse_datetime_flexible(input, zone)
    }

    /// Strict pattern parse. `zone` is used when the pattern has no timezone token.
    pub fn parse_format(
        input: &str,
        pattern: &str,
        locale_code: &str,
        zone: Option<Zone>,
    ) -> Result<Self> {
        parse_datetime_pattern(input, pattern, locale_code, zone)
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_jalali_string())
    }
}

impl FromStr for DateTime {
    type Err = crate::Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::parse(value, None)
    }
}

fn from_wall(
    date: Date,
    hour: i32,
    minute: i32,
    second: i32,
    nanosecond: i32,
    zone: Zone,
) -> Result<DateTime> {
    if !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
        || !(0..=999_999_999).contains(&nanosecond)
    {
        return Err(invalid_date(format!(
            "Invalid time: {hour:02}:{minute:02}:{second:02}.{nanosecond:09}."
        )));
    }

    let gregorian = date.to_gregorian();
    let naive_date =
        NaiveDate::from_ymd_opt(gregorian.year, gregorian.month as u32, gregorian.day as u32)
            .ok_or_else(|| invalid_date("Invalid Gregorian date."))?;
    let naive_time =
        NaiveTime::from_hms_nano_opt(hour as u32, minute as u32, second as u32, nanosecond as u32)
            .ok_or_else(|| invalid_date("Invalid time."))?;
    let naive = NaiveDateTime::new(naive_date, naive_time);

    let instant = match zone {
        Zone::Named(tz) => resolve_named(tz, naive)?.with_timezone(&Utc),
        Zone::Fixed(offset) => offset
            .from_local_datetime(&naive)
            .single()
            .ok_or_else(|| invalid_date("Invalid local time."))?
            .with_timezone(&Utc),
    };

    DateTime::from_resolved(instant, zone)
}

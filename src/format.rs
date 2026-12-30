#![allow(missing_docs)]

use crate::Date;
use crate::calendar::{assert_supported_year, is_valid_date, jalali_to_jdn, weekday_from_jdn};
use crate::datetime::{DateTime, Zone};
use crate::error::{Result, invalid_date, invalid_pattern, parse_error};
use crate::locale::{Locale, convert_digits, get_locale, normalize_input, normalize_name, pad_int};
use crate::types::{Digits, Weekday};
use chrono::FixedOffset;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Token {
    pub literal: bool,
    pub value: String,
}

const SUPPORTED_TOKENS: [&str; 27] = [
    "y", "yy", "yyyy", "M", "MM", "MMM", "MMMM", "d", "dd", "E", "EEE", "EEEE", "H", "HH", "h",
    "hh", "m", "mm", "s", "ss", "S", "SS", "SSS", "SSSS", "SSSSS", "SSSSSS", "a",
];

const EXTRA_TOKENS: [&str; 3] = ["z", "Z", "X"];

pub(crate) fn is_supported_token(token: &str) -> bool {
    SUPPORTED_TOKENS.contains(&token) || EXTRA_TOKENS.contains(&token)
}

pub(crate) fn tokenize(pattern: &str) -> Result<Vec<Token>> {
    let bytes = pattern.as_bytes();
    let mut tokens = Vec::new();
    let mut literal = String::new();
    let mut i = 0;

    while i < bytes.len() {
        let byte = bytes[i];

        if byte == b'\'' {
            i += 1;
            let mut closed = false;

            while i < bytes.len() {
                if bytes[i] == b'\'' {
                    if i + 1 < bytes.len() && bytes[i + 1] == b'\'' {
                        literal.push('\'');
                        i += 2;
                        continue;
                    }
                    closed = true;
                    i += 1;
                    break;
                }

                let ch = pattern[i..].chars().next().expect("valid UTF-8 boundary");
                literal.push(ch);
                i += ch.len_utf8();
            }

            if !closed {
                return Err(invalid_pattern(pattern, "unterminated quoted literal"));
            }

            continue;
        }

        if byte.is_ascii_alphabetic() {
            if !literal.is_empty() {
                tokens.push(Token {
                    literal: true,
                    value: std::mem::take(&mut literal),
                });
            }

            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }

            for part in split_run(&pattern[start..i], pattern)? {
                tokens.push(Token {
                    literal: false,
                    value: part.to_string(),
                });
            }

            continue;
        }

        let ch = pattern[i..].chars().next().expect("valid UTF-8 boundary");
        literal.push(ch);
        i += ch.len_utf8();
    }

    if !literal.is_empty() {
        tokens.push(Token {
            literal: true,
            value: literal,
        });
    }

    Ok(tokens)
}

fn split_run<'a>(run: &'a str, pattern: &str) -> Result<Vec<&'a str>> {
    if is_supported_token(run) {
        return Ok(vec![run]);
    }

    let bytes = run.as_bytes();
    if bytes.iter().all(|b| *b == bytes[0]) {
        return Err(invalid_pattern(
            pattern,
            format!("unsupported token {run:?}"),
        ));
    }

    let mut parts = Vec::new();
    let mut remaining = run;

    while !remaining.is_empty() {
        let max_len = remaining.len().min(6);
        let mut matched = None;

        for length in (1..=max_len).rev() {
            let candidate = &remaining[..length];
            if is_supported_token(candidate) {
                matched = Some(candidate);
                break;
            }
        }

        let Some(part) = matched else {
            return Err(invalid_pattern(
                pattern,
                format!("unsupported token {remaining:?}"),
            ));
        };

        parts.push(part);
        remaining = &remaining[part.len()..];
    }

    Ok(parts)
}

/// Format a date with the pattern language. An empty `locale_code` means fa-IR.
pub fn format_date(
    date: &Date,
    pattern: &str,
    locale_code: &str,
    digits: Digits,
) -> Result<String> {
    let locale = get_locale(locale_code)?;
    format_with(*date, None, pattern, locale, digits)
}

/// Format a date-time with the pattern language. An empty `locale_code` means fa-IR.
pub fn format_datetime(
    date_time: &DateTime,
    pattern: &str,
    locale_code: &str,
    digits: Digits,
) -> Result<String> {
    let locale = get_locale(locale_code)?;
    format_with(date_time.date(), Some(date_time), pattern, locale, digits)
}

fn format_with(
    date: Date,
    date_time: Option<&DateTime>,
    pattern: &str,
    locale: Locale,
    digits: Digits,
) -> Result<String> {
    let tokens = tokenize(pattern)?;
    let mut result = String::new();

    for token in &tokens {
        if token.literal {
            result.push_str(&token.value);
            continue;
        }

        result.push_str(&format_token(
            &token.value,
            date,
            date_time,
            pattern,
            locale,
            digits,
        )?);
    }

    Ok(result)
}

fn format_token(
    token: &str,
    date: Date,
    date_time: Option<&DateTime>,
    pattern: &str,
    locale: Locale,
    digits: Digits,
) -> Result<String> {
    let conv = |value: String| convert_digits(&value, digits);

    let value = match token {
        "y" => conv(date.year().to_string()),
        "yy" => {
            let sign = if date.year() < 0 { "-" } else { "" };
            conv(format!("{sign}{:02}", date.year().unsigned_abs() % 100))
        }
        "yyyy" => conv(pad_int(date.year(), 4)),
        "M" => conv(date.month().to_string()),
        "MM" => conv(pad_int(date.month(), 2)),
        "MMM" => locale.month_short_name(date.month())?.to_string(),
        "MMMM" => locale.month_name(date.month())?.to_string(),
        "d" => conv(date.day().to_string()),
        "dd" => conv(pad_int(date.day(), 2)),
        "E" => locale.weekday_narrow_name(date.weekday()).to_string(),
        "EEE" => locale.weekday_short_name(date.weekday()).to_string(),
        "EEEE" => locale.weekday_name(date.weekday()).to_string(),
        "a" | "H" | "HH" | "h" | "hh" | "m" | "mm" | "s" | "ss" | "z" | "Z" | "X" => {
            let Some(dt) = date_time else {
                return Err(invalid_pattern(
                    pattern,
                    format!("token {token:?} requires a datetime value"),
                ));
            };

            match token {
                "a" => {
                    if dt.hour() < 12 {
                        locale.0.am.to_string()
                    } else {
                        locale.0.pm.to_string()
                    }
                }
                "H" => conv(dt.hour().to_string()),
                "HH" => conv(pad_int(dt.hour() as i32, 2)),
                "h" | "hh" => {
                    let mut hour12 = dt.hour() % 12;
                    if hour12 == 0 {
                        hour12 = 12;
                    }
                    if token == "h" {
                        conv(hour12.to_string())
                    } else {
                        conv(pad_int(hour12 as i32, 2))
                    }
                }
                "m" => conv(dt.minute().to_string()),
                "mm" => conv(pad_int(dt.minute() as i32, 2)),
                "s" => conv(dt.second().to_string()),
                "ss" => conv(pad_int(dt.second() as i32, 2)),
                "z" => format_offset_compact(dt.offset_seconds()),
                "Z" => format_offset_colon(dt.offset_seconds()),
                "X" => {
                    let offset = dt.offset_seconds();
                    if offset == 0 {
                        "Z".to_string()
                    } else {
                        format_offset_compact(offset)
                    }
                }
                _ => unreachable!(),
            }
        }
        other if other.starts_with('S') && other.len() <= 6 => {
            let Some(dt) = date_time else {
                return Err(invalid_pattern(
                    pattern,
                    format!("token {other:?} requires a datetime value"),
                ));
            };
            let fraction = format!("{:06}", dt.nanosecond() / 1000);
            conv(fraction[..other.len()].to_string())
        }
        other => {
            return Err(invalid_pattern(
                pattern,
                format!("unsupported token {other:?}"),
            ));
        }
    };

    Ok(value)
}

pub(crate) fn format_offset_colon(offset_seconds: i32) -> String {
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let absolute = offset_seconds.abs();
    format!("{sign}{:02}:{:02}", absolute / 3600, (absolute % 3600) / 60)
}

pub(crate) fn format_offset_compact(offset_seconds: i32) -> String {
    let sign = if offset_seconds < 0 { '-' } else { '+' };
    let absolute = offset_seconds.abs();
    format!("{sign}{:02}{:02}", absolute / 3600, (absolute % 3600) / 60)
}

// ---------------------------------------------------------------------------
// Parsing helpers
// ---------------------------------------------------------------------------

fn take_digits(remaining: &str, min: usize, max: usize) -> Option<(String, &str)> {
    let bytes = remaining.as_bytes();
    let mut count = 0;

    while count < max && count < bytes.len() && bytes[count].is_ascii_digit() {
        count += 1;
    }

    if count < min {
        return None;
    }

    Some((remaining[..count].to_string(), &remaining[count..]))
}

fn alternatives(names: &[String]) -> Vec<String> {
    let mut values: Vec<String> = names.iter().map(|name| normalize_name(name)).collect();
    values.sort_by(|a, b| b.len().cmp(&a.len()));
    values.dedup();
    values
}

fn match_alternatives<'a>(remaining: &'a str, options: &[String]) -> Option<(String, &'a str)> {
    for option in options {
        let option_bytes = option.as_bytes();

        if remaining.len() >= option_bytes.len()
            && remaining.as_bytes()[..option_bytes.len()].eq_ignore_ascii_case(option_bytes)
        {
            return Some((
                remaining[..option_bytes.len()].to_string(),
                &remaining[option_bytes.len()..],
            ));
        }
    }

    None
}

fn month_alternatives(locale: Locale, short: bool) -> Vec<String> {
    let mut names = Vec::with_capacity(12);

    for month in 1..=12 {
        let name = if short {
            locale.month_short_name(month).unwrap_or("")
        } else {
            locale.month_name(month).unwrap_or("")
        };
        names.push(name.to_string());
    }

    alternatives(&names)
}

fn weekday_alternatives(locale: Locale, token: &str) -> Vec<String> {
    let mut names = Vec::with_capacity(7);

    for weekday in Weekday::ALL {
        let name = match token {
            "E" => locale.weekday_narrow_name(weekday),
            "EEE" => locale.weekday_short_name(weekday),
            _ => locale.weekday_name(weekday),
        };
        names.push(name.to_string());
    }

    alternatives(&names)
}

fn ampm_alternatives(locale: Locale) -> Vec<String> {
    alternatives(&[
        locale.0.am.to_string(),
        locale.0.pm.to_string(),
        "AM".to_string(),
        "PM".to_string(),
    ])
}

fn field_for_token(token: &str, pattern: &str) -> Result<&'static str> {
    match token {
        "y" | "yyyy" => Ok("year"),
        "M" | "MM" | "MMM" | "MMMM" => Ok("month"),
        "d" | "dd" => Ok("day"),
        "E" | "EEE" | "EEEE" => Ok("weekday"),
        "H" | "HH" | "h" | "hh" => Ok("hour"),
        "m" | "mm" => Ok("minute"),
        "s" | "ss" => Ok("second"),
        "S" | "SS" | "SSS" | "SSSS" | "SSSSS" | "SSSSSS" => Ok("fraction"),
        "a" => Ok("ampm"),
        "Z" | "X" => Ok("timezone"),
        other => Err(invalid_pattern(
            pattern,
            format!("cannot parse token {other:?}"),
        )),
    }
}

fn consume_fixed_literal<'a>(remaining: &'a str, literal: &str) -> Option<&'a str> {
    let bytes = remaining.as_bytes();
    let lit = literal.as_bytes();

    if bytes.len() >= lit.len() && bytes[..lit.len()].eq_ignore_ascii_case(lit) {
        Some(&remaining[lit.len()..])
    } else {
        None
    }
}

fn consume_z_token<'a>(remaining: &'a str) -> Result<(&'a str, &'a str)> {
    let bytes = remaining.as_bytes();

    if bytes.first() == Some(&b'Z') {
        return Ok(("Z", &remaining[1..]));
    }

    if bytes.len() >= 6
        && (bytes[0] == b'+' || bytes[0] == b'-')
        && bytes[1].is_ascii_digit()
        && bytes[2].is_ascii_digit()
        && bytes[3] == b':'
        && bytes[4].is_ascii_digit()
        && bytes[5].is_ascii_digit()
    {
        return Ok((&remaining[..6], &remaining[6..]));
    }

    Err(invalid_pattern("", "invalid timezone offset"))
}

fn consume_x_token<'a>(remaining: &'a str) -> Option<(&'a str, &'a str)> {
    let bytes = remaining.as_bytes();

    if bytes.first() == Some(&b'Z') {
        return Some(("Z", &remaining[1..]));
    }

    if bytes.len() >= 5
        && (bytes[0] == b'+' || bytes[0] == b'-')
        && bytes[1].is_ascii_digit()
        && bytes[2].is_ascii_digit()
    {
        if bytes.len() >= 6
            && bytes[3] == b':'
            && bytes[4].is_ascii_digit()
            && bytes[5].is_ascii_digit()
        {
            return Some((&remaining[..6], &remaining[6..]));
        }

        if bytes[3].is_ascii_digit() && bytes[4].is_ascii_digit() {
            return Some((&remaining[..5], &remaining[5..]));
        }
    }

    None
}

struct ParsedFields {
    year: i32,
    month: i32,
    day: i32,
    hour: i32,
    minute: i32,
    second: i32,
    nanosecond: i32,
    zone: Option<Zone>,
}

fn parse_pattern_fields(
    input: &str,
    pattern: &str,
    locale: Locale,
    default_zone: Zone,
) -> Result<ParsedFields> {
    let tokens = tokenize(pattern)?;
    let mut field_tokens: HashMap<&'static str, String> = HashMap::new();
    let mut has_year = false;
    let mut has_month = false;
    let mut has_day = false;
    let mut has_12h = false;
    let mut has_ampm = false;

    for token in &tokens {
        if token.literal {
            continue;
        }

        if token.value == "yy" {
            return Err(invalid_pattern(
                pattern,
                "token \"yy\" cannot be used for parsing (two-digit years are ambiguous)",
            ));
        }

        if token.value == "z" {
            return Err(invalid_pattern(pattern, "token \"z\" is format-only"));
        }

        let field = field_for_token(&token.value, pattern)?;

        if field_tokens.contains_key(field) {
            return Err(invalid_pattern(
                pattern,
                format!("duplicate field {field:?}"),
            ));
        }

        field_tokens.insert(field, token.value.clone());

        match field {
            "year" => has_year = true,
            "month" => has_month = true,
            "day" => has_day = true,
            "hour" if token.value == "h" || token.value == "hh" => has_12h = true,
            "ampm" => has_ampm = true,
            _ => {}
        }
    }

    if !has_year || !has_month || !has_day {
        return Err(invalid_pattern(
            pattern,
            "pattern must include year, month and day",
        ));
    }

    if has_12h && !has_ampm {
        return Err(invalid_pattern(
            pattern,
            "token \"h\"/\"hh\" requires token \"a\"",
        ));
    }

    if has_ampm && !has_12h {
        return Err(invalid_pattern(
            pattern,
            "token \"a\" requires token \"h\"/\"hh\"",
        ));
    }

    let normalized = normalize_input(input);
    let mut remaining = normalized.as_str();
    let mut raw_fields: HashMap<&'static str, String> = HashMap::new();

    for token in &tokens {
        if token.literal {
            remaining = consume_fixed_literal(remaining, &token.value).ok_or_else(|| {
                parse_error(input, Some(pattern), "input does not match the pattern")
            })?;
            continue;
        }

        let value = token.value.as_str();
        let field = field_for_token(value, pattern)?;
        let mismatch = || parse_error(input, Some(pattern), "input does not match the pattern");

        let matched = match value {
            "y" => {
                let (digits, rest) = take_digits(remaining, 1, 4).ok_or_else(mismatch)?;
                remaining = rest;
                digits
            }
            "yyyy" => {
                let (digits, rest) = take_digits(remaining, 4, 4).ok_or_else(mismatch)?;
                remaining = rest;
                digits
            }
            "M" | "d" | "H" | "h" | "m" | "s" => {
                let (digits, rest) = take_digits(remaining, 1, 2).ok_or_else(mismatch)?;
                remaining = rest;
                digits
            }
            "MM" | "dd" | "HH" | "hh" | "mm" | "ss" => {
                let (digits, rest) = take_digits(remaining, 2, 2).ok_or_else(mismatch)?;
                remaining = rest;
                digits
            }
            other if other.starts_with('S') && other.len() <= 6 => {
                let (digits, rest) =
                    take_digits(remaining, other.len(), other.len()).ok_or_else(mismatch)?;
                remaining = rest;
                digits
            }
            "MMM" => {
                let options = month_alternatives(locale, true);
                let (matched, rest) =
                    match_alternatives(remaining, &options).ok_or_else(mismatch)?;
                remaining = rest;
                matched
            }
            "MMMM" => {
                let options = month_alternatives(locale, false);
                let (matched, rest) =
                    match_alternatives(remaining, &options).ok_or_else(mismatch)?;
                remaining = rest;
                matched
            }
            "E" | "EEE" | "EEEE" => {
                let options = weekday_alternatives(locale, value);
                let (matched, rest) =
                    match_alternatives(remaining, &options).ok_or_else(mismatch)?;
                remaining = rest;
                matched
            }
            "a" => {
                let options = ampm_alternatives(locale);
                let (matched, rest) =
                    match_alternatives(remaining, &options).ok_or_else(mismatch)?;
                remaining = rest;
                matched
            }
            "Z" => match consume_z_token(remaining) {
                Ok((matched, rest)) => {
                    remaining = rest;
                    matched.to_string()
                }
                Err(_) => return Err(mismatch()),
            },
            "X" => match consume_x_token(remaining) {
                Some((matched, rest)) => {
                    remaining = rest;
                    matched.to_string()
                }
                None => return Err(mismatch()),
            },
            other => {
                return Err(invalid_pattern(
                    pattern,
                    format!("cannot parse token {other:?}"),
                ));
            }
        };

        raw_fields.insert(field, matched);
    }

    if !remaining.is_empty() {
        return Err(parse_error(
            input,
            Some(pattern),
            "input does not match the pattern",
        ));
    }

    let year: i32 = raw_fields["year"]
        .parse()
        .map_err(|_| parse_error(input, Some(pattern), "invalid year"))?;
    assert_supported_year(year)?;

    let month: i32 = match field_tokens["month"].as_str() {
        "M" | "MM" => raw_fields["month"]
            .parse()
            .map_err(|_| parse_error(input, Some(pattern), "invalid month"))?,
        _ => locale.month_by_name(&raw_fields["month"]).ok_or_else(|| {
            parse_error(
                input,
                Some(pattern),
                format!("unknown month name {:?}", raw_fields["month"]),
            )
        })?,
    };

    let day: i32 = raw_fields["day"]
        .parse()
        .map_err(|_| parse_error(input, Some(pattern), "invalid day"))?;

    if !is_valid_date(year, month, day) {
        return Err(parse_error(
            input,
            Some(pattern),
            format!("date {year}-{month:02}-{day:02} is not a valid Jalali date"),
        ));
    }

    if let Some(matched_weekday) = raw_fields.get("weekday") {
        let needle = normalize_name(matched_weekday);
        let weekday_token = field_tokens["weekday"].as_str();
        let mut candidates = Vec::new();

        for weekday in Weekday::ALL {
            let label = match weekday_token {
                "E" => locale.weekday_narrow_name(weekday),
                "EEE" => locale.weekday_short_name(weekday),
                _ => locale.weekday_name(weekday),
            };

            if normalize_name(label) == needle {
                candidates.push(weekday);
            }
        }

        if candidates.is_empty() {
            return Err(parse_error(
                input,
                Some(pattern),
                format!("unknown weekday name {matched_weekday:?}"),
            ));
        }

        let jdn = jalali_to_jdn(year, month, day)?;
        let derived = weekday_from_jdn(jdn);

        if !candidates.contains(&derived) {
            return Err(parse_error(
                input,
                Some(pattern),
                "weekday does not match the date",
            ));
        }
    }

    let mut hour = 0;
    let mut minute = 0;
    let mut second = 0;
    let mut nanosecond = 0;

    if let Some(hour_value) = raw_fields.get("hour") {
        let parsed: i32 = hour_value
            .parse()
            .map_err(|_| parse_error(input, Some(pattern), "invalid hour"))?;
        let hour_token = field_tokens["hour"].as_str();

        if hour_token == "H" || hour_token == "HH" {
            if !(0..=23).contains(&parsed) {
                return Err(parse_error(
                    input,
                    Some(pattern),
                    "hour must be between 0 and 23",
                ));
            }
            hour = parsed;
        } else {
            if !(1..=12).contains(&parsed) {
                return Err(parse_error(
                    input,
                    Some(pattern),
                    "12-hour value must be between 1 and 12",
                ));
            }
            let ampm = raw_fields.get("ampm").map(String::as_str).unwrap_or("");
            let ampm_norm = normalize_name(ampm);
            let is_pm = ampm_norm == normalize_name(locale.0.pm) || ampm_norm == "pm";
            hour = parsed % 12 + if is_pm { 12 } else { 0 };
        }
    }

    if let Some(value) = raw_fields.get("minute") {
        minute = value
            .parse()
            .map_err(|_| parse_error(input, Some(pattern), "invalid minute"))?;
        if !(0..=59).contains(&minute) {
            return Err(parse_error(
                input,
                Some(pattern),
                "minute must be between 0 and 59",
            ));
        }
    }

    if let Some(value) = raw_fields.get("second") {
        second = value
            .parse()
            .map_err(|_| parse_error(input, Some(pattern), "invalid second"))?;
        if !(0..=59).contains(&second) {
            return Err(parse_error(
                input,
                Some(pattern),
                "second must be between 0 and 59",
            ));
        }
    }

    if let Some(value) = raw_fields.get("fraction") {
        let mut padded = value.clone();
        while padded.len() < 6 {
            padded.push('0');
        }
        let micro: i32 = padded
            .parse()
            .map_err(|_| parse_error(input, Some(pattern), "invalid fractional second"))?;
        nanosecond = micro * 1000;
    }

    let mut zone = None;
    if let Some(offset_value) = raw_fields.get("timezone") {
        let parsed = parse_offset_seconds(offset_value).ok_or_else(|| {
            parse_error(
                input,
                Some(pattern),
                format!("invalid timezone offset {offset_value:?}"),
            )
        })?;

        if offset_value == "Z" {
            zone = Some(Zone::Named(chrono_tz::UTC));
        } else {
            zone = Some(Zone::Fixed(FixedOffset::east_opt(parsed).ok_or_else(
                || {
                    parse_error(
                        input,
                        Some(pattern),
                        format!("invalid timezone offset {offset_value:?}"),
                    )
                },
            )?));
        }
    }

    let _ = default_zone;

    Ok(ParsedFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
        nanosecond,
        zone,
    })
}

pub(crate) fn parse_offset_seconds(value: &str) -> Option<i32> {
    if value == "Z" {
        return Some(0);
    }

    let bytes = value.as_bytes();
    let mut index = 0;
    let sign = match bytes.first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    index += 1;

    if bytes.len() < index + 4 {
        return None;
    }

    let hours = parse_two_digits(&bytes[index..index + 2])?;
    index += 2;

    if bytes.get(index) == Some(&b':') {
        index += 1;
    }

    if bytes.len() != index + 2 {
        return None;
    }

    let minutes = parse_two_digits(&bytes[index..index + 2])?;

    if hours > 23 || minutes > 59 {
        return None;
    }

    Some(sign * (hours * 3600 + minutes * 60))
}

fn parse_two_digits(bytes: &[u8]) -> Option<i32> {
    if bytes.len() != 2 || !bytes[0].is_ascii_digit() || !bytes[1].is_ascii_digit() {
        return None;
    }
    Some(((bytes[0] - b'0') as i32) * 10 + (bytes[1] - b'0') as i32)
}

pub(crate) fn parse_date_prefix(normalized: &str) -> Result<(i32, i32, i32, &str)> {
    let bytes = normalized.as_bytes();
    let mut index = 0;

    let year = take_component_digits(bytes, &mut index, 1, 4)?;
    expect_separator(bytes, &mut index)?;
    let month = take_component_digits(bytes, &mut index, 1, 2)?;
    expect_separator(bytes, &mut index)?;
    let day = take_component_digits(bytes, &mut index, 1, 2)?;

    Ok((year, month, day, &normalized[index..]))
}

fn take_component_digits(bytes: &[u8], index: &mut usize, min: usize, max: usize) -> Result<i32> {
    let start = *index;
    let mut count = 0;

    while *index < bytes.len() && bytes[*index].is_ascii_digit() && count < max {
        *index += 1;
        count += 1;
    }

    if count < min {
        // Caller turns this into a ParseError with its own input/pattern context.
        return Err(invalid_date("expected digits"));
    }

    std::str::from_utf8(&bytes[start..*index])
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .ok_or_else(|| invalid_date("expected digits"))
}

fn expect_separator(bytes: &[u8], index: &mut usize) -> Result<()> {
    match bytes.get(*index) {
        Some(b'-' | b'/' | b'.') => {
            *index += 1;
            Ok(())
        }
        _ => Err(invalid_date("expected date separator")),
    }
}

pub(crate) fn parse_date_flexible(input: &str) -> Result<Date> {
    let normalized = normalize_input(input);
    let (year, month, day, rest) = parse_date_prefix(&normalized).map_err(|_| {
        parse_error(
            input,
            None,
            "expected a date in YYYY-MM-DD, YYYY/MM/DD or YYYY.MM.DD format",
        )
    })?;

    if !rest.is_empty() {
        return Err(parse_error(
            input,
            None,
            "expected a date in YYYY-MM-DD, YYYY/MM/DD or YYYY.MM.DD format",
        ));
    }

    assert_supported_year(year)?;

    if !is_valid_date(year, month, day) {
        return Err(parse_error(
            input,
            None,
            format!("date {year}-{month:02}-{day:02} is not a valid Jalali date"),
        ));
    }

    Date::new(year, month, day)
}

pub(crate) fn parse_date_pattern(input: &str, pattern: &str, locale_code: &str) -> Result<Date> {
    let locale = get_locale(locale_code)?;
    let parsed = parse_pattern_fields(input, pattern, locale, Zone::default_tehran())?;
    Date::new(parsed.year, parsed.month, parsed.day)
}

fn default_zone_or(zone: Option<Zone>) -> Zone {
    zone.unwrap_or_else(Zone::default_tehran)
}

pub(crate) fn parse_datetime_flexible(input: &str, zone: Option<Zone>) -> Result<DateTime> {
    let normalized = normalize_input(input);
    let (year, month, day, rest) = parse_date_prefix(&normalized).map_err(|_| {
        parse_error(
            input,
            None,
            "expected a Jalali date-time such as 1403-01-01 12:30:00",
        )
    })?;

    assert_supported_year(year)?;

    if !is_valid_date(year, month, day) {
        return Err(parse_error(
            input,
            None,
            format!("date {year}-{month:02}-{day:02} is not a valid Jalali date"),
        ));
    }

    let mut remaining = rest;
    let mut hour = 0;
    let mut minute = 0;
    let mut second = 0;
    let mut nanosecond = 0;
    let mut target_zone = default_zone_or(zone);

    // Optional time part introduced by T/whitespace followed by digits.
    let bytes = remaining.as_bytes();
    let mut prefix_len = 0;
    while prefix_len < bytes.len()
        && (bytes[prefix_len] == b'T' || bytes[prefix_len].is_ascii_whitespace())
    {
        prefix_len += 1;
    }

    if prefix_len > 0 && prefix_len < bytes.len() && bytes[prefix_len].is_ascii_digit() {
        remaining = &remaining[prefix_len..];
        let (hour_text, rest_after_hour) = take_digits(remaining, 1, 2).ok_or_else(|| {
            parse_error(
                input,
                None,
                "expected a Jalali date-time such as 1403-01-01 12:30:00",
            )
        })?;
        hour = hour_text.parse().unwrap_or(0);
        remaining = rest_after_hour;

        if !remaining.starts_with(':') {
            return Err(parse_error(input, None, "expected minute after hour"));
        }
        remaining = &remaining[1..];

        let (minute_text, rest_after_minute) = take_digits(remaining, 2, 2)
            .ok_or_else(|| parse_error(input, None, "expected two-digit minute"))?;
        minute = minute_text.parse().unwrap_or(0);
        remaining = rest_after_minute;

        if let Some(rest_after_colon) = remaining.strip_prefix(':') {
            let (second_text, rest_after_second) = take_digits(rest_after_colon, 2, 2)
                .ok_or_else(|| parse_error(input, None, "expected two-digit second"))?;
            second = second_text.parse().unwrap_or(0);
            remaining = rest_after_second;
        }

        if let Some(rest_after_dot) = remaining.strip_prefix('.') {
            let (fraction, rest_after_fraction) = take_digits(rest_after_dot, 1, 6)
                .ok_or_else(|| parse_error(input, None, "expected fractional second digits"))?;
            let mut padded = fraction;
            while padded.len() < 6 {
                padded.push('0');
            }
            let micro: i32 = padded.parse().unwrap_or(0);
            nanosecond = micro * 1000;
            remaining = rest_after_fraction;
        }

        remaining = remaining.trim_start();
        let ampm_options = ampm_alternatives(get_locale("fa-IR")?);

        if let Some((ampm, rest_after_ampm)) = match_alternatives(remaining, &ampm_options) {
            remaining = rest_after_ampm;
            if !(1..=12).contains(&hour) {
                return Err(parse_error(
                    input,
                    None,
                    "12-hour value must be between 1 and 12",
                ));
            }
            let ampm_name = normalize_name(&ampm);
            let pm_name = normalize_name(get_locale("fa-IR")?.0.pm);
            let is_pm = ampm_name == pm_name || ampm_name == "pm";
            hour = hour % 12 + if is_pm { 12 } else { 0 };
        } else if !(0..=23).contains(&hour) {
            return Err(parse_error(input, None, "hour must be between 0 and 23"));
        }

        if !(0..=59).contains(&minute) || !(0..=59).contains(&second) {
            return Err(parse_error(
                input,
                None,
                "minute and second must be between 0 and 59",
            ));
        }
    }

    remaining = remaining.trim_start();

    if !remaining.is_empty() {
        let parsed = parse_offset_seconds(remaining).ok_or_else(|| {
            parse_error(
                input,
                None,
                format!("invalid timezone offset {remaining:?}"),
            )
        })?;

        if remaining == "Z" {
            target_zone = Zone::Named(chrono_tz::UTC);
        } else {
            target_zone = Zone::Fixed(
                FixedOffset::east_opt(parsed)
                    .ok_or_else(|| parse_error(input, None, "invalid timezone offset"))?,
            );
        }
    }

    let date = Date::new(year, month, day)?;

    DateTime::from_date(date, hour, minute, second, nanosecond, Some(target_zone))
}

pub(crate) fn parse_datetime_pattern(
    input: &str,
    pattern: &str,
    locale_code: &str,
    zone: Option<Zone>,
) -> Result<DateTime> {
    let locale = get_locale(locale_code)?;
    let default_zone = default_zone_or(zone);
    let parsed = parse_pattern_fields(input, pattern, locale, default_zone)?;
    let date = Date::new(parsed.year, parsed.month, parsed.day)?;
    let target_zone = parsed.zone.unwrap_or(default_zone);

    DateTime::from_date(
        date,
        parsed.hour,
        parsed.minute,
        parsed.second,
        parsed.nanosecond,
        Some(target_zone),
    )
}

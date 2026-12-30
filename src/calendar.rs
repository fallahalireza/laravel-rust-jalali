#![allow(missing_docs)]

use crate::error::{Error, Result, invalid_date};
use crate::types::{Gregorian, Weekday};

pub const MIN_YEAR: i32 = -61;
pub const MAX_YEAR: i32 = 3177;

const BREAKS: [i32; 20] = [
    -61, 9, 38, 199, 426, 686, 756, 818, 1111, 1181, 1210, 1635, 2060, 2097, 2192, 2262, 2324,
    2394, 2456, 3178,
];

#[derive(Debug, Clone, Copy)]
struct JalCal {
    leap: i32,
    gy: i32,
    march: i32,
}

pub fn is_supported_year(year: i32) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year)
}

pub(crate) fn assert_supported_year(year: i32) -> Result<()> {
    if is_supported_year(year) {
        Ok(())
    } else {
        Err(Error::UnsupportedYear(year))
    }
}

fn jal_cal(jy: i32, without_leap: bool) -> Result<JalCal> {
    assert_supported_year(jy)?;

    let gy = jy + 621;
    let mut leap_j: i32 = -14;
    let mut jp = BREAKS[0];
    let mut jm;
    let mut jump = 0;
    let mut leap = 0;

    for &value in BREAKS.iter().skip(1) {
        jm = value;
        jump = jm - jp;

        if jy < jm {
            break;
        }

        leap_j += (jump / 33) * 8 + (jump % 33) / 4;
        jp = jm;
    }

    let mut n = jy - jp;
    leap_j += (n / 33) * 8 + ((n % 33) + 3) / 4;

    if jump % 33 == 4 && jump - n == 4 {
        leap_j += 1;
    }

    let leap_g = gy / 4 - ((gy / 100 + 1) * 3) / 4 - 150;
    let march = 20 + leap_j - leap_g;

    if !without_leap {
        if jump - n < 6 {
            n = n - jump + ((jump + 4) / 33) * 33;
        }

        leap = (((n + 1) % 33) - 1) % 4;

        if leap == -1 {
            leap = 4;
        }
    }

    Ok(JalCal { leap, gy, march })
}

pub fn is_leap_year(year: i32) -> Result<bool> {
    Ok(jal_cal(year, false)?.leap == 0)
}

pub fn days_in_year(year: i32) -> Result<i32> {
    Ok(if is_leap_year(year)? { 366 } else { 365 })
}

pub fn days_in_month(year: i32, month: i32) -> Result<i32> {
    assert_supported_year(year)?;

    if !(1..=12).contains(&month) {
        return Err(invalid_date(format!(
            "Month must be between 1 and 12, got {month}."
        )));
    }

    if month <= 6 {
        return Ok(31);
    }

    if month <= 11 {
        return Ok(30);
    }

    Ok(if is_leap_year(year)? { 30 } else { 29 })
}

pub fn is_valid_date(year: i32, month: i32, day: i32) -> bool {
    if !is_supported_year(year) || !(1..=12).contains(&month) || day < 1 {
        return false;
    }

    let max = match month {
        1..=6 => 31,
        7..=11 => 30,
        _ => {
            if is_leap_year(year).unwrap_or(false) {
                30
            } else {
                29
            }
        }
    };

    day <= max
}

pub fn gregorian_to_jdn(gy: i32, gm: i32, gd: i32) -> i64 {
    let d = ((gy + (gm - 8) / 6 + 100100) as i64 * 1461) / 4
        + (153 * ((gm + 9) % 12) + 2) as i64 / 5
        + gd as i64
        - 34840408;
    d - ((((gy + 100100 + (gm - 8) / 6) / 100) * 3) / 4) as i64 + 752
}

pub fn jdn_to_gregorian(jdn: i64) -> Gregorian {
    let mut j = 4 * jdn + 139361631;
    j = j + ((((4 * jdn + 183187720) / 146097) * 3) / 4) * 4 - 3908;
    let i = ((j % 1461) / 4) * 5 + 308;
    let gd = ((i % 153) / 5 + 1) as u8;
    let gm = (((i / 153) % 12) + 1) as u8;
    let gy = (j / 1461 - 100100 + (8 - gm as i64) / 6) as i32;

    Gregorian {
        year: gy,
        month: gm,
        day: gd,
    }
}

pub fn nowruz_gregorian(year: i32) -> Result<Gregorian> {
    let r = jal_cal(year, true)?;
    Ok(Gregorian {
        year: r.gy,
        month: 3,
        day: r.march as u8,
    })
}

pub fn jalali_to_jdn(year: i32, month: i32, day: i32) -> Result<i64> {
    if !is_valid_date(year, month, day) {
        assert_supported_year(year)?;
        return Err(invalid_date(format!(
            "Invalid Jalali date: {year}-{month:02}-{day:02}."
        )));
    }

    let r = jal_cal(year, true)?;

    Ok(gregorian_to_jdn(r.gy, 3, r.march) + (month - 1) as i64 * 31
        - ((month / 7) * (month - 7)) as i64
        + day as i64
        - 1)
}

pub fn jdn_to_jalali(jdn: i64) -> Result<(i32, i32, i32)> {
    let g = jdn_to_gregorian(jdn);
    let gy = g.year;
    let mut jy = gy - 621;

    if jy > MAX_YEAR {
        jy = MAX_YEAR;
    }

    if jy < MIN_YEAR {
        return Err(Error::UnsupportedYear(jy));
    }

    let r = jal_cal(jy, false)?;
    let mut k = jdn - gregorian_to_jdn(r.gy, 3, r.march);

    if k >= 0 {
        if k >= days_in_year(jy)? as i64 {
            return Err(Error::UnsupportedYear(jy + 1));
        }

        if k <= 185 {
            return Ok((jy, (1 + k / 31) as i32, (k % 31 + 1) as i32));
        }

        k -= 186;
    } else {
        jy -= 1;

        if jy < MIN_YEAR {
            return Err(Error::UnsupportedYear(jy));
        }

        k += 179;

        if r.leap == 1 {
            k += 1;
        }
    }

    Ok((jy, (7 + k / 30) as i32, (k % 30 + 1) as i32))
}

pub fn weekday_from_jdn(jdn: i64) -> Weekday {
    let index = (((jdn % 7) + 7) % 7 + 2) % 7;
    Weekday::from_u8(index as u8).expect("weekday index is always valid")
}

pub fn day_of_year(year: i32, month: i32, day: i32) -> Result<i32> {
    let current = jalali_to_jdn(year, month, day)?;
    let start = jalali_to_jdn(year, 1, 1)?;

    Ok((current - start + 1) as i32)
}

pub fn week_of_year(year: i32, month: i32, day: i32, week_start: Weekday) -> Result<i32> {
    let doy = day_of_year(year, month, day)? as i64;
    let start_jdn = jalali_to_jdn(year, 1, 1)?;
    let offset = (weekday_from_jdn(start_jdn) as i32 - week_start as i32 + 7) % 7;

    Ok(((doy - 1 + offset as i64) / 7 + 1) as i32)
}

pub fn shift_month(year: i32, month: i32, months: i32) -> (i32, i32) {
    let index = year * 12 + (month - 1) + months;
    let mut new_year = index / 12;
    let mut new_month_index = index % 12;

    if new_month_index < 0 {
        new_month_index += 12;
        new_year -= 1;
    }

    (new_year, new_month_index + 1)
}

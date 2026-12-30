//! Cross-language benchmark example for `laravel-rust-jalali`.

use laravel_rust_jalali::{Date, Digits, MonthOverflow};
use std::hint::black_box;
use std::time::Instant;

const N: usize = 100_000;

fn measure<F: FnMut(&mut i64)>(
    name: &str,
    mut f: F,
    sink: &mut i64,
    results: &mut Vec<(String, f64)>,
) {
    f(sink);
    let mut times = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        f(sink);
        times.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    results.push((name.to_string(), times[2]));
}

fn main() {
    let mut gregorian = Vec::with_capacity(N);
    for i in 0..N {
        let gy = 1900 + ((i * 37) % 201) as i32;
        let gm = 1 + ((i * 7) % 12) as i32;
        let gd = 1 + ((i * 13) % 28) as i32;
        gregorian.push((gy, gm, gd));
    }

    let mut dates = Vec::with_capacity(N);
    let mut jalali_strings = Vec::with_capacity(N);
    for &(gy, gm, gd) in &gregorian {
        let d = Date::from_gregorian(gy, gm, gd).unwrap();
        dates.push(d);
        jalali_strings.push(format!("{:04}/{:02}/{:02}", d.year(), d.month(), d.day()));
    }

    let mut sink: i64 = 0;
    let mut results = Vec::new();

    measure(
        "gregorian_to_jalali",
        |sink: &mut i64| {
            for &(gy, gm, gd) in &gregorian {
                let d = Date::from_gregorian(gy, gm, gd).unwrap();
                *sink += d.day() as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    measure(
        "jalali_to_gregorian",
        |sink: &mut i64| {
            for &d in &dates {
                *sink += d.to_gregorian().day as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    measure(
        "format",
        |sink: &mut i64| {
            for &d in &dates {
                let s = d.format("yyyy/MM/dd", "fa-IR", Digits::Latin).unwrap();
                *sink += s.len() as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    measure(
        "parse",
        |sink: &mut i64| {
            for s in &jalali_strings {
                let d = Date::parse(s).unwrap();
                *sink += d.day() as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    measure(
        "add_months",
        |sink: &mut i64| {
            for &d in &dates {
                let next = d.add_months(5, MonthOverflow::Clamp).unwrap();
                *sink += next.day() as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    measure(
        "add_days",
        |sink: &mut i64| {
            for &d in &dates {
                let next = d.add_days(100).unwrap();
                *sink += next.day() as i64;
            }
        },
        &mut sink,
        &mut results,
    );

    black_box(sink);
    println!("Rust 1.99 N={} checksum={}", N, sink);
    for (name, ms) in results {
        println!(
            "{:<22} {:>8.2} ms  {:>7.1} ns/op",
            name,
            ms,
            (ms * 1e6) / N as f64
        );
    }
}

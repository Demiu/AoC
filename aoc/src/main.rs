#![feature(
    adt_const_params,
    unsized_const_params,
    map_try_insert,
    const_trait_impl,
    const_convert,
    const_iter,
    const_ops
)]
#![allow(incomplete_features)]

use std::{
    path::{Path, PathBuf},
    time::Instant,
};

use chrono::Datelike;
use proc::run_year;
use seq_macro::seq;

mod parse;
mod traits;
mod years;

/// Usage: aoc [day] [file]
///   day:  day to run, defaults to today
///   file: input file name in input/<year>/<day>/ without .txt (e.g. bigboy),
///         or a path to a file; defaults to input
fn main() {
    let now = chrono::Local::now();
    let mut args = std::env::args().skip(1);
    let day_arg: Option<u32> = args
        .next()
        .map(|d| d.parse().expect("First argument must be a day number"));
    let file_arg = args.next();
    let file = file_arg.as_deref();

    match now.year() {
        2021 => run_year!(2021, 25),
        2022 => run_year!(2022, 05),
        2025 => run_year!(2025, 09),
        2026 => {
            use years::year2026::*;
            seq!(D in 01..=09 {
                const LAST_DAY: u32 = *[#(D,)*].last().unwrap();
                match day_arg.unwrap_or(now.day().min(LAST_DAY)) {
                    #(D => rules::run_day!(2026, D, file),)*
                    day => eprintln!("Day {day} isn't implemented"),
                }
            });
        }
        _ => println!("Either AoC didn't start this year or you're lazy"),
    }
}

pub fn read_input(year: &str, day: &str, file: Option<&str>) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("aoc crate should be inside the workspace");
    let path = match file {
        Some(f) if Path::new(f).is_file() => PathBuf::from(f),
        f => root
            .join("input")
            .join(year)
            .join(day)
            .join(format!("{}.txt", f.unwrap_or("input"))),
    };

    let start = Instant::now();
    let input =
        std::fs::read(&path).unwrap_or_else(|e| panic!("Failed to read {}: {e}", path.display()));
    println!(
        "Day {} Read ({:?}): {} bytes from {}",
        day.trim_start_matches('0'),
        start.elapsed(),
        input.len(),
        path.strip_prefix(root).unwrap_or(&path).display(),
    );
    input
}

#![feature(adt_const_params, unsized_const_params)]
#![allow(incomplete_features)]

use chrono::Datelike;
use proc::run_year;
use seq_macro::seq;

mod parse;
mod traits;
mod years;

fn main() {
    let now = chrono::Local::now();
    match now.year() {
        2021 => run_year!(2021, 25),
        2022 => run_year!(2022, 05),
        2025 => run_year!(2025, 09),
        2026 => {
            use years::year2026::*;
            seq!(D in 01..=03 {
                match now.day() {
                    #(D => { rules::run_day!(2026, D); })*
                    _ => { rules::run_day!(2026, 03); }
                }
            });
        }
        _ => println!("Either AoC didn't start this year or you're lazy"),
    }
}

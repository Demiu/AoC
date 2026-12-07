#[macro_export]
macro_rules! _run_day_part_preparsed {
    ($day:literal, $part:literal, $parsed:expr) => {{
        use paste::paste;

        paste! {
            let start = std::time::Instant::now();
            let result = [<day $day >]::[< solve_part $part>](&$parsed);
            let elapsed = start.elapsed();
            let mut result_str = format!("{:?}", result);
            if result_str.contains("\n") {
                result_str.insert(0, '\n');
            }
            println!(
                concat!(
                    "Day ",
                    $day,
                    " Part ",
                    $part,
                    " ({:?}): {}",
                ),
                elapsed,
                result_str,
            );
        }
    }};
}

#[macro_export]
macro_rules! parse_expect {
    ($from:expr) => {{
        let parsed = parse_input($from);
        parsed.expect("Failed parsing input")
    }};
    ($from:expr, $name:literal) => {{
        let parsed = parse_input($from);
        parsed.expect(concat!("Failed parsing ", $name, " input"))
    }};
    ($day:literal, $from:expr) => {{
        use paste::paste;

        paste! {
            let parsed = [<day $day>]::parse_input($from);
            parsed.expect(concat!(
                "Failed to parse input file for day ",
                $day,
            ))
        }
    }};
}

#[macro_export]
#[expect(clippy::crate_in_macro_def)]
macro_rules! run_day {
    // $file: Option<&str>, see read_input in the aoc crate's main.rs
    ($year:literal, $day:literal, $file:expr) => {{
        use rules::{_run_day_part_preparsed, parse_expect};
        let input = crate::read_input(stringify!($year), stringify!($day), $file);
        let start = std::time::Instant::now();
        let parsed = parse_expect!($day, &input);
        println!(concat!("Day ", $day, " Parse ({:?})"), start.elapsed());
        _run_day_part_preparsed!($day, 1, parsed);
        _run_day_part_preparsed!($day, 2, parsed);
    }};
}

#[macro_export]
macro_rules! make_test_for_part {
    ($part:literal, $name:ident, $input:expr, $expected:expr) => {
        paste::paste! {
            #[test]
            fn [< solve_part $part _ $name >] () {
                let parsed = rules::parse_expect!($input);
                let result = [< solve_part $part >](&parsed);
                assert_eq!(result, $expected);
            }
        }
    };
}

#[macro_export]
macro_rules! make_test_for_day {
    ($name:ident, $input:expr, $p1:expr, $p2:expr) => {
        $crate::make_test_for_part!(1, $name, $input, $p1);
        $crate::make_test_for_part!(2, $name, $input, $p2);
    };
}

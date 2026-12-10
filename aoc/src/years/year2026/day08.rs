use anyhow::{Result, anyhow};
use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, newline},
    sequence::{delimited, preceded, tuple},
};

use crate::parse::parse_unsigned;

type ParserOutput<'a> = (&'a [u8], usize, usize);
type SolverInput<'a> = ParserOutput<'a>;

pub fn parse_input(file: &'_ [u8]) -> Result<ParserOutput<'_>> {
    tuple((
        delimited(tag(b"Seed: "), alpha1, newline),
        delimited(tag(b"Password start: "), parse_unsigned, newline),
        preceded(tag(b"Password length: "), parse_unsigned),
    ))(file)
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| t.1)
}

pub fn solve_part1(input: &SolverInput) -> String {
    solve(input.0, input.1, input.2)
}

pub fn solve_part2(input: &SolverInput) -> String {
    solve(input.0, input.1 + 100_000_000_000_000, input.2)
}

fn solve(seed: &[u8], start: usize, length: usize) -> String {
    let start = start - 1;
    let mut positions: Vec<_> = (start..(start + length)).collect();
    for pos in &mut positions {
        while let (step @ 1.., step_start) = position_to_step_start(seed, *pos) {
            let position_in_step = *pos - step_start;
            let position_in_source = (step - 1) - position_in_step;
            *pos = (step - 1) + position_in_source;
        }
    }
    positions
        .into_iter()
        .map(|p| seed[p])
        .map(char::from)
        .collect()
}

// Returns step # of the position and what position it starts at
// Step start position is invalid for step 0
fn position_to_step_start(seed: &[u8], pos: usize) -> (usize, usize) {
    let mut len = seed.len();
    let mut step = 0;
    while pos >= len {
        step += 1;
        len += step;
    }
    (step, len - step)
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] =
        concat_line!("Seed: abcde", "Password start: 60", "Password length: 8",).as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(parsed, (&b"abcde"[..], 60, 8));
    }

    rules::make_test_for_day!(example, EXAMPLE, "dceacbed", "edebcaac");

    #[test]
    fn pos_to_step_test() {
        let seed = &b"abcde"[..];
        let positions: Vec<_> = (0..12).map(|p| position_to_step_start(seed, p)).collect();
        assert_eq!(
            positions,
            [
                (0, 5),
                (0, 5),
                (0, 5),
                (0, 5),
                (0, 5),
                (1, 5),
                (2, 6),
                (2, 6),
                (3, 8),
                (3, 8),
                (3, 8),
                (4, 11),
            ]
        );
    }
}

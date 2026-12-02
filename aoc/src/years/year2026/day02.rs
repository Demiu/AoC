use std::cmp::Ordering;

use anyhow::{Result, anyhow};
use itertools::fold;
use nom::{bytes::complete::{tag, take}, character::complete::{anychar, one_of}, combinator::{map, recognize}, multi::{many1, separated_list1}};

use crate::parse::parse_unsigned;

const COLORS: &[u8] = b"roygbv";
const CLEN: u32 = COLORS.len() as u32;

type ParserOutput = Vec<u8>;
type SolverInput = [u8];

pub fn parse_input(file: &[u8]) -> Option<ParserOutput> {
    let color_to_idx = |c| COLORS.iter().position(|&x| x == c).map(|i| i as u8);
    file.trim_ascii_end().into_iter().copied().map(color_to_idx).collect()
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    input.iter().map(|&c| c as u32).fold(0, |acc, c| {
        let pos = acc % CLEN;
        acc + match pos.cmp(&c) {
            Ordering::Equal => CLEN,
            Ordering::Less => c - pos,
            Ordering::Greater => CLEN + c - pos,
        }
    })
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    let counts: [_; COLORS.len()] = input.iter().fold(std::array::from_fn(|i| i as u32).map(|i| (i, 0)), |mut acc, &c| {
        acc[c as usize].1 += 1;
        acc
    });
    let state = (0, counts[0].1 * CLEN);
    counts[1..].iter().rev().copied().fold(state, |(mut idx, mut total), (pos, count)| {
        if count != 0 {
            total += (CLEN + pos - idx) % CLEN;
            total += (count - 1) * CLEN;
            idx = pos;
        }
        (idx, total)
    }).1
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!("obbvb").as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(
            parsed,
            [
                1, 4, 4, 5, 4
            ]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 16, 25);
}
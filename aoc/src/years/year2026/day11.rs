use std::{ops::RangeInclusive};

use anyhow::{Result, anyhow};
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::newline,
    combinator::{map, opt},
    multi::separated_list1,
    sequence::{pair, preceded, separated_pair, terminated},
};

use crate::{
    parse::{parse_bool, parse_signed},
    traits::Union,
};

type Rnge = RangeInclusive<i64>;
/// negate acc, n
type Op = (bool, i64);
/// if less, value
type Cond = (bool, i64);
type Instr = (Op, Option<Cond>);

type ParserOutput = Vec<Instr>;
type SolverInput = [Instr];

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let op = alt((
        map(preceded(tag(b"acc + "), parse_signed), |n| (false, n)),
        map(terminated(parse_signed, tag(b" - acc")), |n| (true, n)),
    ));
    let cond = preceded(
        tag(b" if acc "),
        separated_pair(parse_bool::<b'<', b'>'>, tag(b" "), parse_signed),
    );
    let line = preceded(tag(b"acc = "), pair(op, opt(cond)));
    separated_list1(newline, line)(file)
        .map_err(|_| anyhow!("Line parser failed"))
        .map(|t| t.1)
}

pub fn solve_part1(input: &SolverInput) -> i64 {
    input.iter().fold(2026, |acc, &instr| match instr {
        (_, Some((true, c))) if acc >= c => acc,
        (_, Some((false, c))) if acc <= c => acc,
        ((true, v), _) => v - acc,
        ((false, v), _) => acc + v,
    })
}

pub fn solve_part2(input: &SolverInput) -> i64 {
    let mut possible = vec![2026..=2026];
    for &instr in input.iter().rev() {
        let mut to_check = std::mem::take(&mut possible);
        while let Some(range) = to_check.pop() {
            if range.is_empty() {
                continue;
            }
            let new_range = match instr {
                (op, Some((less, c))) => {
                    let before = reverse_op(op, range.clone());
                    let (r1, r2) = if less {
                        (range_split(c, range).1, range_split(c, before).0)
                    } else {
                        (range_split(c + 1, range).0, range_split(c + 1, before).1)
                    };
                    possible.push(r1);
                    r2
                }
                (op, _) => reverse_op(op, range),
            };
            possible.push(new_range);
        }
        possible.sort_unstable_by_key(|r| *r.start());
        possible.dedup_by(|l, r| {
            if let Some(merged) = l.union_with(r) {
                *r = merged;
                true
            } else {
                false
            }
        });
    }
    possible.into_iter().map(|r| r.end() - r.start() + 1).sum()
}

fn reverse_op((flip, v): Op, range: Rnge) -> Rnge {
    if flip {
        range_move(v, range_negate(range))
    } else {
        range_move(-v, range)
    }
}

// `at` ends up in second range
fn range_split(at: i64, range: Rnge) -> (Rnge, Rnge) {
    let (start, end) = range.into_inner();
    (start..=(at - 1).min(end), at.max(start)..=end)
}

fn range_move(by: i64, range: Rnge) -> Rnge {
    let (start, end) = range.into_inner();
    (start + by)..=(end + by)
}

fn range_negate(range: Rnge) -> Rnge {
    let (start, end) = range.into_inner();
    (-end)..=(-start)
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!(
        "acc = acc + 48 if acc < 460",
        "acc = 1538 - acc",
        "acc = 2109 - acc if acc > 1055",
        "acc = acc + 513",
        "acc = acc + -8 if acc > 1554",
        "acc = 3937 - acc",
        "acc = 4773 - acc if acc > 2385",
        "acc = acc + 1 if acc > 2380",
        "acc = 4765 - acc if acc < 2382",
        "acc = acc + -1 if acc < 2384",
        "acc = 4769 - acc if acc < 2385",
        "acc = acc + -359",
    )
    .as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(
            parsed,
            [
                ((false, 48), Some((true, 460))),
                ((true, 1538), None),
                ((true, 2109), Some((false, 1055))),
                ((false, 513), None),
                ((false, -8), Some((false, 1554))),
                ((true, 3937), None),
                ((true, 4773), Some((false, 2385))),
                ((false, 1), Some((false, 2380))),
                ((true, 4765), Some((true, 2382))),
                ((false, -1), Some((true, 2384))),
                ((true, 4769), Some((true, 2385))),
                ((false, -359), None),
            ]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 3545, 40);
}

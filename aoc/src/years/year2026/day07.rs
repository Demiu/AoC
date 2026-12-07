use std::{collections::HashMap, hash::Hash};

use anyhow::{Result, anyhow};
use nom::{branch::alt, bytes::complete::{tag, take_while1}, character::complete::alpha1, combinator::map, multi::separated_list1, sequence::{preceded, separated_pair}};

use crate::parse::parse_signed;

type Coord = (i32, i32);
type ParserOutput<'a> = Vec<(&'a [u8], Position<'a>)>;
type SolverInput<'a> = [(&'a [u8], Position<'a>)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Position<'a> {
    Exact(Coord),
    Offset((Coord, &'a [u8])),
    Between((&'a [u8], &'a [u8])),
}

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let parse_coord = |input| take_while1(|c: u8| c.is_ascii_uppercase())(input);
    let parse_xy = |input| separated_pair(parse_signed, tag(b","), parse_signed)(input);
    let parse_exact = |input| map(preceded(tag(b"at "), parse_xy), Position::Exact)(input);
    let parse_offset = |input| map(separated_pair(parse_xy, tag(b" from "), parse_coord), Position::Offset)(input);
    let parse_between = |input| map(preceded(tag(b"between "), separated_pair(parse_coord, tag(b" and "), parse_coord)), Position::Between)(input);
    separated_list1(tag(b"\n"), separated_pair(parse_coord, tag(b" is "), alt(
        (parse_exact, parse_offset, parse_between)
    )))(file)
    .inspect_err(|e| println!("error: {:?}", e))
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| t.1.into_iter().collect())
}

pub fn solve_part1(input: &SolverInput) -> Coord {
    let mut positions: HashMap<_, _> = input.iter().cloned().collect();
    let mut stack: Vec<&[u8]> = vec![b"SHOVEL"];
    while let Some(top) = stack.pop() {
        let top_pos = *positions.get(&top).expect("Positions must be known");
        let new_pos = match top_pos {
            Position::Exact(_) => continue,
            Position::Offset(((ox, oy), from)) => {
                let Some(&Position::Exact((fx, fy))) = positions.get(from) else {
                    stack.extend([top, from]);
                    continue;
                };
                (fx + ox, fy + oy)
            },
            Position::Between((a, b)) => {
                let Some(&Position::Exact((ax, ay))) = positions.get(a) else {
                    stack.extend([top, a]);
                    continue;
                };
                let Some(&Position::Exact((bx, by))) = positions.get(b) else {
                    stack.extend([top, b]);
                    continue;
                };
                (ax.midpoint(bx), ay.midpoint(by))
            },
        };
        positions.insert(top, Position::Exact(new_pos));
    }
    let Position::Exact(pos) = positions[&b"SHOVEL"[..]] else { panic!("SHOVEL not resolved") };
    pos
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!(
        "A is at 10606,13707",
        "B is +17,-161 from A",
        "C is -91,+60 from D",
        "E is at 10379,13888",
        "G is +0,-0 from H",
        "SHOVEL is between F and C",
        "F is at 9960,13817",
        "D is between E and B",
    ).as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(parsed, [
            (&b"A"[..], Position::Exact((10606,13707))),
            (&b"B"[..], Position::Offset(((17,-161), b"A"))),
            (&b"C"[..], Position::Offset(((-91,60), b"D"))),
            (&b"E"[..], Position::Exact((10379,13888))),
            (&b"G"[..], Position::Offset(((0,0), b"H"))),
            (&b"SHOVEL"[..], Position::Between((b"F", b"C"))),
            (&b"F"[..], Position::Exact((9960,13817))),
            (&b"D"[..], Position::Between((b"E", b"B"))),
        ]);
    }

    rules::make_test_for_day!(example, EXAMPLE, (10185,13797), 25);
}

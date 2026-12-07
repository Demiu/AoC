use std::{collections::HashMap, hash::Hash, iter::once, ops::Not, thread::sleep, time::Duration};

use anyhow::{Result, anyhow};
use nom::{
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::alpha1,
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

use crate::parse::parse_signed;

type Label<'a> = &'a [u8];
type Coord = (i32, i32);
type LabelRule<'a> = (Label<'a>, usize);
type SolverInput<'a> = HashMap<Label<'a>, Vec<Position<'a>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Position<'a> {
    Exact(Coord),
    Offset((Coord, Label<'a>)),
    Between((Label<'a>, Label<'a>)),
    Extension(Label<'a>, Label<'a>),
}

pub fn parse_input(file: &[u8]) -> Result<SolverInput> {
    let parse_label = |input| take_while1(|c: u8| c.is_ascii_uppercase())(input);
    let parse_xy = |input| separated_pair(parse_signed, tag(b","), parse_signed)(input);
    let parse_exact = |input| map(preceded(tag(b"at "), parse_xy), Position::Exact)(input);
    let parse_offset = |input| {
        map(
            separated_pair(parse_xy, tag(b" from "), parse_label),
            Position::Offset,
        )(input)
    };
    let parse_between = |input| {
        map(
            preceded(
                tag(b"between "),
                separated_pair(parse_label, tag(b" and "), parse_label),
            ),
            Position::Between,
        )(input)
    };
    separated_list1(
        tag(b"\n"),
        separated_pair(
            parse_label,
            tag(b" is "),
            alt((parse_exact, parse_offset, parse_between)),
        ),
    )(file)
    .inspect_err(|e| println!("error: {:?}", e))
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| t.1.into_iter().map(|(l, rule)| (l, vec![rule])).collect())
}

pub fn solve_part1(input: &SolverInput) -> Coord {
    //let mut positions: HashMap<_, _> = input.iter().cloned().collect();
    //let mut stack: Vec<&[u8]> = vec![b"SHOVEL"];
    //while let Some(top) = stack.pop() {
    //    let top_pos = *positions.get(&top).expect("Positions must be known");
    //    let new_pos = match top_pos {
    //        Position::Exact(_) => continue,
    //        Position::Offset(((ox, oy), from)) => {
    //            let Some(&Position::Exact((fx, fy))) = positions.get(from) else {
    //                stack.extend([top, from]);
    //                continue;
    //            };
    //            (fx + ox, fy + oy)
    //        },
    //        Position::Between((a, b)) => {
    //            let Some(&Position::Exact((ax, ay))) = positions.get(a) else {
    //                stack.extend([top, a]);
    //                continue;
    //            };
    //            let Some(&Position::Exact((bx, by))) = positions.get(b) else {
    //                stack.extend([top, b]);
    //                continue;
    //            };
    //            (ax.midpoint(bx), ay.midpoint(by))
    //        },
    //        _ => continue,
    //    };
    //    positions.insert(top, Position::Exact(new_pos));
    //}
    //let Position::Exact(pos) = positions[&b"SHOVEL"[..]] else { panic!("SHOVEL not resolved") };
    //pos
    return (0, 0);
    find_position(b"SHOVEL", input.clone())
}

pub fn solve_part2(input: &SolverInput) -> Coord {
    let mut rules = input.clone();
    for (&label, rule) in input {
        match rule[0] {
            Position::Exact(_) => (),
            Position::Offset(((ox, oy), from)) => rules
                .entry(from)
                .or_default()
                .push(Position::Offset(((-ox, -oy), label))),
            Position::Between((a, b)) => {
                rules
                    .entry(a)
                    .or_default()
                    .push(Position::Extension(b, label));
                rules
                    .entry(b)
                    .or_default()
                    .push(Position::Extension(a, label));
            }
            Position::Extension(_, _) => (),
        }
    }
    find_position(b"X", rules)
}

fn find_position(of: Label, rules: HashMap<Label, Vec<Position>>) -> Coord {
    let mut rules = rules;
    let mut stack = vec![(of, 0)];
    while let Some((tgt,idx)) = stack.pop() {
        match resolve_position((tgt,idx), &rules) {
            Ok(coord) => {
                let r = rules.get_mut(tgt).unwrap();
                r[0] = Position::Exact(coord);
                r.truncate(1);
            }
            Err(Some(other)) => {
                let mut to_add = vec![
                    (tgt, idx),
                    other,
                    (tgt, idx+1)];
                to_add.retain(|lr| !stack.contains(lr));
                if to_add.len() > 1 {
                    stack.extend(to_add);
                }
            },
            Err(None) => (),
        }
        println!(
            "Stack left: {:?}",
            stack.iter().map(|&(l, i)| (str::from_utf8(l).unwrap(), i))
        );
        sleep(Duration::from_millis(10));
    }
    let Some(Position::Exact(pos)) = first_rule(of, &rules) else {
        panic!("{} not resolved", str::from_utf8(of).unwrap())
    };
    pos
}

fn resolve_position<'a>(
    (to_resolve, rule_idx): LabelRule<'a>,
    rules: &HashMap<Label, Vec<Position<'a>>>,
) -> Result<Coord, Option<LabelRule<'a>>> {
    println!(
        "=resolving position for {} with rule #{}",
        str::from_utf8(to_resolve).unwrap(),
        rule_idx
    );
    let Some(&rule) = rules.get(to_resolve).and_then(|v| v.get(rule_idx)) else {
        println!("==no such rule");
        return Err(None);
    };
    println!(
        "==Rule {} for {}: {:?}",
        rule_idx,
        str::from_utf8(to_resolve).unwrap(),
        rule
    );
    return Ok(match rule {
        Position::Exact(pos) => pos,
        Position::Offset(((ox, oy), from)) => {
            let Some(Position::Exact((fx, fy))) = first_rule(from, rules) else {
                return Err(Some((from, 0)));
            };
            (ox + fx, oy + fy)
        }
        Position::Between((a, b)) => {
            let Some(Position::Exact((ax, ay))) = first_rule(a, rules) else {
                return Err(Some((a, 0)));
            };
            let Some(Position::Exact((bx, by))) = first_rule(b, rules) else {
                return Err(Some((b, 0)));
            };
            (ax.midpoint(bx), ay.midpoint(by))
        }
        Position::Extension(a, b) => {
            let Some(Position::Exact((ax, ay))) = first_rule(a, rules) else {
                return Err(Some((a, 0)));
            };
            let Some(Position::Exact((bx, by))) = first_rule(b, rules) else {
                return Err(Some((b, 0)));
            };
            (2 * bx - ax, 2 * by - ay)
        }
    });
}

fn first_rule<'a>(of: Label, rules: &HashMap<Label, Vec<Position<'a>>>) -> Option<Position<'a>> {
    rules.get(of).and_then(|v| v.get(0)).copied()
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
    )
    .as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        let expected = HashMap::from(
            [
                (&b"A"[..], Position::Exact((10606, 13707))),
                (&b"B"[..], Position::Offset(((17, -161), b"A"))),
                (&b"C"[..], Position::Offset(((-91, 60), b"D"))),
                (&b"E"[..], Position::Exact((10379, 13888))),
                (&b"G"[..], Position::Offset(((0, 0), b"H"))),
                (&b"SHOVEL"[..], Position::Between((b"F", b"C"))),
                (&b"F"[..], Position::Exact((9960, 13817))),
                (&b"D"[..], Position::Between((b"E", b"B"))),
            ]
            .map(|(l, p)| (l, vec![p])),
        );
        assert_eq!(parsed, expected);
    }

    rules::make_test_for_day!(example, EXAMPLE, (10185, 13797), (10185, 13797));
}

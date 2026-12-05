use std::collections::{BTreeSet, HashSet};

use anyhow::{Result, anyhow};
use nom::{
    IResult,
    branch::alt,
    bytes::complete::tag,
    combinator::{map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

use crate::parse::parse_unsigned;

type ParserOutput = Vec<Button>;
type SolverInput = [Button];

type Digit = u32;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Append(Digit),
    Mul(Digit),
    Div(Digit),
    Replace(Digit, Digit),
    Octal,
    Backspace,
}

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    separated_list1(tag(b" "), parse_button)(file)
        .map_err(|_| anyhow!("Parser failed"))
        .map(|t| t.1)
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    let len = input.len();
    let permutations = input.len().pow(3);
    (0..permutations)
        .map(|i| {
            [
                input[i % len],
                input[(i / len) % len],
                input[(i / len / len) % len],
            ]
        })
        .map(|instr| instr.into_iter().fold(0, apply_button))
        .collect::<HashSet<_>>()
        .into_iter()
        .sum()
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    const MAX: u32 = 10000;
    let mut to_check = BTreeSet::from([0]);
    let mut seen = HashSet::new();
    while let Some(num) = to_check.pop_first() {
        if !seen.insert(num) {
            continue;
        }
        to_check.extend(
            input
                .iter()
                .map(|&b| apply_button(num, b))
                .filter(|&new| new < MAX),
        );
    }
    seen.into_iter().sum()
}

fn apply_button(state: u32, button: Button) -> u32 {
    match button {
        Button::Append(d) => (state * 10) + d,
        Button::Mul(d) => state * d,
        Button::Div(d) => state / d,
        Button::Replace(from, to) => {
            from_digits::<10>(iter_digits::<10>(state).map(|d| if from == d { to } else { d }))
        }
        Button::Octal => from_digits::<10>(iter_digits::<8>(state)),
        Button::Backspace => state / 10,
    }
}

fn iter_digits<const R: u32>(of: u32) -> impl Iterator<Item = u32> {
    const { assert!(R >= 2, "base must be at least 2") };
    std::iter::successors(Some(of), |&last| (last >= R).then(|| last / R)).map(|n| n % R)
}

fn from_digits<const R: u32>(digits: impl IntoIterator<Item = u32>) -> u32 {
    digits
        .into_iter()
        .zip(std::iter::successors(Some(1u32), |&last| {
            last.checked_mul(R)
        }))
        .map(|(d, place)| d * place)
        .sum()
}

fn parse_button(input: &[u8]) -> IResult<&[u8], Button> {
    delimited(
        tag(b"["),
        alt((
            value(Button::Octal, tag(b"oct")),
            value(Button::Backspace, tag(b"bksp")),
            map(preceded(tag(b"*"), parse_unsigned), Button::Mul),
            map(preceded(tag(b"/"), parse_unsigned), Button::Div),
            map(
                separated_pair(parse_unsigned, tag(b"->"), parse_unsigned),
                |(l, r)| Button::Replace(l, r),
            ),
            map(parse_unsigned, Button::Append),
        )),
        tag(b"]"),
    )(input)
}

#[cfg(test)]
mod test {
    use super::*;

    const EXAMPLE: &[u8] = "[9] [*9] [/2] [1->9] [oct] [bksp]".as_bytes();

    #[test]
    fn parse_example() {
        use Button::*;
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(
            parsed,
            [Append(9), Mul(9), Div(2), Replace(1, 9), Octal, Backspace]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 4268, 35332647);
}

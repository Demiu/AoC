use anyhow::{Result, anyhow};
use nom::{bytes::complete::tag, multi::separated_list1};

use crate::parse::parse_unsigned;

type ParserOutput = Vec<u32>;
type SolverInput = [u32];

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    separated_list1(tag(b"\n"), parse_unsigned)(file)
        .map_err(|_| anyhow!("Parser failed"))
        .map(|t| t.1)
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    let mut ordered = input.to_owned();
    ordered.sort_unstable();
    ordered
        .chunk_by(PartialEq::eq)
        .map(|chunk| (chunk[0], chunk.len()))
        .fold([(0, 0); 3], |mut state, (n, count)| {
            if state[0].1 < count {
                state[0] = (n, count);
            }
            state.sort_unstable_by_key(|&(_, c)| c);
            state
        })
        .into_iter()
        .map(|(n, _)| n)
        .product()
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!(
        "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78", "57",
        "45", "57", "76", "43", "43", "76",
    )
    .as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(
            parsed,
            [
                57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
            ]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 186276, 6);
}

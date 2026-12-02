use std::cmp::Reverse;

use anyhow::{Result, anyhow};
use nom::{bytes::complete::tag, multi::separated_list1};

use crate::parse::parse_unsigned;

// Sorted
type ParserOutput = Vec<u32>;
type SolverInput = [u32];

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    separated_list1(tag(b"\n"), parse_unsigned)(file)
        .map_err(|_| anyhow!("Parser failed"))
        .map(|mut t| {
            t.1.sort_unstable();
            t.1
        })
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    solve_generic(
        input,
        0,
        |l, r| l < r,
        |state| state.sort_unstable_by_key(|&(_, c)| c),
    )
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    solve_generic(
        input,
        input.len(),
        |l, r| l > r,
        |state| state.sort_unstable_by_key(|&(_, c)| Reverse(c)),
    )
}

fn solve_generic<C, S>(input: &SolverInput, init_count: usize, comparator: C, sort_fn: S) -> u32
where
    C: Fn(usize, usize) -> bool,
    S: Fn(&mut [(u32, usize); 3]) + Copy,
{
    input
        .chunk_by(PartialEq::eq)
        .map(|chunk| (chunk[0], chunk.len()))
        .fold([(0, init_count); 3], |mut state, (n, count)| {
            if comparator(state[0].1, count) {
                state[0] = (n, count);
            }
            sort_fn(&mut state);
            state
        })
        .into_iter()
        .map(|(n, _)| n)
        .product()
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
                43, 43, 43, 43, 43, 45, 45, 55, 57, 57, 57, 57, 57, 57, 76, 76, 76, 76, 78, 78, 78
            ]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 186276, 193050);
}

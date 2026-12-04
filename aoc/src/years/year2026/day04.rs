use anyhow::{Result, anyhow};
use nom::{bytes::complete::tag, character::complete::one_of, multi::separated_list1};

type ParserOutput<'a> = Vec<&'a [u8]>;
type SolverInput<'a> = [&'a [u8]];

pub fn parse_input(file: &[u8]) -> Option<ParserOutput<'_>> {
    Some(
        file.split(|&c| c == b'\n')
            .filter(|line| !line.is_empty())
            .collect(),
    )
}

pub fn solve_part1(input: &SolverInput) -> usize {
    input
        .iter()
        .map(|line| solve_barcode(line.iter().copied(), line.len()))
        .sum()
}

pub fn solve_part2(input: &SolverInput) -> usize {
    solve_barcode(
        input.iter().copied().flatten().copied(),
        input.iter().map(|line| line.len()).sum(),
    )
}

fn solve_barcode<I>(code: I, len: usize) -> usize
where
    I: Iterator<Item = u8> + Clone,
{
    const WC: u8 = b'?';
    (1..len)
        .find(|&sublen| {
            let mut pattern = vec![WC; sublen].into_boxed_slice();
            code.clone()
                .enumerate()
                .all(|(i, c)| match (c, &mut pattern[i % sublen]) {
                    (WC, _) => true,
                    (tgt, p @ &mut WC) => {
                        *p = tgt;
                        true
                    }
                    (tgt, p) if tgt == *p => true,
                    (_, _) => false,
                })
        })
        .unwrap_or(len)
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!(
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    )
    .as_bytes();

    rules::make_test_for_day!(example, EXAMPLE, 16, 29);
}

use anyhow::{Context, Result, anyhow};
use ndarray::Array2;
use nom::{
    bytes::complete::tag,
    multi::{many1, separated_list1},
};

use crate::parse::parse_bool;

type SolverInput = Array2<bool>;

pub fn parse_input(file: &[u8]) -> Result<SolverInput> {
    let cells = separated_list1(tag(b"\n"), many1(parse_bool::<b'#', b'.'>))(file)
        .map_err(|_| anyhow!("Failed parsing trees"))?
        .1;

    let (x, y) = (cells.len(), cells[0].len());

    Array2::from_shape_vec((x, y), cells.into_iter().flatten().collect())
        .context("Failed to create array of trees")
}

pub fn solve_part1(input: &SolverInput) -> usize {
    let (xmax, ymax) = input.dim();
    (2..=(xmax.max(ymax)))
        .into_iter()
        .flat_map(|n| input.windows((n, n)).into_iter().map(move |w| (n, w)))
        .filter(|(n, w)| w[(0, 0)] && w[(0, n - 1)] && w[(n - 1, 0)] && w[(n - 1, n - 1)])
        .count()
}

pub fn solve_part2(input: &SolverInput) -> usize {
    let (xmax, ymax) = input.dim();
    (2..=(xmax.max(ymax)))
        .into_iter()
        .flat_map(|n| input.windows((n, n)).into_iter().map(move |w| (n, w)))
        .flat_map(|(n, w)| (0..n - 1).map(move |o| (n, o, w)))
        .filter(|&(n, o, w)| {
            w[(o, 0)] && w[(0, n - 1 - o)] && w[(n - 1, o)] && w[(n - 1 - o, n - 1)]
        })
        .count()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;
    use ndarray::{ArrayView, Axis};

    use super::*;

    const EXAMPLE: &[u8] = concat_line!("#.#.#", ".....", "#.#.#", ".....", "#.#.#",).as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        for even in [0, 2, 4] {
            assert_eq!(
                parsed.index_axis(Axis(0), even),
                ArrayView::from(&[true, false, true, false, true])
            );
        }
        for odd in [1, 3] {
            assert_eq!(
                parsed.index_axis(Axis(0), odd),
                ArrayView::from(&[false, false, false, false, false])
            );
        }
    }

    rules::make_test_for_day!(example, EXAMPLE, 5, 6);
}

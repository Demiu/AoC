use anyhow::{Context, Result, anyhow};
use ndarray::Array2;
use nom::{
    bytes::complete::tag,
    multi::{many1, separated_list1},
};

use crate::parse::parse_bool;

type SolverInput = (Array2<bool>, Vec<(usize, usize)>);

pub fn parse_input(file: &[u8]) -> Result<SolverInput> {
    let cells = separated_list1(tag(b"\n"), many1(parse_bool::<b'#', b'.'>))(file)
        .map_err(|_| anyhow!("Failed parsing trees"))?
        .1;

    let (x, y) = (cells.len(), cells[0].len());

    let array = Array2::from_shape_vec((x, y), cells.into_iter().flatten().collect())
        .context("Failed to create array of trees")?;

    let positions = array
        .t()
        .indexed_iter()
        .filter_map(|((y, x), b)| b.then_some((x, y)))
        .collect();

    Ok((array, positions))
}

pub fn solve_part1(input: &SolverInput) -> usize {
    solve_generic(input, |l, r| l.1 == r.1)
}

pub fn solve_part2(input: &SolverInput) -> usize {
    solve_generic(input, |_, _| true)
}

fn solve_generic<F>(input: &SolverInput, pair_filter: F) -> usize
where
    F: Fn(&(usize, usize), &(usize, usize)) -> bool,
{
    let (_, ymax) = input.0.dim();
    input
        .1
        .iter()
        .enumerate()
        .flat_map(|(i, anchor)| input.1[i..].into_iter().map(move |other| (anchor, other)))
        .filter(|(l, r)| l.0 < r.0)
        .filter(|(l, r)| pair_filter(l, r))
        .map(|(l, r)| (l, r, (r.0 - l.0, r.1 - l.1)))
        .filter(|&(l, _, (_, dy))| l.0 >= dy)
        .filter(|&(l, _, (dx, dy))| l.1 + dx + dy < ymax)
        .filter(|&(l, _, (dx, dy))| {
            input.0[(l.0 - dy, l.1 + dx)] && input.0[(l.0 + dx - dy, l.1 + dx + dy)]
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
                parsed.0.index_axis(Axis(0), even),
                ArrayView::from(&[true, false, true, false, true])
            );
        }
        for odd in [1, 3] {
            assert_eq!(
                parsed.0.index_axis(Axis(0), odd),
                ArrayView::from(&[false, false, false, false, false])
            );
        }
        assert_eq!(
            parsed.1,
            vec![
                (0, 0),
                (2, 0),
                (4, 0),
                (0, 2),
                (2, 2),
                (4, 2),
                (0, 4),
                (2, 4),
                (4, 4)
            ]
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 5, 6);
}

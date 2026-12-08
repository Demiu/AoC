use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow};
use ndarray::{Array2, Axis, s};
use nom::{
    branch::alt,
    bytes::complete::{tag, take_while1},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

use crate::parse::parse_signed;

type Label<'a> = &'a [u8];
type Coord = (i32, i32);
type ParserOutput<'a> = Vec<(Label<'a>, Rule<'a>)>;
type SolverInput<'a> = [(Label<'a>, Rule<'a>)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule<'a> {
    Exact(Coord),
    Offset((Coord, Label<'a>)),
    Between((Label<'a>, Label<'a>)),
}

pub fn parse_input(file: &'_ [u8]) -> Result<ParserOutput<'_>> {
    let parse_label = |input| take_while1(|c: u8| c.is_ascii_uppercase())(input);
    let parse_xy = |input| separated_pair(parse_signed, tag(b","), parse_signed)(input);
    let parse_exact = |input| map(preceded(tag(b"at "), parse_xy), Rule::Exact)(input);
    let parse_offset = |input| {
        map(
            separated_pair(parse_xy, tag(b" from "), parse_label),
            Rule::Offset,
        )(input)
    };
    let parse_between = |input| {
        map(
            preceded(
                tag(b"between "),
                separated_pair(parse_label, tag(b" and "), parse_label),
            ),
            Rule::Between,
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
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| t.1)
}

pub fn solve_part1(input: &SolverInput) -> Coord {
    find_position(b"SHOVEL", input)
}

pub fn solve_part2(input: &SolverInput) -> Coord {
    find_position(b"X", input)
}

fn find_position(of: Label, rules: &SolverInput) -> Coord {
    // map labels
    let label_to_idx: HashMap<_, _> = {
        let labels: HashSet<_> = rules
            .iter()
            .flat_map(|&(l, r)| {
                let (a, b) = match r {
                    Rule::Exact(_) => (None, None),
                    Rule::Offset((_, o)) => (Some(o), None),
                    Rule::Between((a, b)) => (Some(a), Some(b)),
                };
                [Some(l), a, b].into_iter().flatten()
            })
            .collect();
        labels
            .into_iter()
            .enumerate()
            .map(|(i, l)| (l, i))
            .collect()
    };
    // make the array, two extra columns for x and y
    let variables = label_to_idx.len();
    let mut mat = Array2::<i32>::zeros((rules.len(), variables + 2));
    let (x_col, y_col) = (variables, variables + 1);
    // fill the array
    for (&(label, rule), mut row) in rules.iter().zip(mat.axis_iter_mut(Axis(0))) {
        let label_idx = label_to_idx[label];
        match rule {
            Rule::Exact((x, y)) => {
                row[label_idx] = 1;
                row[x_col] = x;
                row[y_col] = y;
            }
            Rule::Offset(((ox, oy), from)) => {
                row[label_idx] += 1;
                row[label_to_idx[from]] -= 1;
                row[x_col] = ox;
                row[y_col] = oy;
            }
            Rule::Between((a, b)) => {
                row[label_idx] += 2;
                row[label_to_idx[a]] -= 1;
                row[label_to_idx[b]] -= 1;
            }
        }
    }

    let mut pivot_row_idx = 0;
    for col_idx in 0..variables {
        // find pivot row for col_idx
        let Some(pri) = (pivot_row_idx..mat.nrows()).find(|&r| mat[[r, col_idx]] != 0) else {
            continue;
        };
        // swap the pivot to the intended pivot row
        if pri != pivot_row_idx {
            let (mut a, mut b) = mat.multi_slice_mut((s![pivot_row_idx, ..], s![pri, ..]));
            ndarray::Zip::from(&mut a)
                .and(&mut b)
                .for_each(std::mem::swap);
        }
        // mutable borrow bs
        let (mut before, rest) = mat.view_mut().split_at(Axis(0), pivot_row_idx);
        let (pivot_row, mut after) = rest.split_at(Axis(0), 1);
        // get the pivot value
        let pivot_row = pivot_row.row(0);
        let pivot_value = pivot_row[col_idx];
        // for every non-pivot row
        let non_pivot_rows = before
            .axis_iter_mut(Axis(0))
            .chain(after.axis_iter_mut(Axis(0)));
        for mut row in non_pivot_rows {
            // factor to zero out pivot's column in this row
            let factor = row[col_idx];
            if factor == 0 {
                continue;
            }
            // Equivalent to code below, but one pass
            // row *= pivot_value;
            // row.scaled_add(-factor, &pivot_row);
            ndarray::Zip::from(&mut row)
                .and(&pivot_row)
                // at the col_idx column rv is row[col_idx], which is factor
                // and p is pivot_row[col_idx], which is pivot_value
                // meaning it's equivalent to (factor * pivot_value - factor * pivot_value) aka always 0
                .for_each(|rv, p| *rv = *rv * pivot_value - factor * p);
            // Reduce the values
            let gcd = row.fold(0, |g, &v| num::integer::gcd(g, v));
            if gcd > 1 {
                row.mapv_inplace(|v| v / gcd);
            }
        }
        // This row contains the pivoted equation, advance so we don't unpivot the pivoted equations
        pivot_row_idx += 1;
    }

    let target_col = label_to_idx[of];
    // Find the row with non-zero value in target_col column
    let row = mat
        .rows()
        .into_iter()
        .find(|row| row[target_col] != 0)
        .expect("Position determinable from matrix");
    // Slice off the x and y columns and check everything else except target is 0
    assert!(
        row.slice(s![..variables])
            .indexed_iter()
            .all(|(c, &v)| c == target_col || v == 0),
        "Position depends on free variables"
    );
    // solve a*target = b*x + c*y
    let (div, x, y) = (row[target_col], row[variables], row[variables + 1]);
    assert!(x % div == 0 && y % div == 0, "Position isn't an integer");
    (x / div, y / div)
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
        assert_eq!(
            parsed,
            [
                (&b"A"[..], Rule::Exact((10606, 13707))),
                (&b"B"[..], Rule::Offset(((17, -161), b"A"))),
                (&b"C"[..], Rule::Offset(((-91, 60), b"D"))),
                (&b"E"[..], Rule::Exact((10379, 13888))),
                (&b"G"[..], Rule::Offset(((0, 0), b"H"))),
                (&b"SHOVEL"[..], Rule::Between((b"F", b"C"))),
                (&b"F"[..], Rule::Exact((9960, 13817))),
                (&b"D"[..], Rule::Between((b"E", b"B"))),
            ]
        );
    }

    rules::make_test_for_part!(1, example, EXAMPLE, (10185, 13797));
}

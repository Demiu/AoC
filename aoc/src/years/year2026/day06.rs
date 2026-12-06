use std::{
    collections::{HashMap, HashSet},
    convert::identity,
    iter::once,
};

use anyhow::{Result, anyhow};
use arrayvec::ArrayVec;
use itertools::{Either, Itertools};
use nom::{
    bytes::complete::tag,
    multi::{fold_many_m_n, separated_list1},
    sequence::{preceded, separated_pair},
};

use crate::parse::parse_unsigned;

type ParserOutput = HashMap<u32, ArrayVec<u32, 4>>;
type SolverInput = HashMap<u32, ArrayVec<u32, 4>>;

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let parse_connects = |input| {
        let (rest, first) = parse_unsigned(input)?;
        fold_many_m_n(
            0,
            3, // capacity - 1, since `first` already took one slot
            preceded(tag(b","), parse_unsigned),
            move || {
                let mut v = ArrayVec::new();
                v.push(first);
                v
            },
            |mut v, x| {
                v.push(x);
                v
            },
        )(rest)
    };

    separated_list1(
        tag(b"\n"),
        separated_pair(parse_unsigned, tag(b"-"), parse_connects),
    )(file)
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| t.1.into_iter().collect())
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    let mut connects = input.clone();
    println!("connects: {:?}", connects);
    for (&l, c) in input {
        for &c in c {
            let other = connects.entry(c).or_default();
            if !other.contains(&l) {
                other.push(l);
            }
        }
    }
    let (mut to_check, mut wrong): (HashMap<_, _>, HashSet<_>) = connects
        .iter()
        .flat_map(|(l, c)| {
            if c.len() == 4 {
                Either::Left(once(Either::Left((*l, c))))
            } else {
                Either::Right(c.iter().copied().map(Either::Right))
            }
        })
        .partition_map(identity);
    'l: loop {
        if to_check.len() == 1 {
            break 'l *to_check.keys().next().unwrap();
        }
        let mut new_wrong = HashSet::new();
        for remove in wrong {
            if let Some(connects) = to_check.remove(&remove) {
                new_wrong.extend(connects);
            }
        }
        wrong = new_wrong;
    }
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] =
        concat_line!("7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3",).as_bytes();

    //    #[test]
    //    fn parse_example() {
    //        let parsed = rules::parse_expect!(EXAMPLE, "example");
    //        assert!(parsed.iter().map(|(l, c)| (*l, c.as_slice())).eq([
    //            (7, &[8][..]),
    //            (6, &[9, 8][..]),
    //            (1, &[4, 6][..]),
    //            (5, &[7, 6, 2][..]),
    //            (9, &[2, 4][..]),
    //            (3, &[1][..]),
    //            (8, &[3][..]),
    //        ]));
    //    }

    rules::make_test_for_day!(example, EXAMPLE, 6, 25);
}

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

type AV4 = ArrayVec<u32, 4>;
type ParserOutput = HashMap<u32, AV4>;
type SolverInput = HashMap<u32, AV4>;

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let parse_connects = |input| {
        let (rest, first) = parse_unsigned(input)?;
        fold_many_m_n(
            0,
            3,
            preceded(tag(b","), parse_unsigned),
            move || {
                let mut v = AV4::new();
                v.push(first);
                v
            },
            |mut v, x| {
                v.push(x);
                v
            },
        )(rest)
    };
    let insert_not_present = |conns: &mut ParserOutput, from, to| {
        let conns = conns.entry(from).or_default();
        if !conns.contains(&to) {
            conns.push(to);
        }
    };
    let bidirectionate = |lights: Vec<(u32, AV4)>| {
        lights
            .into_iter()
            .fold(HashMap::new(), |mut conns, (us, others)| {
                others.into_iter().for_each(|other| {
                    insert_not_present(&mut conns, us, other);
                    insert_not_present(&mut conns, other, us);
                });
                conns
            })
    };

    separated_list1(
        tag(b"\n"),
        separated_pair(parse_unsigned, tag(b"-"), parse_connects),
    )(file)
    .map_err(|_| anyhow!("Parser failed"))
    .map(|t| bidirectionate(t.1))
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    let (mut to_check, mut wrong): (HashMap<_, _>, HashSet<_>) = input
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

pub fn solve_part2(input: &SolverInput) -> (u32, u32) {
    let mut known = [(47, 30), (29, 59), (56, 35)]
        .into_iter()
        .enumerate()
        .map(|(i, c)| ((i + 1) as u32, c))
        .collect();
    let mut fallbacks = input.keys().copied().cycle();
    find_position(input, &mut fallbacks, &mut known, 2026)
}

fn find_position<I>(
    input: &SolverInput,
    fallbacks: &mut I,
    known: &mut HashMap<u32, (u32, u32)>,
    to_find: u32,
) -> (u32, u32)
where
    I: Iterator<Item = u32>,
{
    let all_distances = {
        let mut dists = HashMap::new();
        let mut dist = 0;
        let mut to_check = vec![to_find];
        while !to_check.is_empty() {
            for num in std::mem::take(&mut to_check) {
                if let Ok(_) = dists.try_insert(num, dist) {
                    // TODO this does extra work cause duplicates
                    to_check.extend_from_slice(&input[&num]);
                }
            }
            dist += 1;
        }
        dists
    };
    while let Some(key) = fallbacks.next() {
        if to_find == key || known.contains_key(&key) {
            continue;
        }
        if let Some(pos) = check_position(known, &all_distances) {
            return pos;
        } else {
            let other_pos = find_position(input, fallbacks, known, key);
            known.insert(key, other_pos);
        }
    }
    panic!("find_position for {} didn't terminate", to_find);
}

fn check_position(
    known: &HashMap<u32, (u32, u32)>,
    all_distances: &HashMap<u32, u32>,
) -> Option<(u32, u32)> {
    let neg_pos_pair_it = |v: u32, d| {
        [Some(v + d), (d > 0).then(|| v.checked_sub(d)).flatten()]
            .into_iter()
            .flatten()
    };
    let distances: Vec<_> = known.iter().map(|(n, &c)| (c, all_distances[n])).collect();
    let &((cx, cy), best_dist) = distances.iter().min_by_key(|t| t.1).unwrap();
    (0..=best_dist)
        .flat_map(|dx| neg_pos_pair_it(cx, dx).map(move |x| (x, best_dist - dx)))
        .flat_map(|(x, dy)| neg_pos_pair_it(cy, dy).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            distances
                .iter()
                .all(|&((sx, sy), d)| (x.abs_diff(sx) + y.abs_diff(sy)) == d)
        })
        .exactly_one()
        .ok()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] =
        concat_line!("7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3",).as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        let mut parsed: Vec<_> = parsed.iter().map(|(&l, c)| (l, c.as_slice())).collect();
        parsed.sort_unstable_by_key(|t| t.0);
        assert_eq!(
            parsed,
            [
                (1, &[4, 6, 3][..]),
                (2, &[5, 9][..]),
                (3, &[1, 8][..]),
                (4, &[1, 9][..]),
                (5, &[7, 6, 2][..]),
                (6, &[9, 8, 1, 5][..]),
                (7, &[8, 5][..]),
                (8, &[7, 6, 3][..]),
                (9, &[6, 2, 4][..]),
            ]
        );
    }
}

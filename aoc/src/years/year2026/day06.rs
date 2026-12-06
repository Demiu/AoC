use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque}, convert::identity, fmt::format, iter::once, thread::sleep, time::Duration,
};

use anyhow::{Result, anyhow};
use arrayvec::ArrayVec;
use itertools::{Either, Itertools};
use ndarray::Array2;
use nom::{
    bytes::complete::tag,
    multi::{fold_many_m_n, separated_list1},
    sequence::{preceded, separated_pair},
};

use crate::{parse::parse_unsigned, traits::Intersect};

type AV4 = ArrayVec<u32, 4>;
type ParserOutput = HashMap<u32, AV4>;
type SolverInput = HashMap<u32, AV4>;

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let parse_connects = |input| {
        let (rest, first) = parse_unsigned(input)?;
        fold_many_m_n(
            0,
            3, // capacity - 1, since `first` already took one slot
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

pub fn solve_part2(input: &SolverInput) -> u32 {
    let side = input.len().isqrt();
    let [side_x, side_y] = [side + 56, side + 59];
    let adj_idxs = |[x, y]: [usize; 2]| {
        [
            [x.wrapping_sub(1), y],
            [x + 1, y],
            [x, y.wrapping_sub(1)],
            [x, y + 1],
        ]
        .into_iter()
        .filter(move |&[x, y]| x < side_x && y < side_y)
    };
    let mut possible: Array2<HashSet<u32>> = Array2::default((side_x, side_y));
    possible[[47, 30]] = [1].into();
    possible[[29, 59]] = [2].into();
    possible[[56, 35]] = [3].into();
    let mut to_check_sorted: BTreeMap<_, BTreeSet<_>> = [(1, [[47, 30], [29, 59], [56, 35]].into())].into();
    while let Some((l, mut to_check)) = to_check_sorted.pop_first() {
        println!("=Checking all {} values with {} possibilities: {:?}", to_check.len(), l, to_check);
        while let Some(check) = to_check.pop_first() {
        let should_print = [45..48/*, 28..30 */, 55..57].map(|r| r.contains(&check[0])).into_iter().any(identity) || 
            [29..31/*, 58..60 */, 34..36].map(|r| r.contains(&check[0])).into_iter().any(identity) || true;
        if should_print { println!("==Checking {:?}, possible: {:?}, left: {}", check, possible[check], to_check.len()); }
//        match &possible[check].clone() {
//            candidates if candidates.len() == 1 => {
//                let possible_neighbors = &input[&candidates[0]];
//                for adj_pos in adj_idxs(check) {
//                    let adj_possible = possible[adj_pos].intersect_with(possible_neighbors).unwrap_or_else(|| possible_neighbors.clone());
//                    println!("\tpossible candidates for {:?}: {:?}", adj_pos, adj_possible);
//                    possible[adj_pos] = adj_possible;
//                    to_check.push(adj_pos);
//                }
//            },
//            candidates => {
//                let possible_self = 
//            }
//        }
        let our_possible = &possible[check];
        let mut neigh_possible_from_us: HashSet<_> = our_possible.iter().flat_map(|candidate_us| input[candidate_us].iter().copied()).collect();
        for adj_pos in adj_idxs(check) {
            let adj_possible = &possible[adj_pos];
            if adj_possible.len() == 1 {
                neigh_possible_from_us.remove(adj_possible.iter().next().unwrap());
            }
        }
        if should_print { println!("==Possible from us: {:?}", neigh_possible_from_us); }
        for adj_pos in adj_idxs(check) {
            let adj_possible = &mut possible[adj_pos];
            let old_possible_len = adj_possible.len();
            if adj_possible.is_empty() {
                *adj_possible = neigh_possible_from_us.clone();
            } else if adj_possible.len() != 1 {
                adj_possible.retain(|v| neigh_possible_from_us.contains(&v));
            }
            if should_print { println!("====possible candidates for {:?}: {:?}", adj_pos, adj_possible); }
            if old_possible_len != adj_possible.len() {
                to_check_sorted.entry(adj_possible.len()).or_default().insert(adj_pos);
            }
            if adj_possible.len() == 1 && let Some(2026) = adj_possible.iter().next() {
                panic!("Found answer at {:?}", adj_pos);
            }
        }
        //if should_print { sleep(Duration::from_secs(1)); }
    }   
        println!("There are remaining:");
        for (n, c) in to_check_sorted.iter() {
            println!("  {} cases with {} possibilities: {:?}", c.len(), n, c);
        }
    }
    0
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

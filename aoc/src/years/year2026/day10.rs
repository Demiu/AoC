use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use anyhow::{Context, Result, bail, ensure};
use ndarray::Array2;

// x y
type Coords = (usize, usize);
type Grid = Array2<bool>;
type Positions = Vec<Coords>;
// walls, robots, shelters
type Region = (Grid, Positions, Positions);

type ParserOutput = Vec<Region>;
type SolverInput = [Region];

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let parse_region = |lines: &[&[u8]]| {
        let (h, w) = (lines.len(), lines[0].len());
        ensure!(
            lines.iter().all(|l| l.len() == w),
            "Region isn't rectangular"
        );
        let mut grid = Array2::from_elem((w, h), false);
        let (mut bots, mut shelters) = (vec![], vec![]);
        lines
            .iter()
            .enumerate()
            .flat_map(|(y, &line)| {
                line.iter()
                    .copied()
                    .enumerate()
                    .map(move |(x, c)| ((x, y), c))
            })
            .try_for_each(|(pos, c)| {
                match c {
                    b'.' => (),
                    b'@' => bots.push(pos),
                    b'S' => shelters.push(pos),
                    b'#' => grid[pos] = true,
                    _ => bail!("Unknown tile {:?} at {pos:?}", c as char),
                }
                Ok(())
            })?;
        Ok((grid, bots, shelters))
    };
    let lines: Vec<&[u8]> = file.split(|&c| c == b'\n').collect();
    lines
        .split(|l| l.is_empty())
        .filter(|region| !region.is_empty())
        .map(parse_region)
        .collect()
}

pub fn solve_part1(input: &SolverInput) -> usize {
    input.iter().map(|region| solve_region_p1(region)).product()
}

pub fn solve_part2(input: &SolverInput) -> usize {
    input.iter().map(|region| solve_region_p2(region)).product()
}

fn solve_region_p1(region: &Region) -> usize {
    let (grid, shelters) = (&region.0, &region.2);
    let init_bots = region.1.clone();
    let mut queue = BinaryHeap::from([Reverse((
        weight_p1(&init_bots, shelters),
        0,
        init_bots.clone(),
    ))]);
    let mut best = HashMap::from([(init_bots, 0)]);
    while let Some(Reverse((_, steps, bots))) = queue.pop() {
        if bots.is_empty() {
            return steps;
        }
        if best.get(&bots).is_some_and(|&b| b < steps) {
            continue;
        }
        let new_steps = steps + 1;
        for new_pos in (0..4).map(|d| map_pos(d, bots[0])) {
            if grid[new_pos] {
                continue;
            }
            let mut new_bots = bots.clone();
            if shelters.contains(&new_pos) {
                new_bots.swap_remove(0);
            } else {
                new_bots[0] = new_pos;
            }
            if best.get(&new_bots).is_some_and(|&b| b <= new_steps) {
                continue;
            }
            best.insert(new_bots.clone(), new_steps);
            let estimate = new_steps + weight_p1(&new_bots, shelters);
            queue.push(Reverse((estimate, new_steps, new_bots)));
        }
    }
    panic!("Couldn't solve region")
}

fn solve_region_p2(region: &Region) -> usize {
    let (grid, shelters) = (&region.0, &region.2);
    let init_bots = region.1.clone();
    let mut queue = BinaryHeap::from([Reverse((
        weight_p2(&init_bots, shelters),
        0,
        init_bots.clone(),
    ))]);
    let mut best = HashMap::from([(init_bots, 0)]);
    while let Some(Reverse((_, steps, bots))) = queue.pop() {
        let new_steps = steps + 1;
        if 0 == weight_p2(&bots, shelters) {
            println!("Solved region with {steps} steps");
            return steps;
        }
        if best.get(&bots).is_some_and(|&b| b < steps) {
            continue;
        }
        for dir in 0..4 {
            let new_bots: Vec<_> = bots
                .iter()
                .map(|&pos| (pos, map_pos(dir, pos)))
                .map(|(before, after)| if grid[after] { before } else { after })
                .collect();
            if best.get(&new_bots).is_some_and(|&b| b <= new_steps) {
                continue;
            }
            best.insert(new_bots.clone(), new_steps);
            let estimate = new_steps + weight_p2(&new_bots, shelters);
            queue.push(Reverse((estimate, new_steps, new_bots)));
        }
    }
    panic!("Couldn't solve region")
}

fn map_pos(dir: usize, (x, y): Coords) -> Coords {
    match dir {
        0 => (x + 1, y),
        1 => (x - 1, y),
        2 => (x, y + 1),
        3 => (x, y - 1),
        _ => unreachable!("There are 4 directions"),
    }
}

fn norm1_dist(lhs: &Coords, rhs: &Coords) -> usize {
    lhs.0.abs_diff(rhs.0) + lhs.1.abs_diff(rhs.1)
}

fn weight_p1(bots: &Positions, shelters: &Positions) -> usize {
    bots.iter()
        .map(|bot| {
            shelters
                .iter()
                .map(|shelter| norm1_dist(bot, shelter))
                .min()
                .unwrap()
        })
        .sum()
}

fn weight_p2(bots: &Positions, shelters: &Positions) -> usize {
    bots.iter()
        .zip(shelters.iter())
        .map(|(bot, shelter)| norm1_dist(bot, shelter))
        .max()
        .unwrap()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE_PARSE: &[u8] = concat_line!(
        "###################",
        "#@#...#@....#@....#",
        "#.#.#.#.###.#.#####",
        "#...#.#.#.#.#.#...#",
        "#.#####.#.#.#.#.#.#",
        "#....S#...#S#...#S#",
        "###################",
    )
    .as_bytes();
    const EXAMPLE_MULTI: &[u8] = concat_line!(
        "###################",
        "#@#...#@....#@....#",
        "#.#.#.#.###.#.#####",
        "#...#.#.#.#.#.#...#",
        "#.#####.#.#.#.#.#.#",
        "#....S#...#S#...#S#",
        "###################",
        "",
        "#########################",
        "#@..#.#@....#@..#.#@....#",
        "#.###.#.#####.#.#.#####.#",
        "#.....#.#...#.#.#.#.#...#",
        "#####.#.#.###.###.#.#.###",
        "#....S#....S#....S#....S#",
        "#########################",
        "",
        "#########################",
        "#@..#...#@....#.#@......#",
        "#.#.#.#.#.#####.#.#.#####",
        "#.#...#.#.#.....#.#.....#",
        "#.#######.#.###.#.#####.#",
        "#...#...#.#...#.#.#...#.#",
        "#.#.#.###.###.#.#.###.#.#",
        "#.#....S#.....#S#...#..S#",
        "#########################",
    )
    .as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE_PARSE, "example");
        let [(walls, bots, shelters)] = &parsed[..] else {
            panic!("Expected exactly one region, got {}", parsed.len());
        };
        assert_eq!(bots, &[(1, 1), (7, 1), (13, 1)]);
        assert_eq!(shelters, &[(5, 5), (11, 5), (17, 5)]);
        // walls is indexed [x, y], transpose to get the picture's rows
        let rendered = walls
            .t()
            .rows()
            .into_iter()
            .map(|row| {
                row.iter()
                    .map(|&wall| if wall { '#' } else { '.' })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        // the example with robots and shelters as empty paths
        let expected = std::str::from_utf8(EXAMPLE_PARSE)
            .unwrap()
            .replace(['@', 'S'], ".");
        assert_eq!(rendered, expected);
    }

    rules::make_test_for_day!(example, EXAMPLE_MULTI, 48384, 11424);
}

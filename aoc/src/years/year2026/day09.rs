use std::{
    iter::{Sum, once, repeat_n},
    ops::{BitAnd, BitOr, Not},
};

use anyhow::{Context, Result, anyhow};
use bimap::BiHashMap;
use itertools::Itertools;
use ndarray::{Array2, s};

type ParserOutput = Array2<Conns>;
type SolverInput = ParserOutput;

// x y
type Coords = (usize, usize);
type LineEnd = (Coords, Dir);
type Lines = BiHashMap<LineEnd, LineEnd>;
// [up, down, left, right]
type Neigh = [Conns; 4];

// Single direction: up 0 down 1 left 2 right 3
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
struct Dir(u8);
// Bitmask of directions: up 1 down 2 left 4 right 8
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Conns(u8);

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
    let lines: Vec<_> = file
        .split(|&c| c == b'\n')
        .filter(|s| !s.is_empty())
        .collect();
    let Some(width @ 1..) = lines.first().copied().map(<[_]>::len) else {
        return Err(anyhow!("Empty circuit"));
    };
    let height = lines.len();
    let get_conn = |b| {
        [b".|LJ", b".|F7", b".-7J", b".-FL"]
            .iter()
            .enumerate()
            .filter_map(|t| t.1.contains(&b).then_some::<Dir>(t.0.into()))
            .sum()
    };
    let z = Conns::NON;
    let iter = repeat_n(z, width + 2)
        .chain(lines.into_iter().flat_map(|s| {
            once(z)
                .chain(s.iter().copied().map(get_conn))
                .chain(once(z))
        }))
        .chain(repeat_n(z, width + 2));

    Array2::from_shape_vec((height + 2, width + 2), iter.collect()).context("Failed to build array")
}

pub fn solve_part1(input: &SolverInput) -> usize {
    let mut board = input.clone();
    let mut lines = initial_lines(&board);
    fill_obvious(&mut board, &mut lines);
    get_board_print_time(&board)
}

pub fn solve_part2(input: &SolverInput) -> usize {
    let mut board = input.clone();
    let mut lines = initial_lines(&board);
    while !lines.is_empty() {
        fill_obvious(&mut board, &mut lines);
        fill_unobvious(&mut board, &mut lines);
    }
    get_board_print_time(&board)
}

fn initial_lines(board: &SolverInput) -> Lines {
    let mut lines = Default::default();
    for pos in iter_non_edge(board) {
        let c = board[[pos.1, pos.0]];
        if c.conn_count() == 2 {
            merge_into_lines(&mut lines, c, pos);
        }
    }
    lines
}

fn merge_into_lines(lines: &mut Lines, c: Conns, pos: Coords) {
    let (d1, d2) = c
        .iter_dirs()
        .collect_tuple()
        .expect("Attempting to merge conns with more than two directions into lines");
    // Flipped LineEnds for c
    let [flipped1, flipped2] = [d1, d2].map(|d| flip_end((pos, d)));

    let o1 = take_line(lines, flipped1);
    if o1 == Some(flipped2) {
        // Same line
        return;
    }
    let o2 = take_line(lines, flipped2);

    let [a, b] = match [o1, o2] {
        // new line
        [None, None] => [(pos, d1), (pos, d2)],
        // Extending a line
        [Some(other), None] => [other, (pos, d2)],
        [None, Some(other)] => [other, (pos, d1)],
        // Joining two lines
        [Some(o1), Some(o2)] => [o1, o2],
    };
    lines.insert(a, b);
}

// Removes the line `end` belongs to, returns its other end
fn take_line(lines: &mut Lines, end: LineEnd) -> Option<LineEnd> {
    lines
        .remove_by_left(&end)
        .map(|(_, r)| r)
        .or_else(|| lines.remove_by_right(&end).map(|(l, _)| l))
}

fn fill_obvious(board: &mut SolverInput, lines: &mut Lines) {
    while fill_obvious_pass(board, lines) {}
}

fn fill_obvious_pass(board: &mut SolverInput, lines: &mut Lines) -> bool {
    let mut changed = false;
    for pos in iter_non_edge(board) {
        let (c, neigh) = extract_plus(board, pos);
        // Already decided
        if c.conn_count() < 3 {
            continue;
        }

        *c = possible_conns(neigh);
        // only two places to connect to -> forced connection
        if c.conn_count() == 2 {
            merge_into_lines(lines, *c, pos);
            changed = true;
            continue;
        }

        let non_dots = !ambiguous_neighs(neigh);
        // connected to two non-dots -> forced connection
        let desired = *c & non_dots;
        if desired.conn_count() == 2 {
            *c = desired;
            merge_into_lines(lines, *c, pos);
            changed = true;
            continue;
        }
    }
    changed
}

fn fill_unobvious(board: &mut SolverInput, lines: &mut Lines) {
    while fill_unobvious_pass(board, lines) {}
}

fn fill_unobvious_pass(board: &mut SolverInput, lines: &mut Lines) -> bool {
    let mut changed = false;
    let snapshot: Vec<_> = lines.iter().map(|(&a, &b)| [a, b]).collect();
    for [end1, end2] in snapshot {
        // Handled in previous pass
        if lines.get_by_left(&end1) != Some(&end2) {
            continue;
        }
        // The ambiguous spaces outside the line
        let [pos1, pos2] = [end1, end2].map(|e| flip_end(e).0);
        let Some(dir) = Dir::direct_between(pos1, pos2) else {
            continue;
        };
        for (pos, dir) in [(pos1, dir), (pos2, dir.flip())] {
            let (c, neigh) = extract_plus(board, pos);
            // Already decided
            if c.conn_count() < 3 {
                continue;
            }
            let possible_without_closing = *c & possible_conns(neigh) & !Conns::from(dir);
            if possible_without_closing.conn_count() == 2 {
                *c = possible_without_closing;
                merge_into_lines(lines, *c, pos);
                changed = true;
            }
        }
    }
    changed
}

// Returns (current, neightbours)
fn extract_plus(board: &mut SolverInput, pos: Coords) -> (&mut Conns, Neigh) {
    let (x, y) = pos;
    let [c, u, d, l, r] = {
        let (c, u, d, l, r) = board.multi_slice_mut((
            s![y, x],
            s![y - 1, x],
            s![y + 1, x],
            s![y, x - 1],
            s![y, x + 1],
        ));
        [c, u, d, l, r].map(|v| v.into_scalar())
    };
    (c, [*u, *d, *l, *r])
}

fn possible_conns(neigh: Neigh) -> Conns {
    check_neigh(neigh, |dir, n| n.has_dir(dir.flip()))
}

fn ambiguous_neighs(neigh: Neigh) -> Conns {
    check_neigh(neigh, |_, n| n.conn_count() > 2)
}

fn check_neigh<P>(neigh: Neigh, pred: P) -> Conns
where
    P: Fn(Dir, Conns) -> bool,
{
    neigh
        .into_iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let d = Dir::from(i);
            pred(d, n).then_some(d)
        })
        .sum()
}

fn get_board_print_time(board: &SolverInput) -> usize {
    board.slice(s![1..-1, 1..-1]).indexed_iter().map(|((y, x), &c)| match c {
        Conns::PIP => 2,
        Conns::DSH => 3,
        Conns::EFF => 5,
        Conns::SVN => 7,
        Conns::ELL => 11,
        Conns::JAY => 13,
        _ => 0,
    } as usize * (1 + y + x*1000)).sum()
}

fn iter_non_edge(board: &SolverInput) -> impl Iterator<Item = Coords> + use<> {
    let (h, w) = board.dim();
    (1..(h - 1)).flat_map(move |y| (1..(w - 1)).map(move |x| (x, y)))
}

fn flip_end((pos, dir): LineEnd) -> LineEnd {
    (dir.move_pos(pos), dir.flip())
}

impl Dir {
    const UP: Self = 0.into();
    const DOWN: Self = 1.into();
    const LEFT: Self = 2.into();
    const RIGHT: Self = 3.into();

    fn flip(self) -> Self {
        // dir XOR 1 - maps up <-> down, left <-> right
        Self(self.0 ^ 1)
    }

    fn move_pos(self, (x, y): Coords) -> (usize, usize) {
        match self {
            Self::UP => (x, y - 1),
            Self::DOWN => (x, y + 1),
            Self::LEFT => (x - 1, y),
            Self::RIGHT => (x + 1, y),
            _ => unreachable!("There are four lights! Uhh I mean directions"),
        }
    }

    fn iter_all() -> impl Iterator<Item = Self> {
        [Self::UP, Self::DOWN, Self::LEFT, Self::RIGHT].into_iter()
    }

    fn direct_between(from: Coords, to: Coords) -> Option<Self> {
        Self::iter_all().find(|d| d.move_pos(from) == to)
    }
}

impl Conns {
    const NON: Self = Self(0);
    const PIP: Self = Dir::UP | Dir::DOWN;
    const JAY: Self = Dir::UP | Dir::LEFT;
    const ELL: Self = Dir::UP | Dir::RIGHT;
    const SVN: Self = Dir::DOWN | Dir::LEFT;
    const EFF: Self = Dir::DOWN | Dir::RIGHT;
    const DSH: Self = Dir::LEFT | Dir::RIGHT;
    const ALL: Self = Self::PIP | Self::DSH;

    fn has_dir(self, dir: Dir) -> bool {
        (self & dir.into()).0 != 0
    }

    fn conn_count(self) -> u8 {
        self.0.count_ones() as u8
    }

    fn iter_dirs(self) -> impl Iterator<Item = Dir> {
        Dir::iter_all().filter(move |&d| self.has_dir(d))
    }
}

const impl From<usize> for Dir {
    fn from(value: usize) -> Self {
        debug_assert!(value < 4, "There are only 4 directions");
        Self(value as u8)
    }
}

impl TryFrom<Conns> for Dir {
    type Error = Conns;

    fn try_from(value: Conns) -> Result<Self, Self::Error> {
        if value.0.is_power_of_two() && value.0 < 16 {
            Ok(Dir(value.0.trailing_zeros() as u8))
        } else {
            Err(value)
        }
    }
}

const impl BitOr for Dir {
    type Output = Conns;

    fn bitor(self, rhs: Self) -> Self::Output {
        Conns::from(self) | rhs.into()
    }
}

const impl From<Dir> for Conns {
    fn from(value: Dir) -> Self {
        Self(1 << value.0)
    }
}

const impl BitOr for Conns {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

const impl BitAnd for Conns {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

const impl Not for Conns {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0 & Self::ALL.0)
    }
}

impl Sum<Dir> for Conns {
    fn sum<I: Iterator<Item = Dir>>(iter: I) -> Self {
        iter.map(Self::from).sum()
    }
}

impl Sum for Conns {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Conns::NON, |acc, x| acc | x)
    }
}

impl std::fmt::Display for Conns {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match *self {
            Conns::NON => '#',
            Conns::ALL => '.',
            Conns::EFF => '┌',
            Conns::SVN => '┐',
            Conns::ELL => '└',
            Conns::JAY => '┘',
            Conns::PIP => '│',
            Conns::DSH => '─',
            _ => '?',
        };
        c.fmt(f)
    }
}

#[expect(dead_code)]
fn print_board(board: &SolverInput) {
    // skip the padding, inside it 0 is '#'
    for row in board.slice(s![1..-1, 1..-1]).rows() {
        let line: String = row.iter().map(ToString::to_string).collect();
        println!("{line}");
    }
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;
    use itertools::Itertools;

    use super::*;

    const PARSE_EXAMPLE: &[u8] =
        concat_line!("...#..", "......", "F...F.", "L..7..", "......", "...#..",).as_bytes();
    const EXAMPLE_TINY: &[u8] = concat_line!("F-7", "|#|", "L-J",).as_bytes();
    const EXAMPLE_MID: &[u8] = concat_line!(
        "..........",
        ".|.F..|...",
        "..|....-..",
        "...L.F-..J",
        "L...#...-.",
        ".....-...|",
        "..7#L..|..",
        "|.........",
        "..||..-.-.",
        "..........",
    )
    .as_bytes();

    #[test]
    fn check_dir_flip() {
        for [a, b] in [[Dir::UP, Dir::DOWN], [Dir::LEFT, Dir::RIGHT]] {
            assert_eq!(a, b.flip());
            assert_eq!(b, a.flip());
        }
    }

    #[test]
    fn check_conns_not() {
        let to_check = [
            [Conns::JAY, Conns::EFF],
            [Conns::ELL, Conns::SVN],
            [Conns::DSH, Conns::PIP],
        ];
        for [a, b] in to_check {
            assert_eq!(a, !b);
            assert_eq!(b, !a);
        }
    }

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(PARSE_EXAMPLE, "example");
        let rendered = parsed
            .rows()
            .into_iter()
            .map(|r| r.iter().join(""))
            .join("\n");
        assert_eq!(
            rendered,
            concat_line!(
                "########",
                "#...#..#",
                "#......#",
                "#┌...┌.#",
                "#└..┐..#",
                "#......#",
                "#...#..#",
                "########",
            )
        );
    }

    rules::make_test_for_part!(1, example_tiny, EXAMPLE_TINY, 50104);
    rules::make_test_for_part!(1, example_mid, EXAMPLE_MID, 1853455);
    rules::make_test_for_part!(2, example_mid, EXAMPLE_MID, 2663193);
}

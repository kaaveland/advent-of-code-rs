use anyhow::Context;
use fxhash::FxHashMap;
use std::collections::VecDeque;
use Dir::*;
use Tile::*;

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
enum Dir {
    Above,
    Left,
    Right,
    Below,
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq)]
enum Tile {
    SF = 1,
    S7 = 2,
    SL = 4,
    SJ = 8,
    SV = 16,
    SH = 32,
    O = 64,
}

impl Tile {
    #[inline(always)]
    const fn mask(&self) -> u8 {
        *self as u8
    }
}

impl Dir {
    #[inline(always)]
    const fn mask(&self) -> u8 {
        match self {
            Above => SL.mask() | SJ.mask() | SV.mask(),
            Below => SF.mask() | S7.mask() | SV.mask(),
            Left => S7.mask() | SJ.mask() | SH.mask(),
            Right => SL.mask() | SF.mask() | SH.mask(),
        }
    }
    fn opposite(&self) -> Dir {
        match self {
            Above => Below,
            Left => Right,
            Right => Left,
            Below => Above,
        }
    }
}

type Possibilities = u8;

const ALL: Possibilities = SF.mask() | S7.mask() | SL.mask() | SJ.mask() | SV.mask() | SH.mask();

#[inline(always)]
fn is_possible(shape: Tile, possibilities: Possibilities) -> bool {
    shape as u8 & possibilities > 0
}

#[inline(always)]
fn impossible(possibilities: Possibilities) -> bool {
    possibilities.count_ones() == 0
}

#[inline(always)]
fn could_connect(possibilities: Possibilities, dir: Dir) -> bool {
    dir.mask() & possibilities > 0
}

#[inline(always)]
fn must_connect(possibilities: Possibilities, dir: Dir) -> bool {
    // no possibility that exists doesn't connect in dir
    possibilities & !dir.mask() == 0
}

#[inline(always)]
fn is_determined(possibilities: Possibilities) -> bool {
    possibilities.count_ones() == 1
}

#[derive(Debug, Clone)]
struct Grid {
    grid: FxHashMap<(i32, i32), Possibilities>,
}

fn parse(s: &str) -> Grid {
    let grid = s
        .lines()
        .filter(|l| !l.is_empty())
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars().enumerate().filter_map(move |(x, ch)| {
                let content = match ch {
                    '.' => Some(ALL),
                    '|' => Some(SV.mask()),
                    '-' => Some(SH.mask()),
                    'F' => Some(SF.mask()),
                    '7' => Some(S7.mask()),
                    'L' => Some(SL.mask()),
                    'J' => Some(SJ.mask()),
                    '#' => None,
                    _ => panic!("Unexpected {ch}"),
                };
                content.map(move |p| ((x as i32, y as i32), p))
            })
        })
        .collect();
    Grid { grid }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Narrowing {
    Reduction,
    Conflict,
    Unchanged,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Deduction {
    Conflict,
    Solution,
    Done,
}

impl Grid {
    fn contains(&self, x: i32, y: i32) -> bool {
        self.at(x, y) != O.mask()
    }

    fn at(&self, x: i32, y: i32) -> Possibilities {
        *self.grid.get(&(x, y)).unwrap_or(&O.mask())
    }

    fn set(&mut self, x: i32, y: i32, p: Possibilities) {
        debug_assert!(
            !impossible(p),
            "set {x}, {y} to impossible; return Conflict instead"
        );
        if let Some(e) = self.grid.get_mut(&(x, y)) {
            *e = p;
        } else {
            panic!("Attempt to set tile outside grid");
        }
    }

    fn shrink(&mut self, x: i32, y: i32) -> Narrowing {
        let p = self.at(x, y);
        let mut q = p;
        for (dir, nx, ny) in [
            (Above, x, y - 1),
            (Below, x, y + 1),
            (Left, x - 1, y),
            (Right, x + 1, y),
        ] {
            let n = self.at(nx, ny);
            let back = dir.opposite();
            if !could_connect(n, back) {
                q &= !dir.mask();
            } else if must_connect(n, back) {
                q &= dir.mask();
            }
        }

        if impossible(q) {
            Narrowing::Conflict
        } else if q == p {
            Narrowing::Unchanged
        } else {
            self.set(x, y, q);
            Narrowing::Reduction
        }
    }

    fn is_solved(&self) -> bool {
        self.grid.values().all(|&p| is_determined(p))
    }

    fn is_single_loop(&self) -> bool {
        let Some(&start) = self.grid.keys().next() else {
            return true;
        };
        let (mut prev, mut cur) = (start, start);
        let mut len = 0;
        loop {
            let p = self.at(cur.0, cur.1);
            let next = [(Above, 0, -1), (Below, 0, 1), (Left, -1, 0), (Right, 1, 0)]
                .into_iter()
                .filter(|&(d, _, _)| could_connect(p, d))
                .map(|(_, dx, dy)| (cur.0 + dx, cur.1 + dy))
                .find(|&n| n != prev || len == 0)
                .expect("determined trace has two connections");
            prev = cur;
            cur = next;
            len += 1;
            if cur == start {
                break;
            }
        }
        len == self.grid.len()
    }
    fn connected(&self) -> bool {
        let Some(&start) = self.grid.keys().next() else {
            return true;
        };
        let mut seen = fxhash::FxHashSet::default();
        seen.insert(start);
        let mut stack = vec![start];
        while let Some((x, y)) = stack.pop() {
            let p = self.at(x, y);
            for (d, nx, ny) in [
                (Above, x, y - 1),
                (Below, x, y + 1),
                (Left, x - 1, y),
                (Right, x + 1, y),
            ] {
                if could_connect(p, d)
                    && could_connect(self.at(nx, ny), d.opposite())
                    && seen.insert((nx, ny))
                {
                    stack.push((nx, ny));
                }
            }
        }
        seen.len() == self.grid.len()
    }
}

fn deduce(grid: &mut Grid) -> Deduction {
    let work = grid.grid.keys().copied().collect();
    propagate(grid, work)
}

fn propagate(grid: &mut Grid, mut work: VecDeque<(i32, i32)>) -> Deduction {
    while let Some((x, y)) = work.pop_front() {
        match grid.shrink(x, y) {
            Narrowing::Conflict => return Deduction::Conflict,
            Narrowing::Unchanged => {}
            Narrowing::Reduction => {
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if grid.contains(nx, ny) {
                        work.push_back((nx, ny));
                    }
                }
            }
        }
    }
    if grid.is_solved() {
        Deduction::Solution
    } else {
        Deduction::Done
    }
}

fn score(grid: &Grid) -> i64 {
    let mut total = 0i64;
    for (&(x, y), &p) in grid.grid.iter() {
        if is_determined(p) {
            let pf = 1 + y + 1000 * x;
            for (shape, ms) in [(SV, 2), (SH, 3), (SF, 5), (S7, 7), (SL, 11), (SJ, 13)] {
                if is_possible(shape, p) {
                    total += (ms * pf) as i64;
                }
            }
        }
    }
    total
}

fn print_time(grid: &str) -> i64 {
    let mut grid = parse(grid);
    match deduce(&mut grid) {
        Deduction::Conflict => panic!("input contradicts itself"),
        Deduction::Solution | Deduction::Done => score(&grid),
    }
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let score = print_time(s);
    Ok(format!("{score}"))
}

fn search(grid: &Grid) -> Option<i64> {
    let (&(x, y), &v) = grid
        .grid
        .iter()
        .filter(|(_, p)| !is_determined(**p))
        .min_by_key(|(_, p)| p.count_ones())?;

    for shape in [SH, SV, SJ, SF, S7, SL] {
        if v & shape.mask() == 0 {
            continue;
        }
        let mut copy = grid.clone();
        copy.set(x, y, shape.mask());
        let work = [(x, y), (x + 1, y), (x - 1, y), (x, y - 1), (x, y + 1)]
            .into_iter()
            .filter(|&(x, y)| copy.contains(x, y))
            .collect();

        match propagate(&mut copy, work) {
            _ if !copy.connected() => {
                continue;
            }
            Deduction::Conflict => {
                continue;
            }
            Deduction::Solution => {
                if copy.is_single_loop() {
                    return Some(score(&copy));
                }
            }
            Deduction::Done => {
                if let Some(s) = search(&copy) {
                    return Some(s);
                }
            }
        }
    }
    None
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let mut grid = parse(s);
    deduce(&mut grid);
    let score = search(&grid).context("Unable to solve")?;
    Ok(format!("{score}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    #[test]
    fn test_ex() {
        assert_eq!(print_time(EX), 1853455);
    }

    #[test]
    fn test_conflict_between_determined_neighbours() {
        let mut g = parse("F|\n");
        assert_eq!(deduce(&mut g), Deduction::Conflict);
    }

    #[test]
    fn test_search_grid() {
        let grid = parse(EX);
        assert_eq!(search(&grid), Some(2663193));
    }
}

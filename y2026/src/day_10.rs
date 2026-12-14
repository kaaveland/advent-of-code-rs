use fxhash::FxHashSet;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use tinyvec::ArrayVec;

#[derive(Debug, Clone, Eq, PartialEq)]
struct Map {
    shelters: ArrayVec<[(u16, u16); 12]>,
    tiles: Vec<Tile>,
    width: usize,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Tile {
    Blocked,
    Path,
}

impl Map {
    fn index(&self, (x, y): (u16, u16)) -> usize {
        y as usize * self.width + x as usize
    }

    fn is_path(&self, pos: (u16, u16)) -> bool {
        self.tiles.get(self.index(pos)) == Some(&Tile::Path)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct Robots {
    robots: ArrayVec<[(u16, u16); 12]>,
}

fn parse(s: &str) -> (Robots, Map) {
    let mut tiles = Vec::new();
    let width = s.trim().lines().next().map_or(0, |l| l.trim().len());
    let mut shelters = ArrayVec::new();
    let mut robots = ArrayVec::new();

    for (x, y, ch) in s.trim().lines().enumerate().flat_map(|(y, row)| {
        row.trim()
            .chars()
            .enumerate()
            .map(move |(x, ch)| (x, y, ch))
    }) {
        let x = x as u16;
        let y = y as u16;

        tiles.push(if ch == '#' { Tile::Blocked } else { Tile::Path });
        match ch {
            '@' => robots.push((x, y)),
            'S' => shelters.push((x, y)),
            _ => {}
        }
    }
    assert_eq!(robots.len(), shelters.len());
    (
        Robots { robots },
        Map {
            shelters,
            tiles,
            width,
        },
    )
}

fn bfs(map: &Map, robots: Robots) -> usize {
    let mut work = VecDeque::new();
    work.push_back((0, robots));
    let mut seen = FxHashSet::default();
    seen.insert(robots);

    while let Some((cost, robots)) = work.pop_front() {
        let unsheltered = robots.robots.iter().position(|r| !map.shelters.contains(r));

        let Some(i) = unsheltered else {
            return cost;
        };
        let (row, col) = robots.robots[i];

        for next in [
            (row - 1, col),
            (row + 1, col),
            (row, col - 1),
            (row, col + 1),
        ] {
            if !map.is_path(next) || robots.robots.contains(&next) {
                continue;
            }
            let mut moved = robots;
            moved.robots[i] = next;
            if seen.insert(moved) {
                work.push_back((cost + 1, moved));
            }
        }
    }

    panic!("Unable to shelter all bots");
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n: usize = s
        .split("\n\n")
        .map(|s| {
            let (bots, map) = parse(s);
            bfs(&map, bots)
        })
        .product();
    Ok(format!("{n}"))
}

fn shelter_distances(map: &Map) -> Vec<u16> {
    let mut dist = vec![u16::MAX; map.tiles.len()];
    let mut work: VecDeque<_> = map.shelters.iter().map(|&s| (s, 0)).collect();
    while let Some(((x, y), d)) = work.pop_front() {
        let i = map.index((x, y));
        if dist[i] != u16::MAX {
            continue;
        }
        dist[i] = d;
        for n in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if map.is_path(n) && dist[map.index(n)] == u16::MAX {
                work.push_back((n, d + 1));
            }
        }
    }
    dist
}

fn broadcast_bfs(map: &Map, robots: Robots) -> usize {
    let dist = shelter_distances(map);
    // admissible heuristic for a*: we're at least as far away from the goal state as the
    // furthest robot is from a shelter
    let h = |r: &Robots| {
        r.robots
            .iter()
            .map(|&p| dist[map.index(p)])
            .max()
            .unwrap_or(0)
    };

    let mut states = vec![robots];
    let mut work = BinaryHeap::new();
    work.push(Reverse((h(&robots) as usize, Reverse(0), 0)));
    let mut seen = FxHashSet::default();

    while let Some(Reverse((_, Reverse(cost), i))) = work.pop() {
        let robots = states[i];
        if !seen.insert(robots) {
            continue;
        }
        if h(&robots) == 0 {
            return cost;
        }
        for [dx, dy] in [[0, -1], [0, 1], [-1, 0], [1, 0]] {
            let next = Robots {
                robots: robots
                    .robots
                    .iter()
                    .map(|&(x, y)| {
                        let n = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                        if map.is_path(n) {
                            n
                        } else {
                            (x, y)
                        }
                    })
                    .collect(),
            };
            if !seen.contains(&next) {
                states.push(next);
                work.push(Reverse((
                    cost + 1 + h(&next) as usize,
                    Reverse(cost + 1),
                    states.len() - 1,
                )));
            }
        }
    }
    panic!("Unable to shelter all bots");
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n: usize = s
        .split("\n\n")
        .map(|s| {
            let (bots, map) = parse(s);
            broadcast_bfs(&map, bots)
        })
        .product();
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX1: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const EX2: &str = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const EX3: &str = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn solve_ex1() {
        let (bots, map) = parse(EX1);
        assert_eq!(28, bfs(&map, bots));
        assert_eq!(21, broadcast_bfs(&map, bots));
    }

    #[test]
    fn solve_ex2() {
        let (bots, map) = parse(EX2);
        assert_eq!(36, bfs(&map, bots));
        assert_eq!(16, broadcast_bfs(&map, bots));
    }

    #[test]
    fn solve_ex3() {
        let (bots, map) = parse(EX3);
        assert_eq!(48, bfs(&map, bots));
        assert_eq!(34, broadcast_bfs(&map, bots));
    }
}

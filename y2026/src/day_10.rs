use fxhash::{FxHashMap, FxHashSet};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use tinyvec::ArrayVec;

#[derive(Debug, Clone, Eq, PartialEq)]
struct Map {
    shelters: ArrayVec<[(u16, u16); 12]>,
    tiles: FxHashSet<(u16, u16)>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct Robots {
    robots: ArrayVec<[(u16, u16); 12]>,
}

fn parse(s: &str) -> (Robots, Map) {
    let mut tiles = FxHashSet::default();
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

        match ch {
            '.' => {
                tiles.insert((x, y));
            }
            '@' => {
                tiles.insert((x, y));
                robots.push((x, y));
            }
            'S' => {
                tiles.insert((x, y));
                shelters.push((x, y));
            }
            _ => {}
        }
    }
    assert_eq!(robots.len(), shelters.len());
    (Robots { robots }, Map { shelters, tiles })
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
            if !map.tiles.contains(&next) || robots.robots.contains(&next) {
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

fn shelter_distances(map: &Map) -> FxHashMap<(u16, u16), u16> {
    let mut dist = FxHashMap::default();
    let mut work: VecDeque<_> = map.shelters.iter().map(|&s| (s, 0)).collect();
    while let Some(((x, y), d)) = work.pop_front() {
        if dist.contains_key(&(x, y)) {
            continue;
        }
        dist.insert((x, y), d);
        for n in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if map.tiles.contains(&n) && !dist.contains_key(&n) {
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
    let h = |r: &Robots| r.robots.iter().map(|p| dist[p]).max().unwrap_or(0);

    let mut states = vec![robots];
    let mut work = BinaryHeap::new();
    work.push(Reverse((h(&robots) as usize, 0, 0)));
    let mut seen = FxHashSet::default();

    while let Some(Reverse((_, cost, i))) = work.pop() {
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
                        if map.tiles.contains(&n) {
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
                    cost + 1,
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

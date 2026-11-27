use anyhow::{anyhow, Context};
use fxhash::FxHashMap;
use itertools::Itertools;

type Grid = FxHashMap<u32, (i32, i32)>;

fn construct_grid(m: u32) -> Grid {
    let mut grid = Grid::default();
    grid.insert(1, (0, 0));
    let mut x = 0;
    let mut y = 0;
    let mut n = 1;
    let mut s = 1;
    while s * s < m {
        s += 2;

        x += 1;
        n += 1;

        grid.insert(n, (x, y));
        let slen = s;
        // Go up
        for _ in 0..(slen - 2) {
            y -= 1;
            n += 1;
            grid.insert(n, (x, y));
        }
        // Go left
        for _ in 0..(slen - 1) {
            x -= 1;
            n += 1;
            grid.insert(n, (x, y));
        }
        // Go down
        for _ in 0..(slen - 1) {
            y += 1;
            n += 1;
            grid.insert(n, (x, y));
        }
        // Go right
        for _ in 0..(slen - 1) {
            x += 1;
            n += 1;
            grid.insert(n, (x, y));
        }
    }
    grid
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n: u32 = s.trim().parse()?;
    let grid = construct_grid(n);
    let (x, y) = grid.get(&n).context("Unable to solve")?;
    let dist = x.abs() + y.abs();
    Ok(format!("{dist}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n: u32 = s.trim().parse()?;
    let grid = construct_grid(n);
    let mut calc: FxHashMap<(i32, i32), i32> = FxHashMap::default();
    calc.insert((0, 0), 1);
    for (_, (x, y)) in grid.into_iter().sorted().skip(1) {
        let mut s = 0;
        for (dx, dy) in [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ] {
            s += calc.get(&(x + dx, y + dy)).unwrap_or(&0);
        }
        calc.insert((x, y), s);
        if s > n as i32 {
            return Ok(format!("{s}"));
        }
    }
    Err(anyhow!("Unable to solve"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fxhash::FxHashSet;

    #[test]
    fn test_make_grid() {
        let g = construct_grid(7);
        let mut expect = Grid::default();
        expect.insert(1, (0, 0));
        expect.insert(2, (1, 0));
        expect.insert(3, (1, -1));
        expect.insert(4, (0, -1));
        expect.insert(5, (-1, -1));
        expect.insert(6, (-1, 0));
        expect.insert(7, (-1, 1));
        expect.insert(8, (0, 1));
        expect.insert(9, (1, 1));
        assert_eq!(g, expect);
        let g = construct_grid(9);
        assert_eq!(g.len(), 9);
        let g = construct_grid(10);
        assert_eq!(g.len(), 25);
        let g = construct_grid(26);
        assert_eq!(g.len(), 49);
        let keys: FxHashSet<_> = g.keys().collect();
        assert_eq!(keys.len(), 49);
        assert_eq!(g.get(&10), Some(&(2, 1)));
        assert_eq!(g.get(&13), Some(&(2, -2)));
    }
}

use itertools::Itertools;
use std::iter::Peekable;

const PAT: &str = "roygbv";

fn waypoints() -> impl Iterator<Item = (usize, char)> + Clone {
    PAT.chars().cycle().enumerate()
}

fn advance<I: Iterator<Item = (usize, char)> + Clone>(
    target: char,
    mut path: Peekable<I>,
) -> Peekable<I> {
    // We always have to advance at least once
    path.next();
    while let Some((_, ch)) = path.peek() {
        if *ch == target {
            break;
        }
        path.next();
    }
    path
}

fn visit(prog: &str) -> usize {
    prog.trim()
        .chars()
        .fold(waypoints().peekable(), |path, ch| advance(ch, path))
        .next()
        .unwrap()
        .0
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n = visit(s);
    Ok(format!("{n}"))
}

fn rearrange(prog: &str) -> usize {
    let mut letters = prog.trim().chars().counts();
    let mut path = waypoints().peekable();

    while letters.values().any(|v| *v > 0) {
        let (best, _, p) = PAT
            .chars()
            .filter(|ch| letters.get(ch).unwrap_or(&0) > &0)
            .map(|ch| {
                let mut p = advance(ch, path.clone());
                let pos = p.peek().unwrap().0;
                (ch, pos, p)
            })
            .max_by_key(|(_, pos, _)| *pos)
            .unwrap();
        *letters.entry(best).or_default() -= 1;
        path = p;
    }
    path.peek().unwrap().0
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n = rearrange(s);
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ex() {
        assert_eq!(16, visit("obbvb"));
        assert_eq!(11, visit("roygbv"));
        assert_eq!(30, visit("vbgyor"));
        assert_eq!(35, visit("vvvvvv"));
    }

    #[test]
    fn test_ex2() {
        assert_eq!(32, rearrange("rybryb"));
        assert_eq!(33, rearrange("vrvbvg"));
        assert_eq!(55, rearrange("groovyyoyo"));
        assert_eq!(103, rearrange("roygbvroygbvroygbv"));
    }
}

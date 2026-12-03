use fxhash::FxHashSet;
use rayon::prelude::*;

#[derive(Debug)]
struct Map {
    trees: FxHashSet<(i32, i32)>,
}

fn parse(s: &str) -> Map {
    let trees = s
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim().chars().enumerate().filter_map(move |(x, ch)| {
                if ch == '#' {
                    Some((x as i32, y as i32))
                } else {
                    None
                }
            })
        })
        .collect();
    Map { trees }
}

fn count_squares(s: &str) -> usize {
    let m = parse(s);
    m.trees
        .clone()
        .into_par_iter()
        .map(|(lx, ty)| {
            // assume lx, ty is topleft
            m.trees
                .iter()
                .filter(|&&(x, y)| {
                    // Since we check it against everything else we must logically select botright at some point
                    lx < x && ty < y && (x - lx) == (y - ty)
                })
                .filter(|&(rx, by)| {
                    // We have the opposite corner here, check if there are trees at the last two corners
                    m.trees.contains(&(lx, *by)) && m.trees.contains(&(*rx, ty))
                })
                .count()
        })
        .sum()
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n = count_squares(s);
    Ok(format!("{n}"))
}

fn count_squares_including_rotations(s: &str) -> usize {
    let m = parse(s);
    m.trees
        .clone()
        .into_par_iter()
        .map(|(ax, ay)| {
            m.trees
                .iter()
                .filter(|&&(bx, by)| {
                    // find one edge of the square
                    let (dx, dy) = (bx - ax, by - ay);
                    (dx, dy) != (0, 0)
                        && m.trees.contains(&(bx - dy, by + dx))
                        && m.trees.contains(&(ax - dy, ay + dx))
                })
                .count()
        })
        .sum::<usize>()
        / 4 // we counted each edge of each square
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n = count_squares_including_rotations(s);
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ex1() {
        assert_eq!(
            1,
            count_squares(
                "#...#
.....
.....
.....
#...#
"
            )
        );
        assert_eq!(
            1,
            count_squares(
                "#.###
.##.#
##.##
.#.#.
.##.#
"
            )
        );
        assert_eq!(
            5,
            count_squares(
                "#.#.#
.....
#.#.#
.....
#.#.#
"
            )
        );
    }
}

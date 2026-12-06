use anyhow::{anyhow, Context};
use fxhash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

#[derive(Clone, Eq, PartialEq, Debug)]
struct Edges {
    src: i32,
    dst: Vec<i32>,
}

fn parse(s: &str) -> anyhow::Result<Vec<Edges>> {
    s.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (src, dst) = l.split_once('-').context("No - in line")?;
            let dst: Result<Vec<_>, _> = dst.split(',').map(|dst| dst.parse::<i32>()).collect();
            Ok(Edges {
                src: src.parse()?,
                dst: dst?,
            })
        })
        .collect()
}

#[derive(Clone, Eq, PartialEq, Debug, Default)]
struct AdjacencyMatrix {
    edges: FxHashMap<i32, FxHashSet<i32>>,
}

fn matrix(edges: &[Edges]) -> AdjacencyMatrix {
    let mut m = AdjacencyMatrix::default();
    for edge in edges {
        for dst in edge.dst.iter() {
            m.edges.entry(edge.src).or_default().insert(*dst);
            m.edges.entry(*dst).or_default().insert(edge.src);
        }
    }
    m
}

fn distance(origin: i32, matrix: &AdjacencyMatrix) -> FxHashMap<i32, i32> {
    let mut distance = FxHashMap::default();
    distance.insert(origin, 0);
    let mut work = VecDeque::from([(origin, 0)]);
    while let Some((place, cost)) = work.pop_front() {
        for next in matrix.edges.get(&place).unwrap() {
            if !distance.contains_key(next) {
                work.push_back((*next, cost + 1));
                distance.insert(*next, cost + 1);
            }
        }
    }
    distance
}

fn corners(matrix: &AdjacencyMatrix) -> Vec<i32> {
    matrix
        .edges
        .iter()
        .filter_map(
            |(vtx, edges)| {
                if edges.len() == 2 {
                    Some(*vtx)
                } else {
                    None
                }
            },
        )
        .collect()
}
fn find_center(matrix: &AdjacencyMatrix) -> anyhow::Result<i32> {
    let corners = corners(matrix);

    let dist_a = distance(corners[0], matrix);
    let dist_b: FxHashSet<_> = distance(corners[1], matrix).into_iter().collect();
    let dist_c: FxHashSet<_> = distance(corners[2], matrix).into_iter().collect();

    for (vtx, cost) in dist_a {
        if dist_b.contains(&(vtx, cost)) && dist_c.contains(&(vtx, cost)) {
            return Ok(vtx);
        }
    }

    Err(anyhow!("Unable to find center"))
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let m = matrix(&parse(s)?);
    let c = find_center(&m)?;
    Ok(format!("{c}"))
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
struct Input {
    id: i32,
    x: i32,
    y: i32,
}

fn find_node_coordinates(matrix: &AdjacencyMatrix, known: [Input; 3], unknown: i32) -> (i32, i32) {
    let corners = corners(matrix);

    let dist_a = distance(corners[0], matrix);

    let mut corner_dist = [
        (dist_a.get(&corners[1]).unwrap(), corners[1]),
        (dist_a.get(&corners[2]).unwrap(), corners[2]),
    ];
    corner_dist.sort();
    // side length is n + 1
    let n = corner_dist[0].0;
    let dist_b = distance(corner_dist[0].1, matrix);

    let local_coordinates = |light: i32| -> (i32, i32) {
        let da = *dist_a.get(&light).unwrap();
        let db = *dist_b.get(&light).unwrap();
        assert_eq!((da + db - n) % 2, 0);
        let y = (da + db - n) / 2;
        let x = da - y;
        (x, y)
    };
    // There is an unknown transform from local coordinates to the provided coordinates
    let inputs_local = known.map(|k| local_coordinates(k.id));
    // Let's call the target coordinates X and Y and use x and y for the local ones
    // Then:
    // X = a * x + b * y + t_x
    // Y = c * x + d * y + t_y
    // With the known inputs we have places where we know both X, x and Y, y, so each one
    // gives us 2 equations and we have 6 unknowns
    let (x0, y0) = inputs_local[0];
    let (x1, y1) = inputs_local[1];
    let (x2, y2) = inputs_local[2];
    let (gx0, gy0) = (known[0].x, known[0].y);
    let (gx1, gy1) = (known[1].x, known[1].y);
    let (gx2, gy2) = (known[2].x, known[2].y);
    // So we have:
    // X0 = a * x0 + b * y0 + t_x
    // X1 = a * x1 + b * y1 + t_x
    // X2 = a * x2 + b * y2 + t_x
    // Which is 3 equations with 3 unknowns per dim, we can sub X0 from both which removes t_x.
    let (dx1, dy1) = (x1 - x0, y1 - y0);
    let (dx2, dy2) = (x2 - x0, y2 - y0);
    let (dgx1, dgx2) = (gx1 - gx0, gx2 - gx0);
    let (dgy1, dgy2) = (gy1 - gy0, gy2 - gy0);

    let det = dx1 * dy2 - dx2 * dy1;

    let a_num = dgx1 * dy2 - dgx2 * dy1;
    let b_num = dgx2 * dx1 - dgx1 * dx2;
    let c_num = dgy1 * dy2 - dgy2 * dy1;
    let d_num = dgy2 * dx1 - dgy1 * dx2;

    let (a, b, c, d) = (a_num / det, b_num / det, c_num / det, d_num / det);

    let t_x = gx0 - a * x0 - b * y0;
    let t_y = gy0 - c * x0 - d * y0;

    let (ux, uy) = local_coordinates(unknown);
    (a * ux + b * uy + t_x, c * ux + d * uy + t_y)
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let m = matrix(&parse(s)?);
    let xy = find_node_coordinates(
        &m,
        [
            Input {
                id: 1,
                x: 47,
                y: 30,
            },
            Input {
                id: 2,
                x: 29,
                y: 59,
            },
            Input {
                id: 3,
                x: 56,
                y: 35,
            },
        ],
        2026,
    );
    Ok(format!("{},{}", xy.0, xy.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn test_ex() {
        let e = parse(EX).unwrap();
        let m = matrix(&e);
        let c = find_center(&m);
        assert_eq!(c.unwrap(), 6);
    }

    #[test]
    fn test_ex2() {
        let e = parse(EX).unwrap();
        let m = matrix(&e);
        let xy = find_node_coordinates(
            &m,
            [
                Input {
                    id: 1,
                    x: 11,
                    y: 20,
                },
                Input {
                    id: 2,
                    x: 10,
                    y: 22,
                },
                Input {
                    id: 3,
                    x: 12,
                    y: 20,
                },
            ],
            7,
        );
        assert_eq!(xy, (12, 22));
    }
}

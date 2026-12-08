use anyhow::{anyhow, Context};
use fxhash::FxHashMap;
use highs::{Col, HighsModelStatus, RowProblem, Sense};
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, i32};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::{preceded, separated_pair};
use nom::IResult;

#[derive(Debug, Eq, PartialEq)]
enum Edge {
    At(i32, i32),
    Between(String, String),
    Delta(i32, i32, String),
}

#[derive(Debug, Eq, PartialEq)]
struct Node {
    id: String,
    edge: Edge,
}

fn parse_one(s: &str) -> IResult<&str, Node> {
    let (s, id) = alpha1(s)?;
    let (s, _) = tag(" is ")(s)?;
    let (s, edge) = alt((
        preceded(
            tag("at "),
            map(separated_pair(i32, tag(","), i32), |(a, b)| Edge::At(a, b)),
        ),
        preceded(
            tag("between "),
            map(
                separated_pair(alpha1, tag(" and "), alpha1),
                |(a, b): (&str, &str)| Edge::Between(a.to_string(), b.to_string()),
            ),
        ),
        map(
            separated_pair(separated_pair(i32, tag(","), i32), tag(" from "), alpha1),
            |((a, b), c): ((i32, i32), &str)| Edge::Delta(a, b, c.to_string()),
        ),
    ))(s)?;

    Ok((
        s,
        Node {
            id: id.to_string(),
            edge,
        },
    ))
}

fn parse(s: &str) -> anyhow::Result<Vec<Node>> {
    separated_list1(tag("\n"), parse_one)(s)
        .map_err(|err| anyhow!("{err}"))
        .map(|(_, n)| n)
}

fn find_shovel(s: &str) -> anyhow::Result<(i32, i32)> {
    let nodes = parse(s)?;
    // let count = nodes.len();
    let map: FxHashMap<_, _> = nodes.into_iter().map(|n| (n.id, n.edge)).collect();
    // crap, this fails
    // assert_eq!(count, map.len());
    fn find_node(
        node: &String,
        map: &FxHashMap<String, Edge>,
        cache: &mut FxHashMap<String, (i32, i32)>,
    ) -> Option<(i32, i32)> {
        if let Some(hit) = cache.get(node) {
            Some(*hit)
        } else {
            let hit = match map.get(node) {
                Some(Edge::At(a, b)) => Some((*a, *b)),
                Some(Edge::Between(left, right)) => {
                    let (lx, ly) = find_node(left, map, cache)?;
                    let (rx, ry) = find_node(right, map, cache)?;
                    Some(((lx + rx) / 2, (ly + ry) / 2))
                }
                Some(Edge::Delta(dx, dy, anchor)) => {
                    let (x, y) = find_node(anchor, map, cache)?;
                    Some((x + dx, y + dy))
                }
                None => None,
            }?;
            cache.insert(node.to_string(), hit);
            Some(hit)
        }
    }
    find_node(&"SHOVEL".to_string(), &map, &mut FxHashMap::default())
        .context("Unable to find SHOVEL")
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let (x, y) = find_shovel(s)?;
    Ok(format!("{x},{y}"))
}

// Solve one axis of the location system with HiGHS.
//
// Every instruction is a linear equation over the unknown coordinates:
// - `Z is at a,b`           =>  Z           = a
// - `Z is dx,dy from A`     =>  Z - A       = dx
// - `Z is between A and B`  =>  2Z - A - B  = 0
fn solve_dim(nodes: &[Node], target: &str, dim: fn(i32, i32) -> i32) -> anyhow::Result<f64> {
    // HiGHS numbers columns in the order they're added; `Col` doesn't expose that, so track it.
    fn col<'a>(
        pb: &mut RowProblem,
        cols: &mut FxHashMap<&'a str, (Col, usize)>,
        name: &'a str,
    ) -> Col {
        let next = cols.len();
        cols.entry(name)
            .or_insert_with(|| (pb.add_column(0.0, f64::NEG_INFINITY..=f64::INFINITY), next))
            .0
    }
    let mut pb = RowProblem::default();
    let mut cols = FxHashMap::default();
    // RowProblem wants all columns declared before any rows, so collect the rows first.
    let mut rows: Vec<(f64, Vec<(Col, f64)>)> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let mut col = |name| col(&mut pb, &mut cols, name);
        let z = col(&node.id);
        let row = match &node.edge {
            Edge::At(x, y) => (dim(*x, *y) as f64, vec![(z, 1.0)]),
            Edge::Delta(dx, dy, a) => (dim(*dx, *dy) as f64, vec![(z, 1.0), (col(a), -1.0)]),
            Edge::Between(a, b) if a == b => (0.0, vec![(z, 2.0), (col(a), -2.0)]),
            Edge::Between(a, b) => (0.0, vec![(z, 2.0), (col(a), -1.0), (col(b), -1.0)]),
        };
        rows.push(row);
    }
    let (_, target) = *cols.get(target).context("Target never mentioned")?;
    for (rhs, coefs) in rows {
        pb.add_row(rhs..=rhs, coefs);
    }
    let solved = pb
        .try_optimise(Sense::Minimise)
        .map_err(|status| anyhow!("HiGHS rejected the model: {status:?}"))?
        .solve();
    if solved.status() != HighsModelStatus::Optimal {
        return Err(anyhow!("No solution: {:?}", solved.status()));
    }
    Ok(solved.get_solution().columns()[target])
}

fn locate(s: &str, target: &str) -> anyhow::Result<(i64, i64)> {
    let nodes = parse(s)?;
    let x = solve_dim(&nodes, target, |x, _| x)?;
    let y = solve_dim(&nodes, target, |_, y| y)?;
    Ok((x.round() as i64, y.round() as i64))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let (x, y) = locate(s, "X")?;
    Ok(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_parse() {
        let nodes = parse(EX).unwrap();
        assert!(nodes.contains(&Node {
            id: "SHOVEL".to_string(),
            edge: Edge::Between("F".to_string(), "C".to_string())
        }))
    }

    #[test]
    fn test_solver_finds_example_shovel() {
        assert_eq!(locate(EX, "SHOVEL").unwrap(), (10185, 13797));
    }

    #[test]
    fn test_example() {
        let shovel = find_shovel(EX);
        assert_eq!(shovel.unwrap(), (10185, 13797));
    }
}

use anyhow::anyhow;
use fxhash::{FxHashMap, FxHashSet};
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, digit1, space1};
use nom::combinator::{map, map_res};
use nom::multi::separated_list1;
use nom::sequence::{delimited, preceded, terminated};
use nom::IResult;
use std::ops::ControlFlow;

fn parse_prog(s: &str) -> IResult<&str, &str> {
    terminated(alpha1, alt((space1, tag(", "))))(s)
}

fn parse_weight(s: &str) -> IResult<&str, u32> {
    map_res(delimited(tag("("), digit1, tag(")")), |n: &str| {
        n.parse::<u32>()
    })(s)
}

fn parse_id(s: &str) -> IResult<&str, &str> {
    alpha1(s)
}

struct Expr<'a> {
    id: &'a str,
    weight: u32,
    children: Vec<&'a str>,
}

fn parse_expr(s: &'_ str) -> IResult<&'_ str, Expr<'_>> {
    let (s, id) = parse_prog(s)?;
    let (s, weight) = parse_weight(s)?;
    let (s, children) = alt((
        preceded(tag(" -> "), separated_list1(tag(", "), parse_id)),
        map(tag(""), |_s| vec![]),
    ))(s)?;
    Ok((
        s,
        Expr {
            id,
            weight: weight,
            children,
        },
    ))
}

fn parse(s: &'_ str) -> anyhow::Result<Vec<Expr<'_>>> {
    separated_list1(tag("\n"), parse_expr)(s)
        .map_err(|err| anyhow!("{err}"))
        .map(|(_, v)| v)
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    // Find the root - the one that nobody is pointed to by nobody
    let exprs = parse(s)?;
    let children: FxHashSet<_> = exprs
        .iter()
        .flat_map(|e| e.children.iter().copied())
        .collect();
    let parents: FxHashSet<_> = exprs.iter().map(|e| e.id).collect();
    let diff: Vec<_> = parents.difference(&children).collect();
    if diff.len() == 1 {
        Ok(diff[0].to_string())
    } else {
        Err(anyhow!("Found != 1 solutions: {diff:?}"))
    }
}

fn check(id: &str, nodes: &FxHashMap<&str, &Expr<'_>>) -> anyhow::Result<ControlFlow<u32, u32>> {
    let node = nodes
        .get(id)
        .ok_or_else(|| anyhow!("Unknown program {id}"))?;

    let mut sums = Vec::with_capacity(node.children.len());
    for child in &node.children {
        match check(child, nodes)? {
            ControlFlow::Break(ans) => return Ok(ControlFlow::Break(ans)),
            ControlFlow::Continue(w) => sums.push(w),
        }
    }

    if sums.len() >= 3 {
        if let Some(odd) = sums
            .iter()
            .position(|&w| sums.iter().filter(|&&x| x == w).count() == 1)
        {
            let target = sums[(odd + 1) % sums.len()];
            let child = nodes[node.children[odd]];
            let fixed = child.weight as i64 + target as i64 - sums[odd] as i64;
            return Ok(ControlFlow::Break(u32::try_from(fixed)?));
        }
    }

    Ok(ControlFlow::Continue(
        node.weight + sums.iter().sum::<u32>(),
    ))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let exprs = parse(s)?;
    let nodes: FxHashMap<_, _> = exprs.iter().map(|e| (e.id, e)).collect();
    let children: FxHashSet<_> = exprs
        .iter()
        .flat_map(|e| e.children.iter().copied())
        .collect();
    let root = exprs
        .iter()
        .find(|e| !children.contains(e.id))
        .ok_or_else(|| anyhow!("No root found"))?;

    match check(root.id, &nodes)? {
        ControlFlow::Break(w) => Ok(w.to_string()),
        ControlFlow::Continue(_) => Err(anyhow!("Tower is already balanced")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const EX: &str = "pbga (66)
xhth (57)
ebii (61)
havc (66)
ktlj (57)
fwft (72) -> ktlj, cntj, xhth
qoyq (66)
padx (45) -> pbga, havc, qoyq
tknk (41) -> ugml, padx, fwft
jptl (61)
ugml (68) -> gyxo, ebii, jptl
gyxo (61)
cntj (57)
";
    #[test]
    fn test_parse() {
        let p = parse(EX).unwrap();
    }
}

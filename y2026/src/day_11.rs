use anyhow::anyhow;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{i64, space0};
use nom::combinator::{map, success};
use nom::multi::separated_list1;
use nom::sequence::{preceded, terminated};
use nom::IResult;

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Cmp {
    Lt,
    Gt,
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Cond {
    Uncond,
    Cond(i64, Cmp),
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Op {
    Inc(i64),
    Dec(i64),
}

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
struct Instr(Op, Cond);

fn parse_cmp(s: &str) -> IResult<&str, Cmp> {
    alt((map(tag("<"), |_| Cmp::Lt), map(tag(">"), |_| Cmp::Gt)))(s)
}

fn parse_cond(s: &str) -> IResult<&str, Cond> {
    let (s, cmp) = preceded(tag(" if acc "), parse_cmp)(s)?;
    let (s, n) = preceded(space0, i64)(s)?;
    Ok((s, Cond::Cond(n, cmp)))
}

fn parse_postfix(s: &str) -> IResult<&str, Cond> {
    alt((parse_cond, success(Cond::Uncond)))(s)
}

fn parse_inc(s: &str) -> IResult<&str, Op> {
    let (s, n) = preceded(tag("acc + "), i64)(s)?;
    Ok((s, Op::Inc(n)))
}

fn parse_dec(s: &str) -> IResult<&str, Op> {
    let (s, n) = terminated(i64, tag(" - acc"))(s)?;
    Ok((s, Op::Dec(n)))
}

fn parse_op(s: &str) -> IResult<&str, Op> {
    alt((parse_dec, parse_inc))(s)
}

fn parse_instr(s: &str) -> IResult<&str, Instr> {
    let (s, op) = preceded(tag("acc = "), parse_op)(s)?;
    let (s, cond) = parse_postfix(s)?;
    Ok((s, Instr(op, cond)))
}

fn parse(s: &str) -> anyhow::Result<Vec<Instr>> {
    separated_list1(tag("\n"), parse_instr)(s)
        .map_err(|err| anyhow!("{err}"))
        .map(|(_, p)| p)
}

fn sim(mut acc: i64, prog: &[Instr]) -> i64 {
    for p in prog {
        acc = match p {
            Instr(Op::Inc(n), Cond::Uncond) => acc + n,
            Instr(Op::Inc(n), Cond::Cond(t, Cmp::Gt)) if acc > *t => acc + n,
            Instr(Op::Inc(n), Cond::Cond(t, Cmp::Lt)) if acc < *t => acc + n,
            Instr(Op::Dec(n), Cond::Uncond) => n - acc,
            Instr(Op::Dec(n), Cond::Cond(t, Cmp::Gt)) if acc > *t => n - acc,
            Instr(Op::Dec(n), Cond::Cond(t, Cmp::Lt)) if acc < *t => n - acc,
            _ => acc,
        };
    }
    acc
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let p = parse(s)?;
    let n = sim(2026, &p);
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_ex() {
        let p = parse(EX).unwrap();
        assert_eq!(sim(2026, &p), 3545);
    }
}

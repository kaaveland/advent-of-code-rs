use anyhow::{anyhow, Context};
use fxhash::FxHashMap;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, char, digit1};
use nom::combinator::{map, map_res};
use nom::multi::separated_list1;
use nom::sequence::{preceded, separated_pair, terminated};
use nom::IResult;

type Registers = FxHashMap<Reg, i32>;

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Op {
    Inc,
    Dec,
}
#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Cmp {
    Lt,
    Lte,
    Eq,
    Gte,
    Gt,
    Ne,
}
#[derive(Debug, Eq, PartialEq, Clone, Hash)]
struct Reg(String);
#[derive(Debug, Eq, PartialEq, Clone)]
struct Cond(Reg, Cmp, i32);
#[derive(Debug, Eq, PartialEq, Clone)]
struct Expr {
    target: Reg,
    op: Op,
    amount: i32,
    cond: Cond,
}

fn parse(s: &str) -> anyhow::Result<Vec<Expr>> {
    fn posint(s: &str) -> IResult<&str, i32> {
        map_res(digit1, |n: &str| n.parse())(s)
    }
    fn parse_op(s: &str) -> IResult<&str, Op> {
        alt((map(tag("inc"), |_| Op::Inc), map(tag("dec"), |_| Op::Dec)))(s)
    }
    fn parse_int(s: &str) -> IResult<&str, i32> {
        alt((preceded(char('-'), map(posint, |n| -n)), posint))(s)
    }
    fn parse_cond(s: &str) -> IResult<&str, Cond> {
        let (s, _) = tag(" if ")(s)?;
        let (s, reg) = terminated(map(alpha1, |s: &str| Reg(s.to_string())), tag(" "))(s)?;
        let (s, cmp) = alt((
            map(tag("<="), |_| Cmp::Lte),
            map(tag("<"), |_| Cmp::Lt),
            map(tag("=="), |_| Cmp::Eq),
            map(tag(">="), |_| Cmp::Gte),
            map(tag(">"), |_| Cmp::Gt),
            map(tag("!="), |_| Cmp::Ne),
        ))(s)?;
        let (s, amount) = preceded(tag(" "), parse_int)(s)?;
        Ok((s, Cond(reg, cmp, amount)))
    }
    fn parse_one(s: &str) -> IResult<&str, Expr> {
        let (s, (target, op)) = separated_pair(
            map(alpha1, |s: &str| Reg(s.to_string())),
            char(' '),
            parse_op,
        )(s)?;
        let (s, amount) = preceded(tag(" "), parse_int)(s)?;
        let (s, cond) = parse_cond(s)?;
        Ok((
            s,
            Expr {
                target,
                op,
                amount,
                cond,
            },
        ))
    }
    separated_list1(tag("\n"), parse_one)(s)
        .map_err(|err| anyhow!("{err}"))
        .map(|(_, e)| e)
}

fn execute(ins: Expr, registers: &mut Registers) {
    let cmp_reg = *registers.get(&ins.cond.0).unwrap_or(&0);
    if match ins.cond.1 {
        Cmp::Lt => cmp_reg < ins.cond.2,
        Cmp::Lte => cmp_reg <= ins.cond.2,
        Cmp::Eq => cmp_reg == ins.cond.2,
        Cmp::Gte => cmp_reg >= ins.cond.2,
        Cmp::Gt => cmp_reg > ins.cond.2,
        Cmp::Ne => cmp_reg != ins.cond.2,
    } {
        let delta = match ins.op {
            Op::Inc => ins.amount,
            Op::Dec => -ins.amount,
        };
        *registers.entry(ins.target).or_default() += delta;
    }
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let mut registers = Registers::default();
    parse(s)?
        .into_iter()
        .for_each(|ins| execute(ins, &mut registers));
    let n = registers.values().max().context("No registers found")?;
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let mut registers = Registers::default();
    let mut max = i32::MIN;
    for ins in parse(s)? {
        execute(ins, &mut registers);
        max = max.max(*registers.values().max().unwrap_or(&max));
    }
    Ok(format!("{max}"))
}

use anyhow::anyhow;
use fxhash::FxHashSet;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{i64, space1};
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::{delimited, preceded, separated_pair};
use nom::IResult;
use std::collections::VecDeque;

#[derive(Eq, PartialEq, Copy, Clone, Debug)]
enum Button {
    Append(i64),
    Mul(i64),
    Div(i64),
    Trans(i64, i64),
    Oct,
    Bksp,
}

fn trans(input: i64, d1: i64, d2: i64) -> i64 {
    if input == 0 && d1 == 0 {
        d2
    } else {
        let mut a = input;
        let mut digs = [0; 32];
        let mut i = 0;
        while a > 0 {
            digs[i] = a % 10;
            a /= 10;
            i += 1;
        }
        let mut out = 0;
        for j in 0..i {
            let pos = i - j - 1;
            out = out * 10 + if digs[pos] == d1 { d2 } else { digs[pos] }
        }
        out
    }
}

fn oct(mut input: i64) -> i64 {
    let mut digs = [0; 32];
    let mut i = 0;

    while input > 0 {
        digs[i] = input % 8;
        input /= 8;
        i += 1;
    }
    let mut out = 0;
    for j in 0..i {
        out = out * 10 + digs[i - j - 1]
    }
    out
}

impl Button {
    fn exec(&self, input: i64) -> i64 {
        match *self {
            Button::Append(d) => input * 10 + d,
            Button::Mul(d) => input * d,
            Button::Div(d) => input / d,
            Button::Trans(d1, d2) => trans(input, d1, d2),
            Button::Oct => oct(input),
            Button::Bksp => input / 10,
        }
    }
}

fn parse_button(s: &str) -> IResult<&str, Button> {
    let p = alt((
        map(tag("oct"), |_| Button::Oct),
        map(tag("bksp"), |_| Button::Bksp),
        map(separated_pair(i64, tag("->"), i64), |p| {
            Button::Trans(p.0, p.1)
        }),
        map(i64, Button::Append),
        preceded(tag("*"), map(i64, Button::Mul)),
        preceded(tag("/"), map(i64, Button::Div)),
    ));
    delimited(tag("["), p, tag("]"))(s)
}

fn parse_buttons(s: &str) -> anyhow::Result<Vec<Button>> {
    separated_list1(space1, parse_button)(s)
        .map_err(|err| anyhow!("{err}"))
        .map(|(_, b)| b)
}

fn bfs(depth: usize, d: i64, buttons: &[Button]) -> i64 {
    let mut seen = FxHashSet::default();
    let mut work = VecDeque::new();
    work.push_back((0, d));

    while let Some((pushes, display)) = work.pop_front() {
        if pushes < depth {
            for b in buttons {
                let next = b.exec(display);
                if next < 10000 && seen.insert(next) {
                    work.push_back((pushes + 1, next));
                }
            }
        }
    }
    seen.iter().sum()
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let buttons = parse_buttons(s)?;
    let n = bfs(3, 0, &buttons);
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let buttons = parse_buttons(s)?;
    let n = bfs(32, 0, &buttons);
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let inp = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(
            parse_buttons(inp).unwrap(),
            vec![
                Button::Append(9),
                Button::Mul(9),
                Button::Div(2),
                Button::Trans(1, 9),
                Button::Oct,
                Button::Bksp
            ]
        );
    }

    #[test]
    fn test_oct() {
        assert_eq!(oct(123), 173);
        assert_eq!(oct(9), 11);
        assert_eq!(oct(oct(123)), 255);
    }

    #[test]
    fn test_trans() {
        assert_eq!(trans(101, 1, 8), 808);
        assert_eq!(trans(301, 1, 8), 308);
    }

    #[test]
    fn test_bfs() {
        let buttons = vec![
            Button::Append(9),
            Button::Mul(9),
            Button::Div(2),
            Button::Trans(1, 9),
            Button::Oct,
            Button::Bksp,
        ];
        assert_eq!(bfs(3, 0, &buttons), 4268);
    }

    #[test]
    fn test_exec() {
        let mut d = 0;
        for b in vec![Button::Append(9), Button::Oct, Button::Bksp] {
            d = b.exec(d);
        }
        assert_eq!(d, 1);
    }

    #[test]
    fn test_trans_0() {
        assert_eq!(8, trans(0, 0, 8));
    }
}

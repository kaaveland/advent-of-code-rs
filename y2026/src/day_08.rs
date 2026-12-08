use anyhow::anyhow;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, u64};
use nom::sequence::preceded;
use nom::IResult;

#[derive(Debug, Eq, PartialEq, Clone)]
struct Input {
    seed: String,
    start: u64,
    length: u64,
}

fn parse(s: &str) -> IResult<&str, Input> {
    let (s, seed) = preceded(tag("Seed: "), alpha1)(s)?;
    let (s, start) = preceded(tag("\nPassword start: "), u64)(s)?;
    let (s, length) = preceded(tag("\nPassword length: "), u64)(s)?;
    Ok((
        s,
        Input {
            seed: seed.to_string(),
            start,
            length,
        },
    ))
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let input = parse(s).map_err(|err| anyhow!("{err}")).map(|(_, o)| o)?;
    Ok(clever(input))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let input = parse(s).map_err(|err| anyhow!("{err}")).map(|(_, o)| o)?;
    let input = Input {
        start: input.start + 100000000000000,
        ..input
    };
    Ok(clever(input))
}

fn triangular(n: usize) -> usize {
    n * (n + 1) / 2
}

fn inv_triangular(x: usize) -> usize {
    ((8 * x + 1).isqrt() - 1) / 2
}

fn rec(seed: &[u8], pos: usize) -> u8 {
    if pos < seed.len() {
        seed[pos]
    } else {
        let ix = pos - seed.len();
        let blocks_before_ix = inv_triangular(ix);
        let n = blocks_before_ix + 1;
        let offs = ix - triangular(blocks_before_ix);
        rec(seed, 2 * n - 2 - offs)
    }
}

fn clever(input: Input) -> String {
    let mut out = vec![];
    for pos in (input.start - 1)..(input.start - 1 + input.length) {
        out.push(rec(input.seed.as_bytes(), pos as usize));
    }
    String::from_utf8_lossy(&out).to_string()
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;
    use quickcheck::quickcheck;

    use super::*;

    quickcheck! {
        fn inv_triangular_is_floored_triangular_root(x: u32) -> bool {
            let x = x as usize;
            let n = inv_triangular(x);
            triangular(n) <= x && x < triangular(n + 1)
        }
    }

    const EX: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part_1() {
        assert_eq!(part_1(EX).unwrap(), "dceacbed");
    }

    fn extend(seed: &mut String, step: usize) {
        let offs = step - 1;
        let letters = seed[offs..(offs + step)].chars().rev().collect_vec();
        seed.extend(letters);
    }

    fn naive(input: Input) -> String {
        let Input {
            mut seed,
            start,
            length,
        } = input;
        let end = start + length - 1;
        for step in 1.. {
            if seed.len() < end as usize {
                extend(&mut seed, step);
            } else {
                return seed[(start - 1) as usize..end as usize].to_string();
            }
        }
        unreachable!()
    }

    #[test]
    fn test_clever() {
        let input = Input {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };
        assert_eq!(naive(input.clone()), clever(input));
    }
}

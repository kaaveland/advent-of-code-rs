use itertools::Itertools;
use std::cmp::Reverse;

fn choose<T: Ord>(s: &str, o: fn(usize) -> T) -> anyhow::Result<i32> {
    let v: Result<Vec<i32>, _> = s.split_whitespace().map(|n| n.parse()).collect();
    Ok(v?
        .into_iter()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |(_, c)| o(*c))
        .map(|p| p.0)
        .product::<i32>())
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n = choose(s, |n| n)?;
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n = choose(s, Reverse)?;
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    const EX: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_short() {
        assert_eq!(choose(EX, |n| n).unwrap(), 186276);
    }
}

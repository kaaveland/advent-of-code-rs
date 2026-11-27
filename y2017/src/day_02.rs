use itertools::Itertools;

fn checksum_row(s: &str, op: fn(&[i32]) -> Option<i32>) -> Option<i32> {
    let ns: Option<Vec<i32>> = s
        .split_ascii_whitespace()
        .map(|n| n.parse::<i32>().ok())
        .collect();
    op(&ns?)
}

fn minmax(ns: &[i32]) -> Option<i32> {
    ns.iter()
        .max()
        .and_then(|max| ns.iter().min().map(|min| max - min))
}

fn div(ns: &[i32]) -> Option<i32> {
    ns.iter()
        .cartesian_product(ns.iter())
        .filter(|(a, b)| a != b)
        .find(|(a, b)| a.rem_euclid(**b) == 0)
        .map(|(a, b)| a / b)
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n: i32 = s.lines().filter_map(|s| checksum_row(s, minmax)).sum();
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n: i32 = s.lines().filter_map(|s| checksum_row(s, div)).sum();
    Ok(format!("{n}"))
}

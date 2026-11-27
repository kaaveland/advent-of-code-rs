use fxhash::FxHashSet;
use itertools::Itertools;

fn validate_passphrase(s: &str) -> bool {
    let words_vec = s.split_ascii_whitespace().collect_vec();
    let words: FxHashSet<_> = s.split_ascii_whitespace().collect();
    words_vec.len() == words.len()
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n = s
        .lines()
        .filter(|l| !l.is_empty())
        .filter(|l| validate_passphrase(l))
        .count();
    Ok(format!("{n}"))
}

fn validate_passphrase_anagram(s: &str) -> bool {
    let words_vec = s.split_ascii_whitespace().collect_vec();
    let words: FxHashSet<_> = s
        .split_ascii_whitespace()
        .map(|word| word.chars().sorted().collect_vec())
        .collect();
    words_vec.len() == words.len()
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n = s
        .lines()
        .filter(|l| !l.is_empty())
        .filter(|l| validate_passphrase_anagram(l))
        .count();
    Ok(format!("{n}"))
}

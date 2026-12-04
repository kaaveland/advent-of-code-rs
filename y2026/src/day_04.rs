use fxhash::FxHashSet;
use itertools::Itertools;

const COLORS: &[u8] = b"roygbv";

fn test_instruction_len(label: &[u8], len: usize) -> bool {
    (0..len).all(|instr| {
        let seen: FxHashSet<_> = label[instr..].iter().step_by(len).copied().collect();
        seen.len() == 1 || (seen.len() == 2 && seen.contains(&b'?'))
    })
}

fn shortest_prog(label: &[u8]) -> usize {
    (1..=label.len())
        .find(|len| test_instruction_len(label, *len))
        .unwrap()
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n: usize = s.lines().map(|l| shortest_prog(l.as_bytes())).sum();
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let label = s
        .bytes()
        .filter(|c| *c == b'?' || COLORS.contains(c))
        .collect_vec();
    Ok(format!("{}", shortest_prog(&label)))
}

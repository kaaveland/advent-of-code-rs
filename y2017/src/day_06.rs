use anyhow::anyhow;
use fxhash::FxHashSet;
use std::cmp::Reverse;

fn reallocate_cycle<const N: usize>(banks: [u32; N]) -> [u32; N] {
    assert!(N > 0);

    let (mut i, mut realloc) = banks
        .into_iter()
        .enumerate()
        .max_by_key(|(i, b)| (*b, Reverse(*i)))
        .unwrap();

    let mut banks = banks;
    banks[i] = 0;
    while realloc > 0 {
        i += 1;
        if i == N {
            i = 0;
        }
        realloc -= 1;
        banks[i] += 1;
    }
    banks
}

fn reallocation_cycles<const N: usize>(mut banks: [u32; N]) -> (usize, [u32; N]) {
    let mut cycles = 0;
    let mut seen = FxHashSet::default();
    seen.insert(banks);

    loop {
        banks = reallocate_cycle(banks);
        cycles += 1;
        if !seen.insert(banks) {
            return (cycles, banks);
        }
    }
}

fn parse_to_arr<const N: usize>(s: &str) -> anyhow::Result<[u32; N]> {
    let s: Result<Vec<u32>, _> = s
        .split_ascii_whitespace()
        .map(|n| n.parse::<u32>())
        .collect();
    let n: Result<[u32; N], _> = s?.try_into();
    n.map_err(|err| anyhow!("Wrong array len: {err:?}"))
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n: [u32; 16] = parse_to_arr(s)?;
    let (cycles, _) = reallocation_cycles(n);
    Ok(format!("{cycles}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n: [u32; 16] = parse_to_arr(s)?;
    let (_, banks) = reallocation_cycles(n);
    let mut cycles = 1;
    let mut cur = reallocate_cycle(banks);

    while cur != banks {
        cur = reallocate_cycle(cur);
        cycles += 1;
    }

    Ok(format!("{cycles}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reallocate_cycle() {
        let banks = [0, 2, 7, 0];
        let next = reallocate_cycle(banks);
        assert_eq!(next, [2, 4, 1, 2]);
        let next = reallocate_cycle(next);
        assert_eq!(next, [3, 1, 2, 3]);
    }

    #[test]
    fn test_cycles() {
        let banks = [0, 2, 7, 0];
        let (cycles, _) = reallocation_cycles(banks);
        assert_eq!(5, cycles);
    }
}

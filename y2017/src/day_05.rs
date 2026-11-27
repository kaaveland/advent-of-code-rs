fn jumps(mut v: Vec<i32>, inc: fn(i32) -> i32) -> usize {
    let mut ip: i32 = 0;
    let mut steps = 0;
    while ip >= 0 && (ip as usize) < v.len() {
        let next = ip + v[ip as usize];
        v[ip as usize] = inc(v[ip as usize]);
        steps += 1;
        ip = next;
    }
    steps
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let v: Result<Vec<_>, _> = s
        .split_ascii_whitespace()
        .map(|n| n.parse::<i32>())
        .collect();
    let n = jumps(v?, |n| n + 1);
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let v: Result<Vec<_>, _> = s
        .split_ascii_whitespace()
        .map(|n| n.parse::<i32>())
        .collect();
    let n = jumps(v?, |n| if n >= 3 { n - 1 } else { n + 1 });
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ex() {
        let v = vec![0, 3, 0, 1, -3];
        assert_eq!(jumps(v, |n| n + 1), 5);
    }
}

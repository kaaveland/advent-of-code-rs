fn forward_one(ix: usize, len: usize) -> usize {
    if ix + 1 == len {
        0
    } else {
        ix + 1
    }
}

fn forward_half(ix: usize, len: usize) -> usize {
    (ix + len / 2).rem_euclid(len)
}

fn captcha_sum(digits: &str, next: fn(usize, usize) -> usize) -> u32 {
    let mut total = 0;
    let d = digits.trim().as_bytes();
    for i in 0..d.len() {
        let ch = d[i] - b'0';
        if d[i] == d[next(i, d.len())] {
            total += ch as u32;
        }
    }
    total
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let n = captcha_sum(s, forward_one);
    Ok(format!("{n}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let n = captcha_sum(s, forward_half);
    Ok(format!("{n}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_p1() {
        assert_eq!(captcha_sum("1122", forward_one), 3);
        assert_eq!(captcha_sum("1111", forward_one), 4);
        assert_eq!(captcha_sum("91212129", forward_one), 9);
    }
}

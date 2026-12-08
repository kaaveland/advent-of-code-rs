fn twist(pos: usize, len: usize, list: &mut [u8]) {
    let size = list.len();
    let ix = (pos..pos + len).map(|i| i % size);
    for (i, j) in ix.clone().zip(ix.rev()).take(len / 2) {
        list.swap(i, j);
    }
}

fn knothash(lengths: &[usize], rope: &mut [u8], pos: &mut usize, skip: &mut usize) {
    for len in lengths.iter() {
        assert!(*len <= rope.len());
        twist(*pos, *len, rope);
        *pos = (*pos + len + *skip) % rope.len();
        *skip += 1;
    }
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let mut rope: Vec<u8> = (0..=255).collect();
    let lengths: Result<Vec<usize>, _> = s.trim().split(",").map(|s| s.parse()).collect();
    knothash(&lengths?, &mut rope, &mut 0, &mut 0);
    let x = rope[0] as u32;
    let y = rope[1] as u32;
    Ok(format!("{}", x * y))
}

fn dense_hash(s: &str) -> String {
    let lengths: Vec<usize> = s
        .trim()
        .as_bytes()
        .iter()
        .map(|b: &u8| *b as usize)
        .chain(vec![17, 31, 73, 47, 23])
        .collect();

    let mut pos = 0;
    let mut skip = 0;
    let mut rope: Vec<u8> = (0..=255).collect();

    for _ in 0..64 {
        knothash(&lengths, &mut rope, &mut pos, &mut skip);
    }

    rope.chunks(16)
        .map(|block| block.iter().fold(0, |acc, b| acc ^ b))
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    Ok(dense_hash(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ex() {
        let lens = vec![3, 4, 1, 5];
        let mut rope = vec![0, 1, 2, 3, 4];
        knothash(&lens, &mut rope, &mut 0, &mut 0);
        assert_eq!(rope, vec![3, 4, 2, 1, 0])
    }

    #[test]
    fn test_dense_hash() {
        assert_eq!(dense_hash(""), "a2582a3a0e66e6e86e3812dcb672a272");
        assert_eq!(dense_hash("AoC 2017"), "33efeb34ea91902bb2f59c9920caa6cd");
        assert_eq!(dense_hash("1,2,3"), "3efbe78a8d82f29979031a4aa0b16a9d");
        assert_eq!(dense_hash("1,2,4"), "63960835bcdc130f0b66d7ff4f6a5a8e");
    }
}

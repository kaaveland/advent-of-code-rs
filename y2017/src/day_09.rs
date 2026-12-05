fn count_groups(s: &str) -> (i32, i32, i32) {
    let mut stream = s.trim().bytes();
    let mut open = 0;
    let mut closed = 0;
    let mut scores = vec![0];
    let mut total = 0;
    let mut garbage = 0;

    while let Some(ch) = stream.next() {
        // start of garbage
        if ch == b'<' {
            while let Some(ch) = stream.next() {
                // canceled; any character that comes after ! should be ignored, including <, >, and even another !.
                if ch == b'!' {
                    stream.next();
                    continue;
                } else if ch == b'>' {
                    break;
                } else {
                    garbage += 1;
                }
            }
        } else if ch == b'{' {
            scores.push(scores.last().unwrap() + 1);
            open += 1;
        } else if ch == b'}' {
            open -= 1;
            closed += 1;
            total += scores.pop().unwrap();
        }
    }
    assert_eq!(open, 0);
    (closed, total, garbage)
}

pub fn part_1(s: &str) -> anyhow::Result<String> {
    let (_, total, _) = count_groups(s);
    Ok(format!("{total}"))
}

pub fn part_2(s: &str) -> anyhow::Result<String> {
    let (_, _, total) = count_groups(s);
    Ok(format!("{total}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_ex() {
        assert_eq!(count_groups("{}").0, 1);
        assert_eq!(count_groups("{{{},{},{{}}}}").0, 6);
        assert_eq!(count_groups("{{<!>},{<!>},{<!>},{<a>}}").0, 2);
        assert_eq!(count_groups("{{<!!>},{<!!>},{<!!>},{<!!>}}").1, 9);
    }
}

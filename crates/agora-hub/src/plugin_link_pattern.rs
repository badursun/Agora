//! ADR-0114 D2, the hub port of apps/web/src/plugins/linkPattern.ts.
const ESCAPABLE: &[u8] = b"\\.[]{}?#$^*+()|";
const RESERVED: &[u8] = b"\\.[]{}?$^*+()|";

fn class_end(pattern: &[u8], start: usize) -> Option<usize> {
    let mut members = Vec::new();
    let mut i = start + 1;
    if pattern.get(i) == Some(&b'^') {
        return None;
    }
    while let Some(&ch) = pattern.get(i) {
        i += 1;
        match ch {
            b']' => {
                if members.is_empty() {
                    return None;
                }
                let mut member = 0;
                while member + 2 < members.len() {
                    if members[member + 1] == b'-' {
                        if members[member] > members[member + 2] {
                            return None;
                        }
                        member += 3;
                    } else {
                        member += 1;
                    }
                }
                return Some(i);
            }
            b'[' => return None,
            b'\\' => {
                members.push(*pattern.get(i).filter(|ch| ESCAPABLE.contains(ch))?);
                i += 1;
            }
            _ => members.push(ch),
        }
    }
    None
}

fn repeat(pattern: &str) -> Option<(usize, usize, usize)> {
    let end = pattern.find('}')?;
    let count = &pattern[1..end];
    let number = |s: &str| {
        if s.is_empty() || !s.bytes().all(|ch| ch.is_ascii_digit()) {
            return None;
        }
        s.parse::<usize>().ok().filter(|n| *n <= 128)
    };
    let (a, b) = count.split_once(',').unwrap_or((count, count));
    let min = number(a)?;
    let max = number(b)?;
    (min <= max).then_some((min, max, end + 1))
}

pub(crate) fn valid(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    if bytes.is_empty() || bytes.len() > 200 || !bytes.iter().all(|b| (b'!'..=b'~').contains(b)) {
        return false;
    }
    let mut prefix = 0;
    let mut in_prefix = true;
    let mut i = 0;
    while let Some(&ch) = bytes.get(i) {
        let literal = ch != b'[';
        match ch {
            b'[' => {
                let Some(end) = class_end(bytes, i) else {
                    return false;
                };
                i = end;
            }
            b'\\' if bytes.get(i + 1).is_some_and(|b| ESCAPABLE.contains(b)) => i += 2,
            ch if RESERVED.contains(&ch) => return false,
            _ => i += 1,
        }
        let (min, max) = match bytes.get(i) {
            Some(b'?') => {
                i += 1;
                (0, 1)
            }
            Some(b'{') => {
                let Some((min, max, len)) = repeat(&pattern[i..]) else {
                    return false;
                };
                i += len;
                (min, max)
            }
            _ => (1, 1),
        };
        if in_prefix && literal {
            prefix += min;
        }
        in_prefix &= literal && min == max;
    }
    prefix >= 2
}

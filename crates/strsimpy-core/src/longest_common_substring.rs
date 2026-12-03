//! Longest common substring lookup shared by Ratcliff-Obershelp.
//!
//! The tie-breaking rule matches Python's `difflib`: prefer the longest
//! substring, then the earliest start in `a`, then the earliest start in `b`.

/// Returns `(length, start_a, start_b)` of the longest common substring of
/// `a` and `b`. Returns `(0, 0, 0)` when there is no common substring.
pub fn longest_common_substring(a: &[char], b: &[char]) -> (usize, usize, usize) {
    if a.is_empty() || b.is_empty() {
        return (0, 0, 0);
    }

    let m = b.len();
    let mut prev = vec![0usize; m + 1];
    let mut curr = vec![0usize; m + 1];
    let mut best = (0usize, 0usize, 0usize);

    for (i, &ca) in a.iter().enumerate() {
        curr[0] = 0;
        for (j, &cb) in b.iter().enumerate() {
            let len = if ca == cb { prev[j] + 1 } else { 0 };
            curr[j + 1] = len;
            if len > 0 {
                let start_a = i + 1 - len;
                let start_b = j + 1 - len;
                if len > best.0
                    || (len == best.0
                        && (start_a < best.1 || (start_a == best.1 && start_b < best.2)))
                {
                    best = (len, start_a, start_b);
                }
            }
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(string: &str) -> Vec<char> {
        string.chars().collect()
    }

    fn longest(s0: &str, s1: &str) -> (usize, usize, usize) {
        longest_common_substring(&chars(s0), &chars(s1))
    }

    #[test]
    fn difflib_examples() {
        assert_eq!(longest("abab", "baba"), (3, 0, 1));
        assert_eq!(longest("aaaa", "aa"), (2, 0, 0));
        assert_eq!(longest("aadcbbddd", "bcd"), (1, 2, 2));
    }

    #[test]
    fn tie_breaking_prefers_earliest_starts() {
        assert_eq!(longest("ab", "ba"), (1, 0, 1));
        assert_eq!(longest("aba", "bab"), (2, 0, 1));
        assert_eq!(longest("a", "aa"), (1, 0, 0));
    }

    #[test]
    fn no_common_substring() {
        assert_eq!(longest("abc", "xyz"), (0, 0, 0));
        assert_eq!(longest("", ""), (0, 0, 0));
        assert_eq!(longest("", "abc"), (0, 0, 0));
        assert_eq!(longest("abc", ""), (0, 0, 0));
    }

    #[test]
    fn handles_unicode() {
        assert_eq!(longest("上海市", "海市蜃楼"), (2, 1, 0));
    }

    #[test]
    fn matches_brute_force() {
        for a in all_strings(4) {
            for b in all_strings(4) {
                assert_eq!(
                    longest_common_substring(&a, &b),
                    brute_force(&a, &b),
                    "a={a:?}, b={b:?}"
                );
            }
        }
    }

    /// Naive reference implementation using the same tie-breaking rule.
    fn brute_force(a: &[char], b: &[char]) -> (usize, usize, usize) {
        let mut best = (0usize, 0usize, 0usize);
        for (i, &ca) in a.iter().enumerate() {
            for (j, &cb) in b.iter().enumerate() {
                if ca != cb {
                    continue;
                }
                let mut len = 1;
                while i + len < a.len() && j + len < b.len() && a[i + len] == b[j + len] {
                    len += 1;
                }
                if len > best.0 || (len == best.0 && (i < best.1 || (i == best.1 && j < best.2))) {
                    best = (len, i, j);
                }
            }
        }
        best
    }

    /// All strings over `{'a', 'b'}` with length up to `max_len`.
    fn all_strings(max_len: usize) -> Vec<Vec<char>> {
        let mut all = vec![Vec::new()];
        let mut frontier = vec![Vec::new()];
        for _ in 0..max_len {
            let mut next = Vec::new();
            for prefix in &frontier {
                for c in ['a', 'b'] {
                    let mut string = prefix.clone();
                    string.push(c);
                    next.push(string);
                }
            }
            all.extend(next.iter().cloned());
            frontier = next;
        }
        all
    }
}

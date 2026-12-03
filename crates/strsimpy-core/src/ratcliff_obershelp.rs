//! Ratcliff-Obershelp (Gestalt pattern matching) similarity.
//!
//! The algorithm repeatedly finds the longest common substring of two
//! sequences, counts it, and recurses on the parts to its left and right.
//! The recursion is implemented with an explicit stack.
//!
//! The longest-common-substring tie-breaking follows Python's `difflib`
//! (earliest start in the first string, then earliest start in the second),
//! which makes the measure asymmetric for some inputs.

use crate::longest_common_substring::longest_common_substring;

/// Ratcliff-Obershelp similarity.
///
/// Returns `2 * matched / (len(s0) + len(s1))`, where `matched` is the number
/// of characters collected by the recursive longest-common-substring passes.
pub fn similarity(s0: &str, s1: &str) -> f64 {
    let a: Vec<char> = s0.chars().collect();
    let b: Vec<char> = s1.chars().collect();

    if a == b {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }

    let mut matched = 0usize;
    let mut stack = vec![(0usize, a.len(), 0usize, b.len())];
    while let Some((a0, a1, b0, b1)) = stack.pop() {
        if a0 >= a1 || b0 >= b1 {
            continue;
        }
        let (len, start_a, start_b) = longest_common_substring(&a[a0..a1], &b[b0..b1]);
        if len == 0 {
            continue;
        }
        let start_a = a0 + start_a;
        let start_b = b0 + start_b;
        matched += len;
        stack.push((start_a + len, a1, start_b + len, b1));
        stack.push((a0, start_a, b0, start_b));
    }

    2.0 * matched as f64 / (a.len() + b.len()) as f64
}

/// `1.0 - [`similarity`]`.
pub fn distance(s0: &str, s1: &str) -> f64 {
    1.0 - similarity(s0, s1)
}

/// A [`RatcliffObershelp`] similarity calculator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct RatcliffObershelp;

impl RatcliffObershelp {
    pub fn new() -> Self {
        Self
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-12,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn examples() {
        assert_close(similarity("abcd", "bcde"), 0.75);
        assert_close(similarity("abab", "baba"), 0.75);
        assert_close(
            similarity("GESTALT PATTERN MATCHING", "GESTALT PRACTICE"),
            0.6,
        );
        assert_close(similarity("abcabc", "abc"), 2.0 / 3.0);
        assert_eq!(similarity("", ""), 1.0);
        assert_eq!(similarity("", "abc"), 0.0);
        assert_eq!(similarity("abc", ""), 0.0);
    }

    #[test]
    fn difflib_tie_breaking_makes_it_asymmetric() {
        assert_close(similarity("bcd", "aadcbbddd"), 1.0 / 3.0);
        assert_close(similarity("aadcbbddd", "bcd"), 1.0 / 6.0);
    }

    #[test]
    fn whitespace_is_not_normalized() {
        assert_close(similarity("a b", "ab"), 0.8);
    }

    #[test]
    fn unicode() {
        assert_eq!(similarity("上海", "上海"), 1.0);
        assert_close(similarity("上海", "上每"), 0.5);
        assert_close(similarity("上海市", "上海"), 0.8);
    }

    #[test]
    fn long_strings_do_not_overflow_the_stack() {
        let a = "a".repeat(1000);
        let b = "a".repeat(999);
        assert_close(similarity(&a, &b), 0.9994997498749375);
    }

    #[test]
    fn distance_is_one_minus_similarity() {
        let cases = [
            ("abcd", "bcde"),
            ("", ""),
            ("", "abc"),
            ("上海", "上每"),
            ("bcd", "aadcbbddd"),
        ];
        for (s0, s1) in cases {
            assert_close(distance(s0, s1), 1.0 - similarity(s0, s1));
        }
    }

    #[test]
    fn struct_delegates_to_functions() {
        let ratcliff = RatcliffObershelp::new();
        assert_eq!(
            ratcliff.similarity("abcd", "bcde"),
            similarity("abcd", "bcde")
        );
        assert_eq!(ratcliff.distance("abcd", "bcde"), distance("abcd", "bcde"));
    }

    #[test]
    fn matches_recursive_reference() {
        for a in all_strings(4) {
            for b in all_strings(4) {
                let s0: String = a.iter().collect();
                let s1: String = b.iter().collect();
                let actual = similarity(&s0, &s1);
                let expected = if a.is_empty() && b.is_empty() {
                    1.0
                } else {
                    2.0 * reference_matched(&a, &b) as f64 / (a.len() + b.len()) as f64
                };
                assert_eq!(actual, expected, "a={a:?}, b={b:?}");
            }
        }
    }

    /// Simple recursive reference implementation using the same helper.
    fn reference_matched(a: &[char], b: &[char]) -> usize {
        if a.is_empty() || b.is_empty() {
            return 0;
        }
        let (len, start_a, start_b) = longest_common_substring(a, b);
        if len == 0 {
            return 0;
        }
        len + reference_matched(&a[..start_a], &b[..start_b])
            + reference_matched(&a[start_a + len..], &b[start_b + len..])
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

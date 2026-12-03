//! MLIPNS binary similarity.
//!
//! MLIPNS reports whether two strings are similar (`1.0`) or not (`0.0`). The
//! decision starts from the Hamming distance between the inputs and then
//! tolerates up to `max_mismatches` mismatching positions, accepting the pair
//! once the remaining mismatch fraction falls to `threshold` or below.
//!
//! This ports the TextDistance/talisman implementation.

/// MLIPNS similarity.
///
/// Returns `1.0` when the strings are considered similar and `0.0` otherwise.
/// `threshold` is the maximum mismatch fraction still accepted, and
/// `max_mismatches` bounds the number of tolerated mismatches.
pub fn similarity(s0: &str, s1: &str, threshold: f64, max_mismatches: usize) -> f64 {
    let a: Vec<char> = s0.chars().collect();
    let b: Vec<char> = s1.chars().collect();

    if a == b {
        return 1.0;
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }

    // Hamming distance over the overlapping prefix plus the length difference.
    let mut ham = 0i64;
    for (ca, cb) in a.iter().zip(b.iter()) {
        if ca != cb {
            ham += 1;
        }
    }
    let common = a.len().min(b.len());
    ham += (a.len() - common) as i64 + (b.len() - common) as i64;

    let mut maxlen = a.len().max(b.len()) as i64;
    let mut mismatches = 0i64;
    while mismatches <= max_mismatches as i64 {
        if maxlen == 0 {
            return 1.0;
        }
        if 1.0 - (maxlen - ham) as f64 / maxlen as f64 <= threshold {
            return 1.0;
        }
        mismatches += 1;
        ham -= 1;
        maxlen -= 1;
    }

    if maxlen == 0 {
        1.0
    } else {
        0.0
    }
}

/// `1.0 - [`similarity`]`.
pub fn distance(s0: &str, s1: &str, threshold: f64, max_mismatches: usize) -> f64 {
    1.0 - similarity(s0, s1, threshold, max_mismatches)
}

/// An [`MLIPNS`] similarity calculator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MLIPNS {
    threshold: f64,
    max_mismatches: usize,
}

impl MLIPNS {
    pub fn new(threshold: f64, max_mismatches: usize) -> Self {
        Self {
            threshold,
            max_mismatches,
        }
    }

    pub fn threshold(&self) -> f64 {
        self.threshold
    }

    pub fn max_mismatches(&self) -> usize {
        self.max_mismatches
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, self.threshold, self.max_mismatches)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.threshold, self.max_mismatches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT_THRESHOLD: f64 = 0.25;
    const DEFAULT_MAX_MISMATCHES: usize = 2;

    fn sim(s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, DEFAULT_THRESHOLD, DEFAULT_MAX_MISMATCHES)
    }

    #[test]
    fn textdistance_examples() {
        let cases = [
            ("", "", 1.0),
            ("a", "", 0.0),
            ("", "a", 0.0),
            ("a", "a", 1.0),
            ("ab", "a", 1.0),
            ("abc", "abc", 1.0),
            ("abc", "abcde", 1.0),
            ("abcg", "abcdeg", 1.0),
            ("abcg", "abcdefg", 0.0),
            ("Tomato", "Tamato", 1.0),
            ("ato", "Tam", 1.0),
        ];
        for (s0, s1, expected) in cases {
            assert_eq!(sim(s0, s1), expected, "similarity({s0:?}, {s1:?})");
        }
    }

    #[test]
    fn short_strings_are_permissive() {
        assert_eq!(sim("ab", "cd"), 1.0);
        assert_eq!(sim("上海", "北京"), 1.0);
        assert_eq!(sim("abcd", "wxyz"), 0.0);
    }

    #[test]
    fn threshold_is_configurable() {
        assert_eq!(MLIPNS::new(0.5, 2).similarity("abcg", "abcdefg"), 1.0);
        // With threshold 0, the second iteration (after one forgiven
        // mismatch) still reaches a similarity of exactly 0.
        assert_eq!(MLIPNS::new(0.0, 2).similarity("abcd", "abce"), 1.0);
        assert_eq!(MLIPNS::new(0.0, 0).similarity("abcd", "abce"), 0.0);
    }

    #[test]
    fn result_is_binary_and_symmetric() {
        let cases = [
            ("abcg", "abcdefg"),
            ("Tomato", "Tamato"),
            ("上海", "北京"),
            ("ato", "Tam"),
            ("abcd", "abce"),
        ];
        for (s0, s1) in cases {
            let forward = sim(s0, s1);
            let backward = sim(s1, s0);
            assert!(
                forward == 0.0 || forward == 1.0,
                "similarity({s0:?}, {s1:?}) = {forward} is not binary"
            );
            assert_eq!(forward, backward, "asymmetry for ({s0:?}, {s1:?})");
        }
    }

    #[test]
    fn distance_is_one_minus_similarity() {
        let cases = [
            ("", ""),
            ("abcg", "abcdefg"),
            ("Tomato", "Tamato"),
            ("上海", "北京"),
        ];
        for (s0, s1) in cases {
            assert_eq!(
                distance(s0, s1, DEFAULT_THRESHOLD, DEFAULT_MAX_MISMATCHES),
                1.0 - sim(s0, s1)
            );
        }
    }

    #[test]
    fn struct_delegates_to_functions() {
        let mlipns = MLIPNS::new(0.5, 2);
        assert_eq!(mlipns.threshold(), 0.5);
        assert_eq!(mlipns.max_mismatches(), 2);
        assert_eq!(
            mlipns.similarity("abcg", "abcdefg"),
            similarity("abcg", "abcdefg", 0.5, 2)
        );
        assert_eq!(
            mlipns.distance("abcg", "abcdefg"),
            distance("abcg", "abcdefg", 0.5, 2)
        );
    }
}

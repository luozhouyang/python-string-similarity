//! Tversky index over shingle sets.
//!
//! The Tversky index generalizes the Jaccard index with independent weights
//! for the two set differences:
//!
//! `|V0 inter V1| / (|V0 inter V1| + alpha * |V0 - V1| + beta * |V1 - V0|)`.
//!
//! Only distinct shingles are considered (set semantics, not multiset).
//! Setting `alpha == beta == 1.0` yields the Jaccard index; setting
//! `alpha == beta == 0.5` yields the Sorensen-Dice coefficient.

use std::collections::{HashMap, HashSet};

use crate::shingle;

/// Tversky similarity with the given shingle length and weights.
///
/// Identical strings are similar with 1.0, including the empty pair. When two
/// different strings produce two empty profiles (for example, both are shorter
/// than `k`), the similarity is 0.0 rather than a division by zero.
pub fn similarity(s0: &str, s1: &str, k: usize, alpha: f64, beta: f64) -> f64 {
    debug_assert!(alpha >= 0.0 && beta >= 0.0 && alpha + beta > 0.0);
    if s0 == s1 {
        return 1.0;
    }
    let profile0 = shingle::profile(s0, k);
    let profile1 = shingle::profile(s1, k);
    let set0: HashSet<&String> = profile0.keys().collect();
    let set1: HashSet<&String> = profile1.keys().collect();
    let intersection = set0.intersection(&set1).count();
    let a_diff = set0.len() - intersection;
    let b_diff = set1.len() - intersection;
    let denominator = intersection as f64 + alpha * a_diff as f64 + beta * b_diff as f64;
    if denominator == 0.0 {
        return 0.0;
    }
    intersection as f64 / denominator
}

/// `1.0 - similarity(s0, s1, k, alpha, beta)`.
pub fn distance(s0: &str, s1: &str, k: usize, alpha: f64, beta: f64) -> f64 {
    1.0 - similarity(s0, s1, k, alpha, beta)
}

/// A [`Tversky`] similarity calculator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tversky {
    k: usize,
    alpha: f64,
    beta: f64,
}

impl Tversky {
    pub fn new(k: usize, alpha: f64, beta: f64) -> Self {
        Self { k, alpha, beta }
    }

    pub fn k(&self) -> usize {
        self.k
    }

    pub fn alpha(&self) -> f64 {
        self.alpha
    }

    pub fn beta(&self) -> f64 {
        self.beta
    }

    pub fn profile(&self, string: &str) -> HashMap<String, usize> {
        shingle::profile(string, self.k)
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, self.k, self.alpha, self.beta)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.k, self.alpha, self.beta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jaccard;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-12,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn unit_weights_equal_jaccard() {
        assert_close(similarity("abc", "bcd", 1, 1.0, 1.0), 0.5);
        assert_close(distance("abc", "bcd", 1, 1.0, 1.0), 0.5);

        let cases = [
            ("night", "nacht", 2),
            ("abc", "abd", 1),
            ("", "", 3),
            ("a", "b", 3),
            ("上海", "上海市", 2),
            ("aaa", "aa", 2),
        ];
        for (s0, s1, k) in cases {
            assert_close(
                similarity(s0, s1, k, 1.0, 1.0),
                jaccard::similarity(s0, s1, k),
            );
            assert_close(distance(s0, s1, k, 1.0, 1.0), jaccard::distance(s0, s1, k));
        }
    }

    #[test]
    fn balanced_weights_equal_sorensen_dice() {
        assert_close(similarity("abc", "bcd", 1, 0.5, 0.5), 2.0 / 3.0);
    }

    #[test]
    fn asymmetric_weights_favour_one_side() {
        let tversky = Tversky::new(1, 1.0, 0.0);
        assert_close(tversky.similarity("abc", "ab"), 2.0 / 3.0);
        assert_close(tversky.similarity("ab", "abc"), 1.0);
        assert_close(tversky.distance("ab", "abc"), 0.0);
    }

    #[test]
    fn known_values() {
        assert_close(similarity("night", "nacht", 2, 1.0, 1.0), 1.0 / 7.0);
        assert_close(distance("night", "nacht", 2, 1.0, 1.0), 6.0 / 7.0);
    }

    #[test]
    fn profiles_are_sets_not_multisets() {
        assert_eq!(similarity("aaa", "aa", 2, 1.0, 1.0), 1.0);
    }

    #[test]
    fn whitespace_is_normalized_before_shingling() {
        assert_eq!(similarity("a b", "a  b", 3, 1.0, 1.0), 1.0);
    }

    #[test]
    fn empty_profiles_of_different_strings() {
        assert_eq!(similarity("a", "b", 3, 1.0, 1.0), 0.0);
        assert_eq!(distance("a", "b", 3, 1.0, 1.0), 1.0);
    }

    #[test]
    fn identical_strings() {
        assert_eq!(similarity("", "", 3, 1.0, 1.0), 1.0);
        assert_eq!(distance("", "", 3, 1.0, 1.0), 0.0);
        assert_eq!(similarity("Shanghai", "Shanghai", 2, 1.0, 1.0), 1.0);
    }

    #[test]
    fn symmetry_holds_when_weights_are_equal() {
        let cases = [
            ("night", "nacht"),
            ("abc", "bcd"),
            ("上海", "上海市"),
            ("", "abc"),
        ];
        for (s0, s1) in cases {
            assert_close(
                similarity(s0, s1, 2, 0.5, 0.5),
                similarity(s1, s0, 2, 0.5, 0.5),
            );
        }
    }

    #[test]
    fn struct_stores_parameters_and_delegates() {
        let tversky = Tversky::new(2, 0.75, 0.25);
        assert_eq!(tversky.k(), 2);
        assert_eq!(tversky.alpha(), 0.75);
        assert_eq!(tversky.beta(), 0.25);
        assert_eq!(tversky.profile("aaaa"), shingle::profile("aaaa", 2));
        assert_close(
            tversky.similarity("abc", "bcd"),
            similarity("abc", "bcd", 2, 0.75, 0.25),
        );
        assert_close(
            tversky.distance("abc", "bcd"),
            distance("abc", "bcd", 2, 0.75, 0.25),
        );
    }
}

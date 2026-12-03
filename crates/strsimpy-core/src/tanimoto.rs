//! Tanimoto similarity and distance over shingle sets.
//!
//! For sets the Tanimoto coefficient is exactly the Jaccard index
//! (`|V0 inter V1| / |V0 union V1|`), so this module delegates to
//! [`crate::jaccard`] to keep the two measures identical.
//!
//! This is the standard set Tanimoto, not TextDistance's `log2` variant.

use std::collections::HashMap;

use crate::jaccard;
use crate::shingle;

/// Tanimoto similarity: `|V0 inter V1| / |V0 union V1|` over shingle sets.
///
/// Identical strings are similar with 1.0, including the empty pair. Two
/// different strings with empty profiles (for example, both shorter than `k`)
/// are similar with 0.0.
pub fn similarity(s0: &str, s1: &str, k: usize) -> f64 {
    jaccard::similarity(s0, s1, k)
}

/// `1.0 - similarity(s0, s1, k)`.
pub fn distance(s0: &str, s1: &str, k: usize) -> f64 {
    jaccard::distance(s0, s1, k)
}

/// A [`Tanimoto`] similarity calculator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tanimoto {
    k: usize,
}

impl Tanimoto {
    pub fn new(k: usize) -> Self {
        Self { k }
    }

    pub fn k(&self) -> usize {
        self.k
    }

    pub fn profile(&self, string: &str) -> HashMap<String, usize> {
        shingle::profile(string, self.k)
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, self.k)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: [(&str, &str, usize); 6] = [
        ("night", "nacht", 2),
        ("abc", "abd", 1),
        ("", "", 3),
        ("a", "b", 3),
        ("上海", "上海市", 2),
        ("aaa", "aa", 2),
    ];

    #[test]
    fn matches_jaccard() {
        for (s0, s1, k) in CORPUS {
            assert_eq!(similarity(s0, s1, k), jaccard::similarity(s0, s1, k));
            assert_eq!(distance(s0, s1, k), jaccard::distance(s0, s1, k));
        }
    }

    #[test]
    fn known_values() {
        assert!((similarity("night", "nacht", 2) - 1.0 / 7.0).abs() < 1e-12);
        assert!((distance("night", "nacht", 2) - 6.0 / 7.0).abs() < 1e-12);
    }

    #[test]
    fn struct_stores_k_and_delegates() {
        let tanimoto = Tanimoto::new(2);
        assert_eq!(tanimoto.k(), 2);
        assert_eq!(tanimoto.profile("night"), shingle::profile("night", 2));
        assert_eq!(
            tanimoto.similarity("night", "nacht"),
            similarity("night", "nacht", 2)
        );
        assert_eq!(
            tanimoto.distance("night", "nacht"),
            distance("night", "nacht", 2)
        );
    }
}

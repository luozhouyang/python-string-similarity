//! Monge-Elkan similarity over whitespace-separated tokens.
//!
//! Each token of the first string is matched with its best match in the
//! second string and the results are averaged over the first string:
//!
//! `ME(tokens0, tokens1) = (1 / |tokens0|) * sum over a of max over b of sim(a, b)`.
//!
//! A symmetric variant averages `ME(tokens0, tokens1)` and
//! `ME(tokens1, tokens0)`. This follows the standard definition; it does not
//! reproduce TextDistance's multi-token implementation, which divides the
//! aggregate by `|tokens0| * |tokens0|`.

use crate::jaro_winkler;
use crate::normalized_levenshtein;
use crate::shingle;

/// The measure used to compare individual tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerSimilarity {
    JaroWinkler,
    NormalizedLevenshtein,
}

impl InnerSimilarity {
    /// Similarity between two tokens using the selected measure.
    pub fn similarity(self, a: &str, b: &str) -> f64 {
        match self {
            InnerSimilarity::JaroWinkler => jaro_winkler::similarity(a, b),
            InnerSimilarity::NormalizedLevenshtein => normalized_levenshtein::similarity(a, b),
        }
    }
}

/// Monge-Elkan similarity between two token slices.
///
/// Each token of `tokens0` contributes its best inner similarity to a token of
/// `tokens1`; the contributions are averaged over `tokens0`. Two empty token
/// slices are similar with 1.0, while exactly one empty slice yields 0.0.
///
/// When `symmetric` is true, the average of both matching directions is
/// returned.
pub fn similarity_tokens(
    tokens0: &[&str],
    tokens1: &[&str],
    inner: InnerSimilarity,
    symmetric: bool,
) -> f64 {
    let forward = one_directional(tokens0, tokens1, inner);
    if !symmetric {
        return forward;
    }
    let backward = one_directional(tokens1, tokens0, inner);
    (forward + backward) / 2.0
}

/// Monge-Elkan similarity between the whitespace-separated tokens of `s0` and
/// `s1`.
pub fn similarity(s0: &str, s1: &str, inner: InnerSimilarity, symmetric: bool) -> f64 {
    let tokens0 = shingle::split_whitespace(s0);
    let tokens1 = shingle::split_whitespace(s1);
    similarity_tokens(&tokens0, &tokens1, inner, symmetric)
}

/// `1.0 - similarity(s0, s1, inner, symmetric)`.
pub fn distance(s0: &str, s1: &str, inner: InnerSimilarity, symmetric: bool) -> f64 {
    1.0 - similarity(s0, s1, inner, symmetric)
}

fn one_directional(tokens0: &[&str], tokens1: &[&str], inner: InnerSimilarity) -> f64 {
    if tokens0.is_empty() || tokens1.is_empty() {
        return if tokens0.is_empty() && tokens1.is_empty() {
            1.0
        } else {
            0.0
        };
    }

    let mut aggregate = 0.0;
    for &a in tokens0 {
        let best = tokens1
            .iter()
            .map(|&b| inner.similarity(a, b))
            .fold(0.0_f64, f64::max);
        aggregate += best;
    }
    aggregate / tokens0.len() as f64
}

/// A [`MongeElkan`] similarity calculator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MongeElkan {
    inner: InnerSimilarity,
    symmetric: bool,
}

impl MongeElkan {
    pub fn new(inner: InnerSimilarity, symmetric: bool) -> Self {
        Self { inner, symmetric }
    }

    pub fn inner(&self) -> InnerSimilarity {
        self.inner
    }

    pub fn symmetric(&self) -> bool {
        self.symmetric
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, self.inner, self.symmetric)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.inner, self.symmetric)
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
    fn single_token_jaro_winkler_values() {
        let metric = MongeElkan::new(InnerSimilarity::JaroWinkler, false);
        assert_close(metric.similarity("Niall", "Neal"), 0.805);
        assert_close(metric.similarity("Niall", "Nigel"), 0.7866666666666667);
    }

    #[test]
    fn multi_token_uses_standard_average() {
        let metric = MongeElkan::new(InnerSimilarity::JaroWinkler, false);
        assert_close(metric.similarity("a b", "b c"), 0.5);
        assert_close(metric.similarity("new york", "york new"), 1.0);
    }

    #[test]
    fn symmetric_variant_averages_both_directions() {
        assert_close(
            similarity_tokens(&["a", "b"], &["a"], InnerSimilarity::JaroWinkler, true),
            0.75,
        );
    }

    #[test]
    fn empty_token_slices() {
        let inner = InnerSimilarity::JaroWinkler;
        assert_eq!(similarity_tokens(&[], &[], inner, false), 1.0);
        assert_eq!(similarity_tokens(&[], &["a"], inner, false), 0.0);
        assert_eq!(similarity_tokens(&["a"], &[], inner, false), 0.0);
        assert_eq!(similarity_tokens(&[], &[], inner, true), 1.0);
        assert_eq!(similarity_tokens(&[], &["a"], inner, true), 0.0);
    }

    #[test]
    fn whitespace_only_strings_have_no_tokens() {
        let inner = InnerSimilarity::JaroWinkler;
        assert_eq!(similarity("", "", inner, false), 1.0);
        assert_eq!(similarity("", "a", inner, false), 0.0);
        assert_eq!(similarity("a", "", inner, false), 0.0);
        assert_eq!(similarity("   ", " \t\n", inner, true), 1.0);
        assert_eq!(similarity("   ", "a", inner, true), 0.0);
        assert_eq!(distance("   ", "a", inner, true), 1.0);
    }

    #[test]
    fn normalized_levenshtein_inner() {
        let metric = MongeElkan::new(InnerSimilarity::NormalizedLevenshtein, false);
        assert_close(metric.similarity("abc", "abd"), 2.0 / 3.0);
        assert_close(metric.distance("abc", "abd"), 1.0 / 3.0);
        assert_close(
            similarity_tokens(
                &["ab", "cd"],
                &["ab", "ce"],
                InnerSimilarity::NormalizedLevenshtein,
                false,
            ),
            0.75,
        );
    }

    #[test]
    fn repeated_tokens() {
        assert_eq!(
            similarity_tokens(
                &["a", "a"],
                &["a", "b"],
                InnerSimilarity::JaroWinkler,
                false
            ),
            1.0
        );
        assert_close(
            similarity_tokens(
                &["ab", "ab"],
                &["ac", "ad"],
                InnerSimilarity::NormalizedLevenshtein,
                false,
            ),
            0.5,
        );
    }

    #[test]
    fn inner_similarity_delegates() {
        assert_close(
            InnerSimilarity::JaroWinkler.similarity("martha", "marhta"),
            jaro_winkler::similarity("martha", "marhta"),
        );
        assert_close(
            InnerSimilarity::NormalizedLevenshtein.similarity("kitten", "sitting"),
            normalized_levenshtein::similarity("kitten", "sitting"),
        );
    }

    #[test]
    fn struct_stores_settings_and_delegates() {
        let metric = MongeElkan::new(InnerSimilarity::NormalizedLevenshtein, true);
        assert_eq!(metric.inner(), InnerSimilarity::NormalizedLevenshtein);
        assert!(metric.symmetric());
        assert_close(
            metric.similarity("Niall", "Neal"),
            similarity(
                "Niall",
                "Neal",
                InnerSimilarity::NormalizedLevenshtein,
                true,
            ),
        );
        assert_close(
            metric.distance("Niall", "Neal"),
            distance(
                "Niall",
                "Neal",
                InnerSimilarity::NormalizedLevenshtein,
                true,
            ),
        );
    }
}

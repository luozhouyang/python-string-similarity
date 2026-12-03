//! Smith-Waterman local sequence alignment with linear gap penalties.
//!
//! Local alignment seeks the highest-scoring alignment of a contiguous
//! substring of the source with a contiguous substring of the target, so
//! unrelated prefixes and suffixes are ignored.

use crate::alignment::{AlignmentOp, ScoredAlignment};

/// A Smith-Waterman local alignment scorer.
///
/// `match_score` is added for every pair of equal characters, `mismatch_score`
/// (normally negative) is added for every pair of unequal characters, and each
/// gap column subtracts `gap_cost`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmithWaterman {
    match_score: f64,
    mismatch_score: f64,
    gap_cost: f64,
}

impl SmithWaterman {
    /// Creates a scorer with the given match, mismatch and gap parameters.
    ///
    /// All parameters must be finite and `gap_cost` must be non-negative.
    pub fn new(match_score: f64, mismatch_score: f64, gap_cost: f64) -> Self {
        debug_assert!(match_score.is_finite(), "match_score must be finite");
        debug_assert!(mismatch_score.is_finite(), "mismatch_score must be finite");
        debug_assert!(
            gap_cost.is_finite() && gap_cost >= 0.0,
            "gap_cost must be finite and non-negative"
        );
        Self {
            match_score,
            mismatch_score,
            gap_cost,
        }
    }

    /// Returns the score added for equal characters.
    pub fn match_score(&self) -> f64 {
        self.match_score
    }

    /// Returns the score added for unequal characters.
    pub fn mismatch_score(&self) -> f64 {
        self.mismatch_score
    }

    /// Returns the cost subtracted for each gap column.
    pub fn gap_cost(&self) -> f64 {
        self.gap_cost
    }

    fn substitution_score(&self, a: char, b: char) -> f64 {
        if a == b {
            self.match_score
        } else {
            self.mismatch_score
        }
    }

    /// Returns the best local alignment score of `s0` and `s1`.
    ///
    /// The score is the maximum entry of the local dynamic-programming matrix,
    /// not necessarily its bottom-right cell. Only two rolling rows are kept,
    /// so memory usage is O(min(m, n)).
    pub fn score(&self, s0: &str, s1: &str) -> f64 {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        // The score is symmetric in both strings, so keep the shorter one in
        // the rolling row.
        let (a, b) = if a.len() < b.len() {
            (&b, &a)
        } else {
            (&a, &b)
        };

        let gap = self.gap_cost;
        let mut previous = vec![0.0; b.len() + 1];
        let mut current = vec![0.0; b.len() + 1];
        let mut best = 0.0_f64;

        for &ch0 in a.iter() {
            current[0] = 0.0;
            for (j, &ch1) in b.iter().enumerate() {
                let diagonal = previous[j] + self.substitution_score(ch0, ch1);
                let deletion = previous[j + 1] - gap;
                let insertion = current[j] - gap;
                let value = diagonal.max(deletion).max(insertion).max(0.0);
                current[j + 1] = value;
                if value > best {
                    best = value;
                }
            }
            std::mem::swap(&mut previous, &mut current);
        }

        best
    }

    /// Returns a best-scoring local alignment of `s0` and `s1`.
    ///
    /// The operations are in application order and cover a contiguous substring
    /// of `s0` and a contiguous substring of `s1`; their scores under this
    /// scorer sum to [`ScoredAlignment::score`]. If no positive-scoring local
    /// alignment exists, the score is zero and no operations are returned.
    ///
    /// The traceback starts at the first matrix cell, scanned row by row, that
    /// holds the strictly greatest score. While tracing it prefers the diagonal
    /// move (match or substitution), then the deletion move (up), then the
    /// insertion move (left), among the moves that preserve the cell score.
    pub fn alignment(&self, s0: &str, s1: &str) -> ScoredAlignment {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        let (n, m) = (a.len(), b.len());
        let gap = self.gap_cost;

        let mut matrix = vec![vec![0.0; m + 1]; n + 1];
        let mut best = 0.0_f64;
        let mut best_i = 0;
        let mut best_j = 0;

        for i in 1..=n {
            for j in 1..=m {
                let diagonal = matrix[i - 1][j - 1] + self.substitution_score(a[i - 1], b[j - 1]);
                let deletion = matrix[i - 1][j] - gap;
                let insertion = matrix[i][j - 1] - gap;
                let value = diagonal.max(deletion).max(insertion).max(0.0);
                matrix[i][j] = value;
                if value > best {
                    best = value;
                    best_i = i;
                    best_j = j;
                }
            }
        }

        let mut i = best_i;
        let mut j = best_j;
        let mut ops = Vec::new();

        // Each cell is the maximum of the expressions recomputed below, so one
        // of the comparisons is exact even for floating-point scores.
        while i > 0 && j > 0 && matrix[i][j] > 0.0 {
            if matrix[i][j] == matrix[i - 1][j - 1] + self.substitution_score(a[i - 1], b[j - 1]) {
                ops.push(if a[i - 1] == b[j - 1] {
                    AlignmentOp::Match {
                        source: i - 1,
                        target: j - 1,
                    }
                } else {
                    AlignmentOp::Substitute {
                        source: i - 1,
                        target: j - 1,
                    }
                });
                i -= 1;
                j -= 1;
            } else if matrix[i][j] == matrix[i - 1][j] - gap {
                ops.push(AlignmentOp::Delete { source: i - 1 });
                i -= 1;
            } else {
                debug_assert!(
                    matrix[i][j] == matrix[i][j - 1] - gap,
                    "no consistent traceback move"
                );
                ops.push(AlignmentOp::Insert { target: j - 1 });
                j -= 1;
            }
        }

        ops.reverse();
        ScoredAlignment { score: best, ops }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-12;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= EPSILON,
            "expected {expected}, got {actual}"
        );
    }

    fn scorer() -> SmithWaterman {
        SmithWaterman::new(1.0, -1.0, 1.0)
    }

    fn op_score(op: AlignmentOp) -> f64 {
        match op {
            AlignmentOp::Match { .. } => 1.0,
            AlignmentOp::Substitute { .. } => -1.0,
            AlignmentOp::Insert { .. } | AlignmentOp::Delete { .. } => -1.0,
        }
    }

    /// Applies `alignment` and checks that it covers contiguous substrings of
    /// both strings, rebuilds those substrings and sums to the reported score.
    fn assert_consistent(alignment: &ScoredAlignment, s0: &str, s1: &str) {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();

        if alignment.ops.is_empty() {
            assert_close(alignment.score, 0.0);
            return;
        }

        let mut source_indices = Vec::new();
        let mut target_indices = Vec::new();
        let mut rebuilt_source = Vec::new();
        let mut rebuilt_target = Vec::new();
        let mut total = 0.0;

        for &op in &alignment.ops {
            total += op_score(op);
            match op {
                AlignmentOp::Match { source, target } => {
                    assert_eq!(a[source], b[target], "match aligns unequal characters");
                    source_indices.push(source);
                    target_indices.push(target);
                    rebuilt_source.push(a[source]);
                    rebuilt_target.push(b[target]);
                }
                AlignmentOp::Substitute { source, target } => {
                    assert_ne!(a[source], b[target], "substitute aligns equal characters");
                    source_indices.push(source);
                    target_indices.push(target);
                    rebuilt_source.push(a[source]);
                    rebuilt_target.push(b[target]);
                }
                AlignmentOp::Insert { target } => {
                    target_indices.push(target);
                    rebuilt_target.push(b[target]);
                }
                AlignmentOp::Delete { source } => {
                    source_indices.push(source);
                    rebuilt_source.push(a[source]);
                }
            }
        }

        assert!(
            source_indices.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "source indices are not contiguous"
        );
        assert!(
            target_indices.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "target indices are not contiguous"
        );

        let source_range = source_indices[0]..=*source_indices.last().unwrap();
        let target_range = target_indices[0]..=*target_indices.last().unwrap();
        assert_eq!(
            rebuilt_source.as_slice(),
            &a[source_range],
            "source substring mismatch"
        );
        assert_eq!(
            rebuilt_target.as_slice(),
            &b[target_range],
            "target substring mismatch"
        );
        assert_close(total, alignment.score);
    }

    #[test]
    fn scores() {
        let scorer = scorer();
        assert_close(scorer.score("GATTACA", "GCATGCU"), 2.0);
        assert_close(scorer.score("AGACTAGTTAC", "CGAGACGT"), 4.0);
        assert_close(scorer.score("kitten", "sitting"), 3.0);
        assert_close(scorer.score("abc", "xyz"), 0.0);
        assert_close(scorer.score("上海", "上海市"), 2.0);
    }

    #[test]
    fn empty_strings_and_no_match() {
        let scorer = scorer();
        assert_close(scorer.score("", ""), 0.0);
        assert_close(scorer.score("", "abc"), 0.0);
        assert_close(scorer.score("abc", ""), 0.0);
        assert!(scorer.alignment("abc", "xyz").ops.is_empty());
        assert!(scorer.alignment("", "").ops.is_empty());
    }

    #[test]
    fn score_is_symmetric() {
        let scorer = scorer();
        let cases = [
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("abc", "xyz"),
            ("", "abc"),
            ("上海", "上海市"),
        ];
        for (s0, s1) in cases {
            assert_close(scorer.score(s0, s1), scorer.score(s1, s0));
        }
    }

    #[test]
    fn alignment_is_consistent_with_score() {
        let scorer = scorer();
        let cases = [
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("abc", "xyz"),
            ("abc", "abc"),
            ("", "abc"),
            ("abc", ""),
            ("", ""),
            ("上海", "上海市"),
        ];
        for (s0, s1) in cases {
            let alignment = scorer.alignment(s0, s1);
            assert_close(alignment.score, scorer.score(s0, s1));
            assert_consistent(&alignment, s0, s1);
        }
    }

    #[test]
    fn alignment_finds_local_region() {
        let alignment = scorer().alignment("AGACTAGTTAC", "CGAGACGT");
        assert_close(alignment.score, 4.0);
        assert!(!alignment.ops.is_empty());
        assert_consistent(&alignment, "AGACTAGTTAC", "CGAGACGT");
        assert_eq!(
            alignment.ops,
            vec![
                AlignmentOp::Match {
                    source: 0,
                    target: 2,
                },
                AlignmentOp::Match {
                    source: 1,
                    target: 3,
                },
                AlignmentOp::Match {
                    source: 2,
                    target: 4,
                },
                AlignmentOp::Match {
                    source: 3,
                    target: 5,
                },
            ]
        );
    }

    #[test]
    fn maximum_need_not_be_the_bottom_right_cell() {
        for (s0, s1) in [("abcxx", "abc"), ("abc", "abcxx")] {
            let alignment = scorer().alignment(s0, s1);
            assert_close(alignment.score, 3.0);
            assert_consistent(&alignment, s0, s1);
        }
    }

    #[test]
    fn getters_return_parameters() {
        let scorer = SmithWaterman::new(2.0, -3.0, 4.0);
        assert_close(scorer.match_score(), 2.0);
        assert_close(scorer.mismatch_score(), -3.0);
        assert_close(scorer.gap_cost(), 4.0);
    }
}

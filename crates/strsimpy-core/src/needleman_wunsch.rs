//! Needleman-Wunsch global sequence alignment with linear gap penalties.
//!
//! Global alignment accounts for every character of both strings: each
//! character is aligned with a character of the other string or with a gap.
//! The score reported is that of the best-scoring such alignment.

use crate::alignment::{AlignmentOp, ScoredAlignment};

/// A Needleman-Wunsch global alignment scorer.
///
/// `match_score` is added for every pair of equal characters, `mismatch_score`
/// (normally negative) is added for every pair of unequal characters, and each
/// gap column subtracts `gap_cost`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeedlemanWunsch {
    match_score: f64,
    mismatch_score: f64,
    gap_cost: f64,
}

impl NeedlemanWunsch {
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

    /// Returns the score of the best global alignment of `s0` and `s1`.
    ///
    /// Only two rolling rows are kept, so memory usage is O(min(m, n)).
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
        let mut previous: Vec<f64> = (0..=b.len()).map(|j| -(j as f64) * gap).collect();
        let mut current = vec![0.0; b.len() + 1];

        for (i, &ch0) in a.iter().enumerate() {
            current[0] = -((i + 1) as f64) * gap;
            for (j, &ch1) in b.iter().enumerate() {
                let diagonal = previous[j] + self.substitution_score(ch0, ch1);
                let deletion = previous[j + 1] - gap;
                let insertion = current[j] - gap;
                current[j + 1] = diagonal.max(deletion).max(insertion);
            }
            std::mem::swap(&mut previous, &mut current);
        }

        previous[b.len()]
    }

    /// Returns a best-scoring global alignment of `s0` and `s1`.
    ///
    /// The operations are in application order, and their scores under this
    /// scorer sum to [`ScoredAlignment::score`]. The traceback always starts at
    /// the bottom-right cell. When several moves lead to the same score it
    /// prefers the diagonal move (match or substitution), then the deletion
    /// move (up), then the insertion move (left).
    pub fn alignment(&self, s0: &str, s1: &str) -> ScoredAlignment {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        let (n, m) = (a.len(), b.len());
        let gap = self.gap_cost;

        let mut matrix = vec![vec![0.0; m + 1]; n + 1];
        for i in 1..=n {
            matrix[i][0] = matrix[i - 1][0] - gap;
        }
        for j in 1..=m {
            matrix[0][j] = matrix[0][j - 1] - gap;
        }
        for i in 1..=n {
            for j in 1..=m {
                let diagonal = matrix[i - 1][j - 1] + self.substitution_score(a[i - 1], b[j - 1]);
                let deletion = matrix[i - 1][j] - gap;
                let insertion = matrix[i][j - 1] - gap;
                matrix[i][j] = diagonal.max(deletion).max(insertion);
            }
        }

        let mut i = n;
        let mut j = m;
        let mut ops = Vec::with_capacity(n + m);

        // Each cell is the maximum of the three expressions recomputed below,
        // so one of the comparisons is exact even for floating-point scores.
        while i > 0 || j > 0 {
            if i > 0
                && j > 0
                && matrix[i][j]
                    == matrix[i - 1][j - 1] + self.substitution_score(a[i - 1], b[j - 1])
            {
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
            } else if i > 0 && matrix[i][j] == matrix[i - 1][j] - gap {
                ops.push(AlignmentOp::Delete { source: i - 1 });
                i -= 1;
            } else {
                debug_assert!(
                    j > 0 && matrix[i][j] == matrix[i][j - 1] - gap,
                    "no consistent traceback move"
                );
                ops.push(AlignmentOp::Insert { target: j - 1 });
                j -= 1;
            }
        }

        ops.reverse();
        ScoredAlignment {
            score: matrix[n][m],
            ops,
        }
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

    fn scorer() -> NeedlemanWunsch {
        NeedlemanWunsch::new(1.0, -1.0, 1.0)
    }

    fn op_score(op: AlignmentOp) -> f64 {
        match op {
            AlignmentOp::Match { .. } => 1.0,
            AlignmentOp::Substitute { .. } => -1.0,
            AlignmentOp::Insert { .. } | AlignmentOp::Delete { .. } => -1.0,
        }
    }

    /// Applies `alignment` and checks that it rebuilds both strings and that
    /// its operation scores sum to the reported score.
    fn assert_consistent(alignment: &ScoredAlignment, s0: &str, s1: &str) {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        let mut rebuilt_source = Vec::new();
        let mut rebuilt_target = Vec::new();
        let mut total = 0.0;

        for &op in &alignment.ops {
            total += op_score(op);
            match op {
                AlignmentOp::Match { source, target } => {
                    assert_eq!(a[source], b[target], "match aligns unequal characters");
                    rebuilt_source.push(a[source]);
                    rebuilt_target.push(b[target]);
                }
                AlignmentOp::Substitute { source, target } => {
                    assert_ne!(a[source], b[target], "substitute aligns equal characters");
                    rebuilt_source.push(a[source]);
                    rebuilt_target.push(b[target]);
                }
                AlignmentOp::Insert { target } => rebuilt_target.push(b[target]),
                AlignmentOp::Delete { source } => rebuilt_source.push(a[source]),
            }
        }

        assert_eq!(rebuilt_source, a, "source reconstruction mismatch");
        assert_eq!(rebuilt_target, b, "target reconstruction mismatch");
        assert_close(total, alignment.score);
    }

    #[test]
    fn scores() {
        let scorer = scorer();
        assert_close(scorer.score("GATTACA", "GCATGCU"), 0.0);
        assert_close(scorer.score("AGACTAGTTAC", "CGAGACGT"), -1.0);
        assert_close(scorer.score("kitten", "sitting"), 1.0);
        assert_close(scorer.score("abc", "abc"), 3.0);
        assert_close(scorer.score("上海", "上海市"), 1.0);
    }

    #[test]
    fn empty_strings() {
        let scorer = scorer();
        assert_close(scorer.score("", ""), 0.0);
        assert_close(scorer.score("", "abc"), -3.0);
        assert_close(scorer.score("abc", ""), -3.0);
    }

    #[test]
    fn score_is_symmetric() {
        let scorer = scorer();
        let cases = [
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("", "abc"),
            ("abc", ""),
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
    fn alignment_empty_strings_emit_gaps() {
        let scorer = scorer();
        assert!(scorer.alignment("", "").ops.is_empty());
        assert_eq!(
            scorer.alignment("", "abc").ops,
            vec![
                AlignmentOp::Insert { target: 0 },
                AlignmentOp::Insert { target: 1 },
                AlignmentOp::Insert { target: 2 },
            ]
        );
        assert_eq!(
            scorer.alignment("abc", "").ops,
            vec![
                AlignmentOp::Delete { source: 0 },
                AlignmentOp::Delete { source: 1 },
                AlignmentOp::Delete { source: 2 },
            ]
        );
    }

    #[test]
    fn alignment_is_deterministic() {
        let alignment = scorer().alignment("GATTACA", "GCATGCU");
        assert_eq!(
            alignment.ops,
            vec![
                AlignmentOp::Match {
                    source: 0,
                    target: 0,
                },
                AlignmentOp::Insert { target: 1 },
                AlignmentOp::Match {
                    source: 1,
                    target: 2,
                },
                AlignmentOp::Delete { source: 2 },
                AlignmentOp::Match {
                    source: 3,
                    target: 3,
                },
                AlignmentOp::Substitute {
                    source: 4,
                    target: 4,
                },
                AlignmentOp::Match {
                    source: 5,
                    target: 5,
                },
                AlignmentOp::Substitute {
                    source: 6,
                    target: 6,
                },
            ]
        );
        assert_close(alignment.score, 0.0);
    }

    #[test]
    fn getters_return_parameters() {
        let scorer = NeedlemanWunsch::new(2.0, -3.0, 4.0);
        assert_close(scorer.match_score(), 2.0);
        assert_close(scorer.mismatch_score(), -3.0);
        assert_close(scorer.gap_cost(), 4.0);
    }
}

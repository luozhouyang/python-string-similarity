//! Gotoh global sequence alignment with affine gap penalties.
//!
//! An affine gap penalty charges less for continuing a gap than for opening
//! one: a gap of length `L` costs `gap_open + (L - 1) * gap_extend`. This is
//! the standard generalization of the linear model used by
//! [`needleman_wunsch`](crate::needleman_wunsch).

use crate::alignment::{AlignmentOp, ScoredAlignment};

/// A Gotoh global alignment scorer with affine gap penalties.
///
/// `match_score` is added for every pair of equal characters, `mismatch_score`
/// (normally negative) is added for every pair of unequal characters, and a gap
/// run costs `gap_open` for its first column plus `gap_extend` for every
/// additional column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gotoh {
    match_score: f64,
    mismatch_score: f64,
    gap_open: f64,
    gap_extend: f64,
}

/// Which of the three Gotoh matrices a traceback cell belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Both strings consume a character (match or substitution).
    Match,
    /// The source consumes a character against a gap in the target.
    Delete,
    /// The target consumes a character against a gap in the source.
    Insert,
}

impl Gotoh {
    /// Creates a scorer with the given match, mismatch and affine gap
    /// parameters.
    ///
    /// All parameters must be finite and both gap parameters must be
    /// non-negative.
    pub fn new(match_score: f64, mismatch_score: f64, gap_open: f64, gap_extend: f64) -> Self {
        debug_assert!(match_score.is_finite(), "match_score must be finite");
        debug_assert!(mismatch_score.is_finite(), "mismatch_score must be finite");
        debug_assert!(
            gap_open.is_finite() && gap_open >= 0.0,
            "gap_open must be finite and non-negative"
        );
        debug_assert!(
            gap_extend.is_finite() && gap_extend >= 0.0,
            "gap_extend must be finite and non-negative"
        );
        Self {
            match_score,
            mismatch_score,
            gap_open,
            gap_extend,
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

    /// Returns the cost of the first column of a gap run.
    pub fn gap_open(&self) -> f64 {
        self.gap_open
    }

    /// Returns the cost of every column after the first in a gap run.
    pub fn gap_extend(&self) -> f64 {
        self.gap_extend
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
    /// Three rolling rows are kept, so memory usage is O(min(m, n)). An empty
    /// string can be aligned entirely with one gap run: `score("", "abc")` is
    /// `-(gap_open + 2 * gap_extend)`.
    pub fn score(&self, s0: &str, s1: &str) -> f64 {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        // The score is symmetric in both strings, so keep the shorter one in
        // the rolling rows.
        let (a, b) = if a.len() < b.len() {
            (&b, &a)
        } else {
            (&a, &b)
        };

        let cols = b.len();
        let open = self.gap_open;
        let extend = self.gap_extend;

        // Row 0: M and X are invalid, Y holds a single gap run.
        let mut previous_m = vec![f64::NEG_INFINITY; cols + 1];
        let mut previous_x = vec![f64::NEG_INFINITY; cols + 1];
        let mut previous_y = vec![f64::NEG_INFINITY; cols + 1];
        previous_m[0] = 0.0;
        for (j, value) in previous_y.iter_mut().enumerate().skip(1) {
            *value = -(open + extend * (j as f64 - 1.0));
        }

        let mut current_m = vec![f64::NEG_INFINITY; cols + 1];
        let mut current_x = vec![f64::NEG_INFINITY; cols + 1];
        let mut current_y = vec![f64::NEG_INFINITY; cols + 1];

        for (i, &ch0) in a.iter().enumerate() {
            let i = i + 1;
            // Column 0: M and Y are invalid, X holds a single gap run.
            current_m[0] = f64::NEG_INFINITY;
            current_x[0] = -(open + extend * (i as f64 - 1.0));
            current_y[0] = f64::NEG_INFINITY;

            for (j, &ch1) in b.iter().enumerate() {
                let j = j + 1;
                let substitution = if ch0 == ch1 {
                    self.match_score
                } else {
                    self.mismatch_score
                };
                current_m[j] = previous_m[j - 1]
                    .max(previous_x[j - 1])
                    .max(previous_y[j - 1])
                    + substitution;
                current_x[j] = (previous_m[j] - open)
                    .max(previous_x[j] - extend)
                    .max(previous_y[j] - open);
                current_y[j] = (current_m[j - 1] - open)
                    .max(current_y[j - 1] - extend)
                    .max(current_x[j - 1] - open);
            }

            std::mem::swap(&mut previous_m, &mut current_m);
            std::mem::swap(&mut previous_x, &mut current_x);
            std::mem::swap(&mut previous_y, &mut current_y);
        }

        previous_m[cols].max(previous_x[cols]).max(previous_y[cols])
    }

    /// Returns a best-scoring global alignment of `s0` and `s1`.
    ///
    /// The operations are in application order and their affine-gap scores sum
    /// to [`ScoredAlignment::score`]. The first operation of a gap run is
    /// charged `gap_open` and every continuation is charged `gap_extend`.
    ///
    /// Ties are resolved deterministically. The final cell prefers the `M`
    /// state, then `X` (a gap in the target), then `Y` (a gap in the source).
    /// While tracing, an `M` cell prefers its `M` predecessor, then `X`, then
    /// `Y`, and a gap cell prefers opening from `M` before extending the gap,
    /// and that before opening it right after a gap in the other string.
    pub fn alignment(&self, s0: &str, s1: &str) -> ScoredAlignment {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        let (n, cols) = (a.len(), b.len());
        let open = self.gap_open;
        let extend = self.gap_extend;

        // M holds cells ending in a character pair, X cells ending in a gap in
        // the target, and Y cells ending in a gap in the source.
        let mut matrix_m = vec![vec![f64::NEG_INFINITY; cols + 1]; n + 1];
        let mut matrix_x = vec![vec![f64::NEG_INFINITY; cols + 1]; n + 1];
        let mut matrix_y = vec![vec![f64::NEG_INFINITY; cols + 1]; n + 1];

        matrix_m[0][0] = 0.0;
        for (i, row) in matrix_x.iter_mut().enumerate().skip(1) {
            row[0] = -(open + extend * (i as f64 - 1.0));
        }
        for (j, value) in matrix_y[0].iter_mut().enumerate().skip(1) {
            *value = -(open + extend * (j as f64 - 1.0));
        }

        for i in 1..=n {
            for j in 1..=cols {
                let substitution = if a[i - 1] == b[j - 1] {
                    self.match_score
                } else {
                    self.mismatch_score
                };
                matrix_m[i][j] = matrix_m[i - 1][j - 1]
                    .max(matrix_x[i - 1][j - 1])
                    .max(matrix_y[i - 1][j - 1])
                    + substitution;
                matrix_x[i][j] = (matrix_m[i - 1][j] - open)
                    .max(matrix_x[i - 1][j] - extend)
                    .max(matrix_y[i - 1][j] - open);
                matrix_y[i][j] = (matrix_m[i][j - 1] - open)
                    .max(matrix_y[i][j - 1] - extend)
                    .max(matrix_x[i][j - 1] - open);
            }
        }

        let score = matrix_m[n][cols]
            .max(matrix_x[n][cols])
            .max(matrix_y[n][cols]);
        let mut state = if score == matrix_m[n][cols] {
            State::Match
        } else if score == matrix_x[n][cols] {
            State::Delete
        } else {
            State::Insert
        };

        let mut i = n;
        let mut j = cols;
        let mut ops = Vec::with_capacity(n + cols);

        // Each cell is the maximum of the expressions recomputed below, so one
        // of the comparisons is exact even for floating-point scores. The first
        // row and column hold gap runs created by the initialization, which is
        // followed without comparisons because its values need not be
        // bit-identical to the recomputed recurrence terms.
        loop {
            match state {
                State::Match => {
                    if i == 0 && j == 0 {
                        break;
                    }
                    debug_assert!(i > 0 && j > 0, "M state outside the matrix interior");
                    let substitution = self.substitution_score(a[i - 1], b[j - 1]);
                    if matrix_m[i][j] == matrix_m[i - 1][j - 1] + substitution {
                        state = State::Match;
                    } else if matrix_m[i][j] == matrix_x[i - 1][j - 1] + substitution {
                        state = State::Delete;
                    } else {
                        debug_assert!(
                            matrix_m[i][j] == matrix_y[i - 1][j - 1] + substitution,
                            "no consistent predecessor in M"
                        );
                        state = State::Insert;
                    }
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
                }
                State::Delete => {
                    debug_assert!(i > 0, "X state at the top boundary");
                    ops.push(AlignmentOp::Delete { source: i - 1 });
                    if j == 0 {
                        state = if i == 1 { State::Match } else { State::Delete };
                    } else if matrix_x[i][j] == matrix_m[i - 1][j] - open {
                        state = State::Match;
                    } else if matrix_x[i][j] == matrix_x[i - 1][j] - extend {
                        state = State::Delete;
                    } else {
                        debug_assert!(
                            matrix_x[i][j] == matrix_y[i - 1][j] - open,
                            "no consistent predecessor in X"
                        );
                        state = State::Insert;
                    }
                    i -= 1;
                }
                State::Insert => {
                    debug_assert!(j > 0, "Y state at the left boundary");
                    ops.push(AlignmentOp::Insert { target: j - 1 });
                    if i == 0 {
                        state = if j == 1 { State::Match } else { State::Insert };
                    } else if matrix_y[i][j] == matrix_m[i][j - 1] - open {
                        state = State::Match;
                    } else if matrix_y[i][j] == matrix_y[i][j - 1] - extend {
                        state = State::Insert;
                    } else {
                        debug_assert!(
                            matrix_y[i][j] == matrix_x[i][j - 1] - open,
                            "no consistent predecessor in Y"
                        );
                        state = State::Delete;
                    }
                    j -= 1;
                }
            }
        }

        ops.reverse();
        ScoredAlignment { score, ops }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::needleman_wunsch::NeedlemanWunsch;

    const EPSILON: f64 = 1e-12;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= EPSILON,
            "expected {expected}, got {actual}"
        );
    }

    fn scorer() -> Gotoh {
        Gotoh::new(1.0, -1.0, 1.0, 0.5)
    }

    #[derive(Clone, Copy, PartialEq)]
    enum GapKind {
        Delete,
        Insert,
    }

    /// Scores an alignment under the scorer's affine gap model: the first
    /// operation of a gap run is charged `gap_open` and the rest `gap_extend`.
    fn alignment_score(ops: &[AlignmentOp]) -> f64 {
        let mut total = 0.0;
        let mut gap = None;

        for &op in ops {
            match op {
                AlignmentOp::Match { .. } => {
                    total += 1.0;
                    gap = None;
                }
                AlignmentOp::Substitute { .. } => {
                    total -= 1.0;
                    gap = None;
                }
                AlignmentOp::Delete { .. } => {
                    total -= if gap == Some(GapKind::Delete) {
                        0.5
                    } else {
                        1.0
                    };
                    gap = Some(GapKind::Delete);
                }
                AlignmentOp::Insert { .. } => {
                    total -= if gap == Some(GapKind::Insert) {
                        0.5
                    } else {
                        1.0
                    };
                    gap = Some(GapKind::Insert);
                }
            }
        }

        total
    }

    /// Applies `alignment` and checks that it rebuilds both strings and that
    /// its affine operation scores sum to the reported score.
    fn assert_consistent(alignment: &ScoredAlignment, s0: &str, s1: &str) {
        let a: Vec<char> = s0.chars().collect();
        let b: Vec<char> = s1.chars().collect();
        let mut rebuilt_source = Vec::new();
        let mut rebuilt_target = Vec::new();

        for &op in &alignment.ops {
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
        assert_close(alignment_score(&alignment.ops), alignment.score);
    }

    #[test]
    fn scores() {
        let scorer = scorer();
        assert_close(scorer.score("GATTACA", "GCATGCU"), 0.0);
        assert_close(scorer.score("AGACTAGTTAC", "CGAGACGT"), 1.0);
        assert_close(scorer.score("kitten", "sitting"), 1.0);
        assert_close(scorer.score("abc", "abc"), 3.0);
        assert_close(scorer.score("上海", "上海市"), 1.0);
    }

    #[test]
    fn empty_strings() {
        let scorer = scorer();
        assert_close(scorer.score("", ""), 0.0);
        assert_close(scorer.score("", "abc"), -2.0);
        assert_close(scorer.score("abc", ""), -2.0);
        assert_close(scorer.score("", "a"), -1.0);
        assert_close(scorer.score("a", ""), -1.0);
    }

    #[test]
    fn gap_runs_have_affine_cost() {
        let scorer = scorer();
        // Matching one character and opening a gap run of length k costs
        // 1 - (gap_open + (k - 1) * gap_extend).
        assert_close(scorer.score("a", "aa"), 0.0);
        assert_close(scorer.score("a", "aaa"), -0.5);
        assert_close(scorer.score("a", "aaaa"), -1.0);
        // A pure gap run of length 4 costs 1 + 3 * 0.5 = 2.5.
        assert_close(scorer.score("", "aaaa"), -2.5);
        assert_close(scorer.score("aaaa", ""), -2.5);
    }

    #[test]
    fn score_is_symmetric() {
        let scorer = scorer();
        let cases = [
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("a", "aaaa"),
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
            ("a", "aaaa"),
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
    fn alignment_empty_strings_emit_one_gap_run() {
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
    fn zero_gap_extend_does_not_reproduce_needleman_wunsch() {
        // Under the affine recurrence a gap run of length L costs
        // gap_open + (L - 1) * gap_extend, which is a single gap_open when
        // gap_extend is zero, while Needleman-Wunsch charges gap_cost for
        // every gap column. The two therefore disagree once a run is longer
        // than one character; the brief's "gap_extend = 0 is linear" invariant
        // cannot hold for this gap model.
        let gotoh = Gotoh::new(1.0, -1.0, 1.0, 0.0);
        let needleman_wunsch = NeedlemanWunsch::new(1.0, -1.0, 1.0);
        assert_close(gotoh.score("", "aa"), -1.0);
        assert_close(needleman_wunsch.score("", "aa"), -2.0);
        assert_close(gotoh.score("a", "aaaa"), 0.0);
        assert_close(needleman_wunsch.score("a", "aaaa"), -2.0);
    }

    #[test]
    fn a_gap_can_follow_a_gap_in_the_other_string() {
        // Two gaps are cheaper than the mismatch.
        let scorer = Gotoh::new(1.0, -3.0, 1.0, 0.5);
        for (s0, s1, expected) in [("a", "b", -2.0), ("xaay", "xbby", -1.0)] {
            let alignment = scorer.alignment(s0, s1);
            assert_close(scorer.score(s0, s1), expected);
            assert_close(alignment.score, expected);
            assert_consistent(&alignment, s0, s1);
        }

        // With equal gap costs, both algorithms use the same gap model.
        let gotoh = Gotoh::new(1.0, -3.0, 1.0, 1.0);
        let needleman_wunsch = NeedlemanWunsch::new(1.0, -3.0, 1.0);
        for (s0, s1) in [("a", "b"), ("GATTACA", "GCATGCU"), ("kitten", "sitting")] {
            assert_close(gotoh.score(s0, s1), needleman_wunsch.score(s0, s1));
        }
    }

    #[test]
    fn getters_return_parameters() {
        let scorer = Gotoh::new(2.0, -3.0, 4.0, 5.0);
        assert_close(scorer.match_score(), 2.0);
        assert_close(scorer.mismatch_score(), -3.0);
        assert_close(scorer.gap_open(), 4.0);
        assert_close(scorer.gap_extend(), 5.0);
    }
}

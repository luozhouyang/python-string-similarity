//! Shared types for pairwise sequence alignment.
//!
//! The alignment algorithms in this crate operate on Unicode scalar values
//! (code points), so all indices in [`AlignmentOp`] count characters, not
//! bytes.

/// A single column of a sequence alignment.
///
/// Indices refer to 0-based Unicode scalar value (character) positions in the
/// source (`s0`) and target (`s1`) strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignmentOp {
    /// `s0[source]` is aligned with the equal character `s1[target]`.
    Match { source: usize, target: usize },
    /// `s0[source]` is aligned with the differing character `s1[target]`.
    Substitute { source: usize, target: usize },
    /// `s1[target]` has no counterpart in `s0`.
    Insert { target: usize },
    /// `s0[source]` has no counterpart in `s1`.
    Delete { source: usize },
}

/// An alignment of two strings together with its score.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoredAlignment {
    /// Score of the alignment under the parameters that produced it.
    pub score: f64,
    /// Columns of the alignment in application order.
    ///
    /// Source and target indices increase monotonically, so applying the
    /// operations from first to last walks both strings from start to end.
    pub ops: Vec<AlignmentOp>,
}

//! Pure Rust implementations of the string similarity and distance measures
//! exposed by the `strsimpy` Python package.
//!
//! All algorithms operate on Unicode scalar values (code points), matching the
//! semantics of Python's `str`.

pub mod alignment;
pub mod bag;
pub mod cosine;
pub mod damerau;
pub mod gotoh;
pub mod jaccard;
pub mod jaro_winkler;
pub mod levenshtein;
pub mod longest_common_subsequence;
pub mod longest_common_substring;
pub mod metric_lcs;
pub mod mlipns;
pub mod monge_elkan;
pub mod needleman_wunsch;
pub mod ngram;
pub mod normalized_compression_distance;
pub mod normalized_levenshtein;
pub mod optimal_string_alignment;
pub mod overlap_coefficient;
pub mod qgram;
pub mod ratcliff_obershelp;
pub mod shingle;
pub mod sift4;
pub mod smith_waterman;
pub mod sorensen_dice;
pub mod strcmp95;
pub mod tanimoto;
pub mod tversky;
pub mod weighted_levenshtein;

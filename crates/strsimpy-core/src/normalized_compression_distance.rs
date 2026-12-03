//! Normalized compression distance (NCD) with a pure-Rust run-length
//! compressor.
//!
//! NCD estimates similarity from the sizes of compressed representations:
//!
//! `NCD(s0, s1) = (C(s0 + s1) - min(C(s0), C(s1))) / max(C(s0), C(s1))`
//!
//! where `C` is the compressed size of a string and `+` is concatenation. The
//! smaller of the two concatenation orders is used, so the distance is
//! symmetric by construction.
//!
//! The values depend on the compressor. Identical strings are not guaranteed
//! to score `0.0`: non-repetitive strings can compress to the same size when
//! concatenated. The result is not guaranteed to lie in `[0, 1]`. This module
//! only ships a run-length compressor; zlib, bz2 and lzma variants are not
//! provided.

/// Compressor used to measure the complexity of a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compressor {
    /// Run-length encoding over Unicode scalar values.
    ///
    /// A run of `n > 2` equal characters is encoded as the decimal digits of
    /// `n` followed by the character (`"3a"`); runs of one or two characters
    /// are emitted unchanged.
    Rle,
}

/// Size in Unicode scalar values of the compressed representation of `data`.
///
/// The size is counted in characters rather than bytes, so a multi-byte
/// character counts once. The empty string compresses to size `0`.
pub fn compressed_size(data: &str, compressor: Compressor) -> usize {
    compressed_size_chars(data.chars(), compressor)
}

/// NCD between two strings.
///
/// The concatenation size is the smaller of `compressed_size(s0 + s1)` and
/// `compressed_size(s1 + s0)`. If both compressed sizes are zero (both
/// strings are empty), the result is `0.0`.
pub fn distance(s0: &str, s1: &str, compressor: Compressor) -> f64 {
    let c0 = compressed_size(s0, compressor);
    let c1 = compressed_size(s1, compressor);
    let min = c0.min(c1);
    let max = c0.max(c1);
    if max == 0 {
        return 0.0;
    }
    let concat = compressed_size_chars(s0.chars().chain(s1.chars()), compressor).min(
        compressed_size_chars(s1.chars().chain(s0.chars()), compressor),
    );
    (concat - min) as f64 / max as f64
}

/// A [`NormalizedCompressionDistance`] calculator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizedCompressionDistance {
    compressor: Compressor,
}

impl NormalizedCompressionDistance {
    pub fn new(compressor: Compressor) -> Self {
        Self { compressor }
    }

    pub fn compressor(&self) -> Compressor {
        self.compressor
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.compressor)
    }
}

fn compressed_size_chars(chars: impl Iterator<Item = char>, compressor: Compressor) -> usize {
    match compressor {
        Compressor::Rle => rle_size(chars),
    }
}

/// Run-length encodes `chars` and returns the number of encoded characters.
fn rle_size(chars: impl Iterator<Item = char>) -> usize {
    let mut size = 0;
    let mut current: Option<(char, usize)> = None;
    for c in chars {
        match current {
            Some((run_char, run_len)) if run_char == c => {
                current = Some((run_char, run_len + 1));
            }
            Some((_, run_len)) => {
                size += encoded_run_size(run_len);
                current = Some((c, 1));
            }
            None => current = Some((c, 1)),
        }
    }
    if let Some((_, run_len)) = current {
        size += encoded_run_size(run_len);
    }
    size
}

/// Number of characters in the RLE encoding of a run of `run_len` characters.
fn encoded_run_size(run_len: usize) -> usize {
    if run_len > 2 {
        decimal_digits(run_len) + 1
    } else {
        run_len
    }
}

/// Number of decimal digits in `n`; returns `0` for `n == 0`.
fn decimal_digits(mut n: usize) -> usize {
    let mut digits = 0;
    while n > 0 {
        digits += 1;
        n /= 10;
    }
    digits
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOLERANCE: f64 = 1e-12;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < TOLERANCE,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn compressed_sizes_are_char_based() {
        assert_eq!(compressed_size("", Compressor::Rle), 0);
        assert_eq!(compressed_size("abc", Compressor::Rle), 3);
        assert_eq!(compressed_size("aa", Compressor::Rle), 2);
        assert_eq!(compressed_size("aaa", Compressor::Rle), 2); // "3a"
        assert_eq!(compressed_size("aaaa", Compressor::Rle), 2); // "4a"
        assert_eq!(compressed_size("aab", Compressor::Rle), 3);
        assert_eq!(compressed_size("上海", Compressor::Rle), 2);

        assert_eq!(compressed_size(&"a".repeat(10), Compressor::Rle), 3); // "10a"
        assert_eq!(compressed_size(&"a".repeat(100), Compressor::Rle), 4); // "100a"
        assert_eq!(compressed_size(&"a".repeat(1000), Compressor::Rle), 5); // "1000a"
    }

    #[test]
    fn known_ncd_values() {
        assert_close(distance("abc", "abc", Compressor::Rle), 1.0);
        assert_close(distance("aaa", "aaa", Compressor::Rle), 0.0);
        assert_close(distance("aaaa", "aaab", Compressor::Rle), 1.0 / 3.0);

        let s0 = "a".repeat(100);
        let s1 = format!("{}b", "a".repeat(99));
        assert_close(distance(&s0, &s1, Compressor::Rle), 0.25);
    }

    #[test]
    fn empty_strings() {
        assert_close(distance("", "abc", Compressor::Rle), 1.0);
        assert_close(distance("abc", "", Compressor::Rle), 1.0);
        assert_close(distance("", "", Compressor::Rle), 0.0);
    }

    #[test]
    fn distance_is_symmetric() {
        let pairs = [
            ("abc", "abd"),
            ("abc", "abc"),
            ("", "abc"),
            ("aaaa", "aaab"),
            ("上海", "上每"),
            ("kitten", "sitting"),
        ];
        for (s0, s1) in pairs {
            assert_close(
                distance(s0, s1, Compressor::Rle),
                distance(s1, s0, Compressor::Rle),
            );
        }
    }

    #[test]
    fn unicode_values_are_char_based() {
        assert_eq!(compressed_size("上海", Compressor::Rle), 2);
        // Distinct characters form runs of one, so identical non-repetitive
        // strings score 1.0 rather than 0.0.
        assert_close(distance("上海", "上海", Compressor::Rle), 1.0);
        assert_close(distance("上海", "上每", Compressor::Rle), 1.0);
    }

    #[test]
    fn repeated_calls_are_deterministic() {
        let expected = distance("aaaa", "aaab", Compressor::Rle);
        for _ in 0..10 {
            assert_eq!(distance("aaaa", "aaab", Compressor::Rle), expected);
        }
    }

    #[test]
    fn struct_delegates_to_functions() {
        let metric = NormalizedCompressionDistance::new(Compressor::Rle);
        assert_eq!(metric.compressor(), Compressor::Rle);
        assert_eq!(
            metric.distance("aaaa", "aaab"),
            distance("aaaa", "aaab", Compressor::Rle)
        );
        assert_close(metric.distance("abc", "abc"), 1.0);
    }
}

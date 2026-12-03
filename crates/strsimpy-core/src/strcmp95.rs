//! strcmp95 similarity.
//!
//! strcmp95 is the string comparison measure used by the US Census Bureau's record
//! linkage software. It combines matching characters, transpositions, a
//! phonetic confusion table, a common-prefix boost and an optional boost for
//! long strings.
//!
//! This ports the TextDistance 4.6.2 implementation. Two details differ from
//! Python for exotic code points: the confusion-table partial credit is only
//! granted to characters in the ASCII range `0 < code point < 91`, and Rust's
//! Unicode uppercase mappings may differ from Python's for some characters.

use crate::shingle::is_python_whitespace;

/// Pairs of characters that receive partial credit when unmatched.
const SP_MX: [(char, char); 36] = [
    ('A', 'E'),
    ('A', 'I'),
    ('A', 'O'),
    ('A', 'U'),
    ('B', 'V'),
    ('E', 'I'),
    ('E', 'O'),
    ('E', 'U'),
    ('I', 'O'),
    ('I', 'U'),
    ('O', 'U'),
    ('I', 'Y'),
    ('E', 'Y'),
    ('C', 'G'),
    ('E', 'F'),
    ('W', 'U'),
    ('W', 'V'),
    ('X', 'K'),
    ('S', 'Z'),
    ('X', 'S'),
    ('Q', 'C'),
    ('U', 'V'),
    ('M', 'N'),
    ('L', 'I'),
    ('Q', 'O'),
    ('P', 'R'),
    ('I', 'J'),
    ('2', 'Z'),
    ('5', 'S'),
    ('8', 'B'),
    ('1', 'I'),
    ('1', 'L'),
    ('0', 'O'),
    ('0', 'Q'),
    ('C', 'K'),
    ('G', 'J'),
];

fn normalize(string: &str) -> Vec<char> {
    string
        .trim_matches(is_python_whitespace)
        .chars()
        .flat_map(char::to_uppercase)
        .collect()
}

/// True when `c` is in the ASCII range accepted by the partial-credit scan.
fn in_range(c: char) -> bool {
    let code = c as u32;
    code > 0 && code < 91
}

/// True when the confusion table grants partial credit for this pair.
fn is_adjacent(c1: char, c2: char) -> bool {
    SP_MX
        .iter()
        .any(|&(a, b)| (a == c1 && b == c2) || (a == c2 && b == c1))
}

/// strcmp95 similarity.
///
/// Inputs are stripped of Python-style whitespace and uppercased before
/// comparison. Set `long_strings` to grant the additional boost intended for
/// long strings.
pub fn similarity(s0: &str, s1: &str, long_strings: bool) -> f64 {
    let chars1 = normalize(s0);
    let chars2 = normalize(s1);

    if chars1 == chars2 {
        return 1.0;
    }
    if chars1.is_empty() || chars2.is_empty() {
        return 0.0;
    }

    let len1 = chars1.len();
    let len2 = chars2.len();
    let minv = len1.min(len2);
    let maxlen = len1.max(len2);
    let search_range = (maxlen / 2).saturating_sub(1);

    let mut flag1 = vec![0u8; len1];
    let mut flag2 = vec![0u8; len2];

    // Count and flag matching characters within the search range.
    let mut num_com = 0usize;
    for (i, &c1) in chars1.iter().enumerate() {
        let low = i.saturating_sub(search_range);
        let high = (i + search_range).min(len2 - 1);
        for (j, &c2) in chars2.iter().enumerate().take(high + 1).skip(low) {
            if flag2[j] == 0 && c2 == c1 {
                flag1[i] = 1;
                flag2[j] = 1;
                num_com += 1;
                break;
            }
        }
    }

    if num_com == 0 {
        return 0.0;
    }

    // Count transpositions among the matched characters, in order.
    let matched1: Vec<char> = chars1
        .iter()
        .zip(&flag1)
        .filter_map(|(&c, &flag)| (flag != 0).then_some(c))
        .collect();
    let matched2: Vec<char> = chars2
        .iter()
        .zip(&flag2)
        .filter_map(|(&c, &flag)| (flag != 0).then_some(c))
        .collect();
    let n_trans = matched1
        .iter()
        .zip(&matched2)
        .filter(|(c1, c2)| c1 != c2)
        .count()
        / 2;

    // Give partial credit for confusing character pairs.
    let mut n_simi = 0usize;
    if minv > num_com {
        for (&c1, flag) in chars1.iter().zip(&flag1) {
            if *flag != 0 || !in_range(c1) {
                continue;
            }
            for (&c2, flag) in chars2.iter().zip(flag2.iter_mut()) {
                if *flag != 0 || !in_range(c2) {
                    continue;
                }
                if is_adjacent(c1, c2) {
                    n_simi += 3;
                    *flag = 2;
                    break;
                }
            }
        }
    }
    let num_sim = n_simi as f64 / 10.0 + num_com as f64;

    // Main weight computation.
    let mut weight = num_sim / len1 as f64 + num_sim / len2 as f64;
    weight += (num_com - n_trans) as f64 / num_com as f64;
    weight /= 3.0;

    if weight <= 0.7 {
        return weight;
    }

    // Boost for up to the first four matching characters.
    let prefix_max = minv.min(4);
    let mut prefix = 0usize;
    for (&c1, &c2) in chars1.iter().zip(&chars2) {
        if prefix >= prefix_max || c1 != c2 || c1.is_ascii_digit() {
            break;
        }
        prefix += 1;
    }
    if prefix > 0 {
        weight += prefix as f64 * 0.1 * (1.0 - weight);
    }

    // Optional boost for long strings: after agreeing beginning characters,
    // at least two more must agree and more than half of the remaining
    // characters must agree.
    if !long_strings || minv <= 4 {
        return weight;
    }
    if num_com <= prefix + 1 || 2 * num_com < minv + prefix {
        return weight;
    }
    if chars1[0].is_ascii_digit() {
        return weight;
    }
    let res = (num_com - prefix - 1) as f64 / (len1 + len2 - 2 * prefix + 2) as f64;
    weight += (1.0 - weight) * res;
    weight
}

/// `1.0 - [`similarity`]`.
pub fn distance(s0: &str, s1: &str, long_strings: bool) -> f64 {
    1.0 - similarity(s0, s1, long_strings)
}

/// A [`StrCmp95`] similarity calculator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StrCmp95 {
    long_strings: bool,
}

impl StrCmp95 {
    pub fn new(long_strings: bool) -> Self {
        Self { long_strings }
    }

    pub fn long_strings(&self) -> bool {
        self.long_strings
    }

    pub fn similarity(&self, s0: &str, s1: &str) -> f64 {
        similarity(s0, s1, self.long_strings)
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1, self.long_strings)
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
    fn textdistance_examples() {
        assert_close(similarity("MARTHA", "MARHTA", false), 0.9611111111111111);
        assert_close(similarity("DWAYNE", "DUANE", false), 0.873);
        assert_close(similarity("DIXON", "DICKSONX", false), 0.8393333333333334);
        assert_close(similarity("TEST", "TEXT", false), 0.9066666666666666);
    }

    #[test]
    fn whitespace_and_case_are_normalized() {
        assert_close(
            similarity("  martha  ", "marhta", false),
            0.9611111111111111,
        );
        assert_close(similarity("  martha  ", "marhta", true), 0.9708333333333333);
    }

    #[test]
    fn empty_strings() {
        assert_eq!(similarity("", "", false), 1.0);
        assert_eq!(similarity("", "abc", false), 0.0);
        assert_eq!(similarity("abc", "", false), 0.0);
    }

    #[test]
    fn confusion_table_partial_credit() {
        assert_eq!(similarity("O", "0", false), 0.0);
        assert_close(similarity("A0", "AO", false), 0.7899999999999999);
    }

    #[test]
    fn unicode_uppercase() {
        assert_eq!(similarity("ß", "SS", false), 1.0);
        assert_eq!(similarity("Ä", "A", false), 0.0);
    }

    #[test]
    fn unicode_strings() {
        assert_eq!(similarity("上海", "上海", false), 1.0);
        assert_close(similarity("上海", "上每", false), 0.6666666666666666);
    }

    #[test]
    fn short_strings_get_a_prefix_boost() {
        assert_close(similarity("a", "ab", false), 0.8500000000000001);
    }

    #[test]
    fn long_string_boost() {
        assert_close(
            similarity("abcdefghij", "abcdefghiX", true),
            0.9714285714285714,
        );
    }

    #[test]
    fn similarity_is_symmetric() {
        let pairs = [
            ("MARTHA", "MARHTA"),
            ("DWAYNE", "DUANE"),
            ("TEST", "TEXT"),
            ("上海", "上每"),
        ];
        for (s0, s1) in pairs {
            assert_close(similarity(s0, s1, false), similarity(s1, s0, false));
        }
    }

    #[test]
    fn distance_is_one_minus_similarity() {
        let cases = [
            ("MARTHA", "MARHTA"),
            ("", ""),
            ("", "abc"),
            ("上海", "上每"),
        ];
        for (s0, s1) in cases {
            assert_close(distance(s0, s1, false), 1.0 - similarity(s0, s1, false));
            assert_close(distance(s0, s1, true), 1.0 - similarity(s0, s1, true));
        }
    }

    #[test]
    fn struct_delegates_to_functions() {
        let default = StrCmp95::default();
        assert!(!default.long_strings());
        assert_close(
            default.similarity("TEST", "TEXT"),
            similarity("TEST", "TEXT", false),
        );

        let long = StrCmp95::new(true);
        assert!(long.long_strings());
        assert_close(
            long.similarity("abcdefghij", "abcdefghiX"),
            similarity("abcdefghij", "abcdefghiX", true),
        );
        assert_close(
            long.distance("abcdefghij", "abcdefghiX"),
            distance("abcdefghij", "abcdefghiX", true),
        );
    }
}

//! Bag distance over character multisets.

use std::collections::HashMap;

/// Bag distance between the character multisets of `s0` and `s1`.
///
/// The result is `max(len(s0), len(s1))` minus the size of the multiset
/// intersection of the characters. Character order and position are ignored,
/// so anagrams are at distance 0. The result is a metric on multisets.
pub fn distance(s0: &str, s1: &str) -> usize {
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut len0 = 0usize;
    for c in s0.chars() {
        len0 += 1;
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut len1 = 0usize;
    let mut intersection = 0usize;
    for c in s1.chars() {
        len1 += 1;
        if let Some(count) = counts.get_mut(&c) {
            if *count > 0 {
                *count -= 1;
                intersection += 1;
            }
        }
    }

    len0.max(len1) - intersection
}

/// A [`Bag`] distance calculator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bag;

impl Bag {
    pub fn new() -> Self {
        Self
    }

    pub fn distance(&self, s0: &str, s1: &str) -> usize {
        distance(s0, s1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_examples() {
        assert_eq!(distance("qwe", "qwe"), 0);
        assert_eq!(distance("qwe", "erty"), 3);
        assert_eq!(distance("qwe", "ewq"), 0);
        assert_eq!(distance("qwe", "rtys"), 4);
        assert_eq!(distance("上海", "海上海"), 1);
    }

    #[test]
    fn empty_strings() {
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("", ""), 0);
    }

    #[test]
    fn partial_overlap() {
        assert_eq!(distance("aab", "abb"), 1);
    }

    #[test]
    fn is_symmetric() {
        let cases = [
            ("qwe", "erty"),
            ("aab", "abb"),
            ("上海", "海上海"),
            ("", "abc"),
        ];
        for (s0, s1) in cases {
            assert_eq!(distance(s0, s1), distance(s1, s0));
        }
    }

    #[test]
    fn satisfies_triangle_inequality() {
        let strings = all_binary_strings(3);
        for x in &strings {
            for y in &strings {
                for z in &strings {
                    assert!(
                        distance(x, z) <= distance(x, y) + distance(y, z),
                        "distance({x:?}, {z:?}) > distance({x:?}, {y:?}) + distance({y:?}, {z:?})"
                    );
                }
            }
        }
    }

    #[test]
    fn struct_delegates_to_function() {
        let bag = Bag::new();
        assert_eq!(bag, Bag);
        assert_eq!(bag.distance("aab", "abb"), distance("aab", "abb"));
    }

    fn all_binary_strings(max_len: usize) -> Vec<String> {
        let mut strings = vec![String::new()];
        for len in 1..=max_len {
            for bits in 0..(1usize << len) {
                let mut string = String::with_capacity(len);
                for position in 0..len {
                    string.push(if bits & (1 << position) == 0 {
                        'a'
                    } else {
                        'b'
                    });
                }
                strings.push(string);
            }
        }
        strings
    }
}

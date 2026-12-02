//! Optimal String Alignment (restricted Damerau-Levenshtein) distance.

/// A single edit operation in an Optimal String Alignment edit script.
///
/// Indices refer to 0-based Unicode scalar value (character) positions in the
/// source (`s0`) and target (`s1`) strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    /// Insert `s1[target]`.
    Insert { target: usize },
    /// Delete `s0[source]`.
    Delete { source: usize },
    /// Substitute `s0[source]` with `s1[target]`.
    Substitute { source: usize, target: usize },
    /// Transpose adjacent characters `s0[source..source + 2]` into `s1[target..target + 2]`.
    Transpose { source: usize, target: usize },
}

fn dp_table(a: &[char], b: &[char]) -> Vec<Vec<usize>> {
    let n = a.len();
    let m = b.len();
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate().take(n + 1) {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }

    for i in 1..=n {
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j - 1] + cost)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j] + 1);

            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + cost);
            }
        }
    }

    d
}

/// Optimal String Alignment distance.
///
/// This is the restricted edit distance where no substring may be edited more
/// than once. Empty strings are handled correctly: the distance from an empty
/// string to a string of length `n` is `n`.
pub fn distance(s0: &str, s1: &str) -> f64 {
    let a: Vec<char> = s0.chars().collect();
    let b: Vec<char> = s1.chars().collect();

    if a == b {
        return 0.0;
    }

    let n = a.len();
    let m = b.len();
    if n == 0 {
        return m as f64;
    }
    if m == 0 {
        return n as f64;
    }

    dp_table(&a, &b)[n][m] as f64
}

/// Optimal String Alignment edit-operation alignment (DP backtrace).
///
/// Returns a sequence of unit-cost [`EditOp`]s in application order that
/// transforms `s0` into `s1`. The number of returned operations always equals
/// `distance(s0, s1) as usize`.
pub fn alignment(s0: &str, s1: &str) -> Vec<EditOp> {
    let a: Vec<char> = s0.chars().collect();
    let b: Vec<char> = s1.chars().collect();
    let d = dp_table(&a, &b);

    let mut i = a.len();
    let mut j = b.len();
    let mut ops = Vec::with_capacity(d[i][j]);

    while i > 0 || j > 0 {
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] && d[i][j] == d[i - 1][j - 1] {
            i -= 1;
            j -= 1;
        } else if i > 1
            && j > 1
            && a[i - 1] == b[j - 2]
            && a[i - 2] == b[j - 1]
            && a[i - 1] != b[j - 1]
            && d[i][j] == d[i - 2][j - 2] + 1
        {
            ops.push(EditOp::Transpose {
                source: i - 2,
                target: j - 2,
            });
            i -= 2;
            j -= 2;
        } else if j > 0 && d[i][j] == d[i][j - 1] + 1 {
            ops.push(EditOp::Insert { target: j - 1 });
            j -= 1;
        } else if i > 0 && d[i][j] == d[i - 1][j] + 1 {
            ops.push(EditOp::Delete { source: i - 1 });
            i -= 1;
        } else {
            debug_assert!(i > 0 && j > 0 && d[i][j] == d[i - 1][j - 1] + 1);
            ops.push(EditOp::Substitute {
                source: i - 1,
                target: j - 1,
            });
            i -= 1;
            j -= 1;
        }
    }

    ops.reverse();
    ops
}

/// An [`OptimalStringAlignment`] calculator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct OptimalStringAlignment;

impl OptimalStringAlignment {
    pub fn new() -> Self {
        Self
    }

    pub fn distance(&self, s0: &str, s1: &str) -> f64 {
        distance(s0, s1)
    }

    pub fn alignment(&self, s0: &str, s1: &str) -> Vec<EditOp> {
        alignment(s0, s1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_example() {
        assert_eq!(distance("CA", "ABC"), 3.0);
    }

    #[test]
    fn empty_strings_have_their_length_as_distance() {
        assert_eq!(distance("", ""), 0.0);
        assert_eq!(distance("", "abc"), 3.0);
        assert_eq!(distance("abc", ""), 3.0);
    }

    #[test]
    fn adjacent_transposition() {
        assert_eq!(distance("CA", "AC"), 1.0);
        assert_eq!(distance("abcd", "abdc"), 1.0);
    }

    #[test]
    fn struct_delegates_to_function() {
        assert_eq!(OptimalStringAlignment::new().distance("CA", "ABC"), 3.0);
        assert_eq!(
            OptimalStringAlignment::new().alignment("CA", "AC"),
            alignment("CA", "AC")
        );
    }

    #[test]
    fn alignment_transposition() {
        assert_eq!(
            alignment("CA", "AC"),
            vec![EditOp::Transpose {
                source: 0,
                target: 0,
            }]
        );
    }

    #[test]
    fn alignment_empty_and_equal() {
        assert!(alignment("", "").is_empty());
        assert!(alignment("abc", "abc").is_empty());
        assert!(alignment("AA", "AA").is_empty());
        assert_eq!(
            alignment("", "abc"),
            vec![
                EditOp::Insert { target: 0 },
                EditOp::Insert { target: 1 },
                EditOp::Insert { target: 2 },
            ]
        );
        assert_eq!(
            alignment("abc", ""),
            vec![
                EditOp::Delete { source: 0 },
                EditOp::Delete { source: 1 },
                EditOp::Delete { source: 2 },
            ]
        );
        assert_eq!(
            alignment("上海", "上海市"),
            vec![EditOp::Insert { target: 2 }]
        );
    }

    #[test]
    fn alignment_op_count_equals_distance() {
        let cases = [
            ("CA", "ABC"),
            ("CA", "AC"),
            ("上海", "上海市"),
            ("", "abc"),
            ("abc", ""),
            ("abc", "abc"),
            ("cat", "cut"),
        ];
        for (s0, s1) in cases {
            assert_eq!(
                alignment(s0, s1).len(),
                distance(s0, s1) as usize,
                "mismatch for ({s0:?}, {s1:?})"
            );
        }
    }
}

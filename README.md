# python-string-similarity

[![CI](https://github.com/luozhouyang/python-string-similarity/actions/workflows/python-package.yml/badge.svg)](https://github.com/luozhouyang/python-string-similarity/actions/workflows/python-package.yml)
[![PyPI version](https://badge.fury.io/py/strsimpy.svg)](https://badge.fury.io/py/strsimpy)
[![Python](https://img.shields.io/pypi/pyversions/strsimpy.svg?style=plastic)](https://badge.fury.io/py/strsimpy)

Rust implementation with Python bindings of [tdebatty/java-string-similarity](https://github.com/tdebatty/java-string-similarity)


A library implementing different string similarity and distance measures. A dozen of algorithms (including Levenshtein edit distance and sibblings, Jaro-Winkler, Longest Common Subsequence, cosine similarity etc.) are currently implemented. The algorithms are written in Rust and exposed as an extension module through [PyO3](https://pyo3.rs/), while the public Python API is unchanged. Check the summary table below for the complete list...

- [python-string-similarity](#python-string-similarity)
  - [Download](#download)
  - [Implementation](#implementation)
  - [Overview](#overview)
  - [Normalized, metric, similarity and distance](#normalized-metric-similarity-and-distance)
    - [(Normalized) similarity and distance](#normalized-similarity-and-distance)
    - [Metric distances](#metric-distances)
  - [Shingles (n-gram) based similarity and distance](#shingles-n-gram-based-similarity-and-distance)
  - [Levenshtein](#levenshtein)
  - [Normalized Levenshtein](#normalized-levenshtein)
  - [Weighted Levenshtein](#weighted-levenshtein)
  - [Damerau-Levenshtein](#damerau-levenshtein)
  - [Optimal String Alignment](#optimal-string-alignment)
  - [Jaro-Winkler](#jaro-winkler)
  - [Strcmp95](#strcmp95)
  - [MLIPNS](#mlipns)
  - [Longest Common Subsequence](#longest-common-subsequence)
  - [Metric Longest Common Subsequence](#metric-longest-common-subsequence)
  - [Ratcliff-Obershelp](#ratcliff-obershelp)
  - [Sequence alignment](#sequence-alignment)
    - [Needleman-Wunsch](#needleman-wunsch)
    - [Smith-Waterman](#smith-waterman)
    - [Gotoh](#gotoh)
  - [N-Gram](#n-gram)
  - [Shingle (n-gram) based algorithms](#shingle-n-gram-based-algorithms)
    - [Q-Gram](#q-gram)
    - [Cosine similarity](#cosine-similarity)
    - [Jaccard index](#jaccard-index)
    - [Sorensen-Dice coefficient](#sorensen-dice-coefficient)
    - [Overlap coefficient (i.e., Szymkiewicz-Simpson)](#overlap-coefficient-ie-szymkiewicz-simpson)
    - [Tversky index](#tversky-index)
    - [Tanimoto similarity](#tanimoto-similarity)
  - [Token-based algorithms](#token-based-algorithms)
    - [Bag distance](#bag-distance)
    - [Monge-Elkan](#monge-elkan)
  - [Normalized compression distance](#normalized-compression-distance)
  - [Semantics, limitations and divergences](#semantics-limitations-and-divergences)
  - [Experimental](#experimental)
    - [SIFT4](#sift4)
  - [Development](#development)
  - [Changelog](#changelog)
  - [Users](#users)


## Download

From pypi:

```bash
# pip install strsim # deprecated, do not use this!
pip install -U strsimpy
```

Supported on Python 3.10+.

Prebuilt abi3 wheels are published for:

- Linux: x86_64 and aarch64, both manylinux (glibc) and musllinux (Alpine)
- macOS: x86_64 and arm64
- Windows: x64

Installing from the source distribution requires a Rust toolchain (1.85 or
newer) and [maturin](https://www.maturin.rs/); `pip` handles both automatically
when no wheel is available.

All public classes can be imported from the package root:

```python
from strsimpy import (
    Levenshtein, NormalizedLevenshtein, WeightedLevenshtein,
    Damerau, OptimalStringAlignment, JaroWinkler, StrCmp95, MLIPNS,
    LongestCommonSubsequence, MetricLCS, RatcliffObershelp,
    NeedlemanWunsch, SmithWaterman, Gotoh,
    NGram, QGram, Cosine, Jaccard, SorensenDice, OverlapCoefficient,
    Tversky, Tanimoto, Bag, MongeElkan,
    NormalizedCompressionDistance, SIFT4,
)
```

The per-module imports used in the examples below (`from strsimpy.levenshtein import Levenshtein`, etc.) remain supported.

## Implementation

The project is a Rust workspace with a thin Python packaging layer:

```text
crates/strsimpy-core/   Pure Rust implementations of every algorithm
crates/strsimpy-py/     PyO3 bindings (the strsimpy._strsimpy extension module)
python/strsimpy/        Python package, base classes and per-module compatibility shims
tests/                  Python integration tests
```

All string algorithms operate on Unicode code points, matching Python's
`len(str)` and indexing semantics. The Rust core has its own unit tests and is
usable as a normal Rust library; the Python package adds the historical class
API, base classes and module layout.

## Overview

The main characteristics of each implemented algorithm are presented below. The "cost" column gives an estimation of the computational cost to compute the similarity between two strings of length m and n respectively.

|  									|  						| Normalized? 	| Metric?	| Type    | Cost | Typical usage |
| --------					|-------			|-------------	|-------- | ------  | ---- | ---   |
| [Levenshtein](#levenshtein)		|distance 				| No 			| Yes 		|         | O(m*n) <sup>1</sup> |  |
| [Normalized Levenshtein](#normalized-levenshtein)	|distance<br>similarity	| Yes 			| No 		| 	      | O(m*n) <sup>1</sup> |  |
| [Weighted Levenshtein](#weighted-levenshtein)		|distance 				| No 			| No 		| 	      | O(m*n) <sup>1</sup> | OCR |
| [Damerau-Levenshtein](#damerau-levenshtein) <sup>3</sup> 	|distance 				| No 			| Yes 		| 	      | O(m*n) <sup>1</sup> |  |
| [Optimal String Alignment](#optimal-string-alignment) <sup>3</sup> |distance | No 			| No 		| 	      | O(m*n) <sup>1</sup> |  |
| [Jaro-Winkler](#jaro-winkler) 		|similarity<br>distance	| Yes  			| No 		| 	      | O(m*n) | typo correction |
| [Strcmp95](#strcmp95) 		|similarity<br>distance	| Yes  			| No 		| 	      | O(m*n) | US Census name matching |
| [MLIPNS](#mlipns) 		|similarity<br>distance	| Yes  			| No 		| 	      | O(max(m,n)) | product-name matching |
| [Longest Common Subsequence](#longest-common-subsequence) 		|distance 				| No 			| No 		| 	      | O(m*n) <sup>1,2</sup> | diff utility, GIT reconciliation |
| [Metric Longest Common Subsequence](#metric-longest-common-subsequence) |distance   			| Yes 			| Yes  		| 	      | O(m*n) <sup>1,2</sup> |  |
| [Ratcliff-Obershelp](#ratcliff-obershelp) 		|similarity<br>distance 	| Yes 			| No 		| 	      | O(m*n*min(m,n)) worst | Gestalt pattern matching |
| [Needleman-Wunsch](#needleman-wunsch) 		|score 	| No 			| No 		| Alignment | O(m*n) | global alignment |
| [Smith-Waterman](#smith-waterman) 		|score 	| No 			| No 		| Alignment | O(m*n) | local alignment |
| [Gotoh](#gotoh) 		|score 	| No 			| No 		| Alignment | O(m*n) | affine-gap alignment |
| [N-Gram](#n-gram)	 				|distance				| Yes  			| No 		| 	      | O(m*n) |  |
| [Q-Gram](#q-gram) 				|distance  			 	| No  			| No 		| Profile | O(m+n) |  |
| [Cosine similarity](#cosine-similarity) 				|similarity<br>distance | Yes  			| No  		| Profile | O(m+n) |  |
| [Jaccard index](#jaccard-index)				|similarity<br>distance | Yes  			| Yes  		| Set	  | O(m+n) |  |
| [Sorensen-Dice coefficient](#sorensen-dice-coefficient) 	|similarity<br>distance | Yes 			| No 		| Set	  | O(m+n) |  |
| [Overlap coefficient](#overlap-coefficient-ie-szymkiewicz-simpson) 	|similarity<br>distance | Yes 			| No 		| Set	  | O(m+n) |  |
| [Tversky index](#tversky-index) 	|similarity<br>distance | Yes 			| No 		| Set	  | O(m+n) | asymmetric set similarity |
| [Tanimoto similarity](#tanimoto-similarity) 	|similarity<br>distance | Yes 			| Yes 		| Set	  | O(m+n) | binary fingerprints |
| [Bag distance](#bag-distance) 	|distance | No 			| Yes 		| Multiset	  | O(m+n) | cheap filter for edit distance |
| [Monge-Elkan](#monge-elkan) 	|similarity<br>distance | Yes 			| No 		| Token	  | O(\|A\|*\|B\|*L²) | record linkage |
| [Normalized compression distance](#normalized-compression-distance) 	|distance | No 			| No 		| Compression	  | O(m+n) for RLE | compressor-based similarity |

[1] In this library, Levenshtein edit distance, LCS distance and their sibblings are computed using the **dynamic programming** method, which has a cost O(m.n). For Levenshtein distance, the algorithm is sometimes called **Wagner-Fischer algorithm** ("The string-to-string correction problem", 1974). The original algorithm uses a matrix of size m x n to store the Levenshtein distance between string prefixes.

If the alphabet is finite, it is possible to use the **method of four russians** (Arlazarov et al. "On economic construction of the transitive closure of a directed graph", 1970) to speedup computation. This was published by Masek in 1980 ("A Faster Algorithm Computing String Edit Distances"). This method splits the matrix in blocks of size t x t. Each possible block is precomputed to produce a lookup table. This lookup table can then be used to compute the string similarity (or distance) in O(nm/t). Usually, t is choosen as log(m) if m > n. The resulting computation cost is thus O(mn/log(m)). This method has not been implemented (yet).

[2] In "Length of Maximal Common Subsequences", K.S. Larsen proposed an algorithm that computes the length of LCS in time O(log(m).log(n)). But the algorithm has a memory requirement O(m.n²) and was thus not implemented here.

[3] There are two variants of Damerau-Levenshtein string distance: Damerau-Levenshtein with adjacent transpositions (also sometimes called unrestricted Damerau–Levenshtein distance) and Optimal String Alignment (also sometimes called restricted edit distance). For Optimal String Alignment, no substring can be edited more than once.

## Normalized, metric, similarity and distance
Although the topic might seem simple, a lot of different algorithms exist to measure text similarity or distance. Therefore the library defines some interfaces to categorize them.

### (Normalized) similarity and distance

- StringSimilarity : Implementing algorithms define a similarity between strings (0 means strings are completely different).
- NormalizedStringSimilarity : Implementing algorithms define a similarity between 0.0 and 1.0, like Jaro-Winkler for example.
- StringDistance : Implementing algorithms define a distance between strings (0 means strings are identical), like Levenshtein for example. The maximum distance value depends on the algorithm.
- NormalizedStringDistance : This interface extends StringDistance. For implementing classes, the computed distance value is between 0.0 and 1.0. NormalizedLevenshtein is an example of NormalizedStringDistance.

Generally, algorithms that implement NormalizedStringSimilarity also implement NormalizedStringDistance, and similarity = 1 - distance. But there are a few exceptions, like N-Gram similarity and distance (Kondrak)...

### Metric distances
The MetricStringDistance interface : A few of the distances are actually metric distances, which means that verify the triangle inequality d(x, y) <= d(x,z) + d(z,y). For example, Levenshtein is a metric distance, but NormalizedLevenshtein is not.

A lot of nearest-neighbor search algorithms and indexing structures rely on the triangle inequality. 

## Shingles (n-gram) based similarity and distance
A few algorithms work by converting strings into sets of n-grams (sequences of n characters, also sometimes called k-shingles). The similarity or distance between the strings is then the similarity or distance between the sets.

Some of them, like jaccard, consider strings as sets of shingles, and don't consider the number of occurences of each shingle. Others, like cosine similarity, work using what is sometimes called the profile of the strings, which takes into account the number of occurences of each shingle.

For these algorithms, another use case is possible when dealing with large datasets:
1. compute the set or profile representation of all the strings
2. compute the similarity between sets or profiles

## Levenshtein
The Levenshtein distance between two words is the minimum number of single-character edits (insertions, deletions or substitutions) required to change one word into the other.

It is a metric string distance. This implementation uses dynamic programming (Wagner–Fischer algorithm), with only 2 rows of data. The space requirement is thus O(m) and the algorithm runs in O(m.n).

```python
from strsimpy.levenshtein import Levenshtein

levenshtein = Levenshtein()
print(levenshtein.distance('My string', 'My $string'))
print(levenshtein.distance('My string', 'My $string'))
print(levenshtein.distance('My string', 'My $string'))

```  


## Normalized Levenshtein
This distance is computed as levenshtein distance divided by the length of the longest string. The resulting value is always in the interval [0.0 1.0] but it is not a metric anymore!

The similarity is computed as 1 - normalized distance.

```python
from strsimpy.normalized_levenshtein import NormalizedLevenshtein

normalized_levenshtein = NormalizedLevenshtein()
print(normalized_levenshtein.distance('My string', 'My $string'))
print(normalized_levenshtein.distance('My string', 'My $string'))
print(normalized_levenshtein.distance('My string', 'My $string'))

print(normalized_levenshtein.similarity('My string', 'My $string'))
print(normalized_levenshtein.similarity('My string', 'My $string'))
print(normalized_levenshtein.similarity('My string', 'My $string'))

```  

## Weighted Levenshtein
An implementation of Levenshtein that allows to define different weights for different character substitutions.

This algorithm is usually used for optical character recognition (OCR) applications. For OCR, the cost of substituting P and R is lower then the cost of substituting P and M for example because because from and OCR point of view P is similar to R.

It can also be used for keyboard typing auto-correction. Here the cost of substituting E and R is lower for example because these are located next to each other on an AZERTY or QWERTY keyboard. Hence the probability that the user mistyped the characters is higher.

```python
from strsimpy.weighted_levenshtein import WeightedLevenshtein


def insertion_cost(char):
    return 1.0


def deletion_cost(char):
    return 1.0


def substitution_cost(char_a, char_b):
    if char_a == 't' and char_b == 'r':
        return 0.5
    return 1.0

weighted_levenshtein = WeightedLevenshtein(
    substitution_cost_fn=substitution_cost,
    insertion_cost_fn=insertion_cost,
    deletion_cost_fn=deletion_cost)
print(weighted_levenshtein.distance('String1', 'String2'))

```

## Damerau-Levenshtein
Similar to Levenshtein, Damerau-Levenshtein distance with transposition (also sometimes calls unrestricted Damerau-Levenshtein distance) is the minimum number of operations needed to transform one string into the other, where an operation is defined as an insertion, deletion, or substitution of a single character, or a **transposition of two adjacent characters**.

It does respect triangle inequality, and is thus a metric distance.

This is not to be confused with the optimal string alignment distance, which is an extension where no substring can be edited more than once.

```python
from strsimpy.damerau import Damerau

damerau = Damerau()
print(damerau.distance('ABCDEF', 'ABDCEF'))
print(damerau.distance('ABCDEF', 'BACDFE'))
print(damerau.distance('ABCDEF', 'ABCDE'))
print(damerau.distance('ABCDEF', 'BCDEF'))
print(damerau.distance('ABCDEF', 'ABCGDEF'))
print(damerau.distance('ABCDEF', 'POIU'))

```

Will produce:

```
1
2
1
1
1
6
```

## Optimal String Alignment
The Optimal String Alignment variant of Damerau–Levenshtein (sometimes called the restricted edit distance) computes the number of edit operations needed to make the strings equal under the condition that **no substring is edited more than once**, whereas the true Damerau–Levenshtein presents no such restriction.
The difference from the algorithm for Levenshtein distance is the addition of one recurrence for the transposition operations.

Note that for the optimal string alignment distance, the triangle inequality does not hold and so it is not a true metric.

Use `alignment(s0, s1)` to retrieve the edit operations (`insert`, `delete`, `substitute`, `transpose`) behind the distance score as `(op, source, target)` tuples.

```python
from strsimpy.optimal_string_alignment import OptimalStringAlignment

optimal_string_alignment = OptimalStringAlignment()
print(optimal_string_alignment.distance('CA', 'ABC'))
print(optimal_string_alignment.alignment('CA', 'ABC'))
print(optimal_string_alignment.alignment('CA', 'AC'))

```

Will produce:

```
3
[('delete', 'C', ''), ('insert', '', 'B'), ('insert', '', 'C')]
[('transpose', 'CA', 'AC')]
```

## Jaro-Winkler
Jaro-Winkler is a string edit distance that was developed in the area of record linkage (duplicate detection) (Winkler, 1990). The Jaro–Winkler distance metric is designed and best suited for short strings such as person names, and to detect typos.

Jaro-Winkler computes the similarity between 2 strings, and the returned value lies in the interval [0.0, 1.0].
It is (roughly) a variation of Damerau-Levenshtein, where the substitution of 2 close characters is considered less important then the substitution of 2 characters that a far from each other.

The distance is computed as 1 - Jaro-Winkler similarity.

```python
from strsimpy.jaro_winkler import JaroWinkler

jarowinkler = JaroWinkler()
print(jarowinkler.similarity('My string', 'My tsring'))
print(jarowinkler.similarity('My string', 'My ntrisg'))

```

will produce:

```
0.9740740740740741
0.8962962962962963
```

## Strcmp95
Strcmp95 is the string comparison routine used by the US Census Bureau
(Winkler, 1990). It is a Jaro-Winkler variant that also gives partial credit
for character pairs that are common OCR or phonetic confusions (`0`/`O`,
`1`/`I`, `A`/`E`, `B`/`V`, ...).

The calculator first strips surrounding whitespace and uppercases both inputs.
The result lies in [0.0, 1.0] and the distance is `1 - similarity`.

```python
from strsimpy.strcmp95 import StrCmp95

strcmp95 = StrCmp95()
print(strcmp95.similarity('MARTHA', 'MARHTA'))
print(strcmp95.similarity('DWAYNE', 'DUANE'))
print(strcmp95.similarity('DIXON', 'DICKSONX'))
```

will produce:

```
0.9611111111111111
0.873
0.8393333333333334
```

Limitations:
- Partial credit is limited to the ASCII ranges used by the original C
  implementation; non-ASCII characters can still match exactly but never
  receive confusion-table credit (`Ä` vs `A` scores 0).
- Unicode uppercasing is applied per code point using Rust's Unicode tables,
  which may differ from Python's `str.upper()` for a handful of exotic code
  points. Common cases such as `ß` -> `SS` behave identically.
- The confusion table only applies when at least one exact match exists, so
  `('O', '0')` scores 0 even though the table contains that pair.
- `long_strings=True` enables the extra long-string adjustment of the original
  algorithm.

## MLIPNS
MLIPNS (Modified Language-Independent Product Name Search) is a binary
similarity measure from product-name matching (Shannaq & Alexandrov, 2010).
It compares strings using a Hamming-style distance that tolerates different
lengths, then allows up to `max_mismatches` character removals while the
mismatch ratio stays below `threshold`.

```python
from strsimpy.mlipns import MLIPNS

mlipns = MLIPNS()
print(mlipns.similarity('abcg', 'abcdeg'))
print(mlipns.similarity('abcg', 'abcdefg'))
print(mlipns.similarity('ab', 'cd'))
```

will produce:

```
1.0
0.0
1.0
```

Limitations:
- The result is always 0 or 1, and `distance` is `1 - similarity`; it is not a
  metric.
- The measure is deliberately permissive for short strings (`'ab'` vs `'cd'`
  is considered similar). Do not use it as a general-purpose similarity.
- `threshold` must be between 0 and 1. `max_mismatches` is the number of extra
  comparison rounds after the first one.

## Longest Common Subsequence

The longest common subsequence (LCS) problem consists in finding the longest subsequence common to two (or more) sequences. It differs from problems of finding common substrings: unlike substrings, subsequences are not required to occupy consecutive positions within the original sequences.

It is used by the diff utility, by Git for reconciling multiple changes, etc.

The LCS distance between strings X (of length n) and Y (of length m) is n + m - 2 |LCS(X, Y)|
min = 0
max = n + m

LCS distance is equivalent to Levenshtein distance when only insertion and deletion is allowed (no substitution), or when the cost of the substitution is the double of the cost of an insertion or deletion.

This class implements the dynamic programming approach with two rolling rows, which has a space requirement O(n) (with n = len(s1)) and computation cost O(m.n).

In "Length of Maximal Common Subsequences", K.S. Larsen proposed an algorithm that computes the length of LCS in time O(log(m).log(n)). But the algorithm has a memory requirement O(m.n²) and was thus not implemented here.

```python
from strsimpy.longest_common_subsequence import LongestCommonSubsequence
lcs = LongestCommonSubsequence()
print(lcs.distance('AGCAT', 'GAC'))
4
print(lcs.length('AGCAT', 'GAC'))
2
print(lcs.distance('AGCAT', 'AGCT'))
1
print(lcs.length('AGCAT', 'AGCT'))
4

```

## Metric Longest Common Subsequence
Distance metric based on Longest Common Subsequence, from the notes "An LCS-based string metric" by Daniel Bakkelund.
http://heim.ifi.uio.no/~danielry/StringMetric.pdf

The distance is computed as 1 - |LCS(s1, s2)| / max(|s1|, |s2|)  

```python
from strsimpy.metric_lcs import MetricLCS

metric_lcs = MetricLCS()
s1 = 'ABCDEFG'
s2 = 'ABCDEFHJKL'

# LCS: ABCDEF => length = 6
# longest = s2 => length = 10
# => 1 - 6/10 = 0.4
print(metric_lcs.distance(s1, s2))

# LCS: ABDF => length = 4
# longest = ABDEF => length = 5
# => 1 - 4 / 5 = 0.2
print(metric_lcs.distance('ABDEF', 'ABDIF'))

```  

will produce:

```
0.4
0.19999999999999996
```

## Ratcliff-Obershelp
Ratcliff-Obershelp (Gestalt pattern matching) repeatedly finds the longest
common substring, recurses on the parts to its left and right, and returns
`2 * matched / (len(s0) + len(s1))`. It is the algorithm behind Python's
`difflib.SequenceMatcher.ratio()`.

```python
from strsimpy.ratcliff_obershelp import RatcliffObershelp

ratcliff = RatcliffObershelp()
print(ratcliff.similarity('abcd', 'bcde'))
print(ratcliff.similarity('bcd', 'aadcbbddd'))
print(ratcliff.similarity('aadcbbddd', 'bcd'))
```

will produce:

```
0.75
0.3333333333333333
0.16666666666666666
```

Limitations:
- Ties between equally long common substrings are resolved like Python's
  `difflib`: earliest start in the first string, then earliest start in the
  second. This means the measure is **not guaranteed to be symmetric** on
  inputs with repeated patterns, as the last two example values show.
- Whitespace is not normalized; spaces count as ordinary characters.
- It is not a metric.
- The worst-case cost is O(m*n*min(m,n)); the implementation uses an explicit
  stack, so long repetitive inputs do not overflow the call stack.

## Sequence alignment
`NeedlemanWunsch`, `SmithWaterman` and `Gotoh` expose sequence-alignment
**scores**, not distances. They provide:

- `score(s0, s1)`: the optimal alignment score as a float.
- `alignment(s0, s1)`: a list of `(op, source, target)` tuples, where `op` is
  `"match"`, `"substitute"`, `"insert"` or `"delete"`. Indels use an empty
  string for the absent character.

The default scoring is `match_score=1.0`, `mismatch_score=-1.0` and
`gap_cost=1.0`. Scores may be negative; no normalized distance or similarity
is defined for these classes.

`score()` only keeps rolling rows (O(min(m,n)) memory), while `alignment()`
builds the full matrix for traceback (O(m*n) memory) and uses a deterministic
tie-breaking order.

### Needleman-Wunsch
Global alignment with a linear gap penalty. Every character of both strings is
either aligned or gapped.

```python
from strsimpy.needleman_wunsch import NeedlemanWunsch

nw = NeedlemanWunsch()
print(nw.score('GATTACA', 'GCATGCU'))
print(nw.score('', 'abc'))
print(nw.alignment('CAT', 'CUT'))
```

will produce:

```
0.0
-3.0
[('match', 'C', 'C'), ('substitute', 'A', 'U'), ('match', 'T', 'T')]
```

### Smith-Waterman
Local alignment: the score is the maximum cell of the dynamic-programming
matrix, and the alignment covers the best matching substrings only. It is
always non-negative.

```python
from strsimpy.smith_waterman import SmithWaterman

sw = SmithWaterman()
print(sw.score('AGACTAGTTAC', 'CGAGACGT'))
print(sw.score('abc', 'xyz'))
```

will produce:

```
4.0
0.0
```

Note: some reference implementations, including TextDistance, return the
bottom-right cell instead of the maximum and therefore report 1.0 for the
first example. This library uses the correct local-alignment score.

### Gotoh
Global alignment with affine gap penalties. A gap of length `L` costs
`gap_open + (L - 1) * gap_extend` (defaults `gap_open=1.0`,
`gap_extend=0.5`).

```python
from strsimpy.gotoh import Gotoh

gotoh = Gotoh()
print(gotoh.score('GATTACA', 'GCATGCU'))
print(gotoh.score('', 'abc'))
print(gotoh.score('a', 'aaaa'))
```

will produce:

```
0.0
-2.0
-1.0
```

Limitations:
- Only a single match score and mismatch score are supported; arbitrary
  substitution matrices are not exposed yet.
- `gap_extend=0` does **not** reduce to Needleman-Wunsch's linear gap: a whole
  gap run then costs `gap_open` once, while a linear alignment charges
  `gap_cost` per gap character.
- Empty strings are handled explicitly (unlike TextDistance, which raises
  `IndexError` for Gotoh with an empty input).
- `alignment()` emits one op per gap character; consecutive indels are not
  grouped into gap runs.

## N-Gram

Normalized N-Gram distance as defined by Kondrak, "N-Gram Similarity and Distance", String Processing and Information Retrieval, Lecture Notes in Computer Science Volume 3772, 2005, pp 115-126.

http://webdocs.cs.ualberta.ca/~kondrak/papers/spire05.pdf

The algorithm uses affixing with special character '\n' to increase the weight of first characters. The normalization is achieved by dividing the total similarity score the original length of the longest word.

In the paper, Kondrak also defines a similarity measure, which is not implemented (yet).

```python
from strsimpy.ngram import NGram

twogram = NGram(2)
print(twogram.distance('ABCD', 'ABTUIO'))

s1 = 'Adobe CreativeSuite 5 Master Collection from cheap 4zp'
s2 = 'Adobe CreativeSuite 5 Master Collection from cheap d1x'
fourgram = NGram(4)
print(fourgram.distance(s1, s2))

```

## Shingle (n-gram) based algorithms
A few algorithms work by converting strings into sets of n-grams (sequences of n characters, also sometimes called k-shingles). The similarity or distance between the strings is then the similarity or distance between the sets.

The cost for computing these similarities and distances is mainly domnitated by k-shingling (converting the strings into sequences of k characters). Therefore there are typically two use cases for these algorithms:

Directly compute the distance between strings:

```python
from strsimpy.qgram import QGram

qgram = QGram(2)
print(qgram.distance('ABCD', 'ABCE'))

```  

Or, for large datasets, pre-compute the profile of all strings. The similarity can then be computed between profiles:

```python
from strsimpy.cosine import Cosine

cosine = Cosine(2)
s0 = 'My first string'
s1 = 'My other string...'
p0 = cosine.get_profile(s0)
p1 = cosine.get_profile(s1)
print(cosine.similarity_profiles(p0, p1))

```

Pay attention, this only works if the same KShingling object is used to parse all input strings !


### Q-Gram
Q-gram distance, as defined by Ukkonen in "Approximate string-matching with q-grams and maximal matches"
http://www.sciencedirect.com/science/article/pii/0304397592901434

The distance between two strings is defined as the L1 norm of the difference of their profiles (the number of occurences of each n-gram): SUM( |V1_i - V2_i| ). Q-gram distance is a lower bound on Levenshtein distance, but can be computed in O(m + n), where Levenshtein requires O(m.n)


### Cosine similarity
The similarity between the two strings is the cosine of the angle between these two vectors representation, and is computed as V1 . V2 / (|V1| * |V2|)

Distance is computed as 1 - cosine similarity.

If either profile has zero norm (for example, whitespace normalization leaves no
shingles), the similarity is 0. Identical input strings still have similarity 1.

### Jaccard index
Like Q-Gram distance, the input strings are first converted into sets of n-grams (sequences of n characters, also called k-shingles), but this time the cardinality of each n-gram is not taken into account. Each input string is simply a set of n-grams. The Jaccard index is then computed as |V1 inter V2| / |V1 union V2|.

Distance is computed as 1 - similarity.
Jaccard index is a metric distance.

### Sorensen-Dice coefficient
Similar to Jaccard index, but this time the similarity is computed as 2 * |V1 inter V2| / (|V1| + |V2|).

Distance is computed as 1 - similarity.

### Overlap coefficient (i.e., Szymkiewicz-Simpson)
Very similar to Jaccard and Sorensen-Dice measures, but this time the similarity is computed as |V1 inter V2| / Min(|V1|,|V2|). Tends to yield higher similarity scores compared to the other overlapping coefficients. Always returns the highest similarity score (1) if one given string is the subset of the other. 

Distance is computed as 1 - similarity.

### Tversky index
The Tversky index generalizes Jaccard and Dice:

```
|A ∩ B| / (|A ∩ B| + alpha * |A \ B| + beta * |B \ A|)
```

The inputs are converted to **sets** of k-shingles (the same profiles used by
Jaccard), so repeated shingles are counted once. `alpha=beta=1` is the Jaccard
index; `alpha=beta=0.5` is the Sorensen-Dice coefficient.

```python
from strsimpy.tversky import Tversky

print(Tversky(1, 1.0, 1.0).similarity('abc', 'bcd'))
print(Tversky(1, 1.0, 0.0).similarity('abc', 'ab'))
print(Tversky(1, 1.0, 0.0).similarity('ab', 'abc'))
```

will produce:

```
0.5
0.6666666666666666
1.0
```

Limitations:
- The index is asymmetric when `alpha != beta`; the last two values above are
  the two directions of the same pair.
- This is the standard set-based definition. TextDistance counts duplicate
  shingles (a multiset), so results differ on inputs such as `('aaa', 'aa')`.
- `alpha` and `beta` must be finite, non-negative and not both zero.

### Tanimoto similarity
For binary/set vectors the Tanimoto similarity is the Jaccard index:

```
|A ∩ B| / |A ∪ B|
```

`Tanimoto(k)` is therefore equivalent to `Jaccard(k)` and its distance is
`1 - similarity` (a metric).

```python
from strsimpy.tanimoto import Tanimoto

tanimoto = Tanimoto(2)
print(tanimoto.similarity('night', 'nacht'))
print(tanimoto.distance('night', 'nacht'))
```

will produce:

```
0.14285714285714285
0.8571428571428572
```

Limitations:
- TextDistance's `Tanimoto` returns `log2(Jaccard)`, which produces negative
  similarities and `-inf` for disjoint inputs. This library deliberately does
  not follow that non-standard behaviour.
- Only the set/binary definition is implemented; the extended real-valued
  count-vector variant is not exposed.

## Token-based algorithms
The following metrics compare whitespace-separated tokens (or characters, for
Bag). They operate on Unicode code points and do not use the shingle profile.

### Bag distance
Bag distance is the maximum multiset difference:

```
max(|A \ B|, |B \ A|)
```

which equals `max(len(s0), len(s1)) - |A ∩ B|` for character multisets. It is a
metric and a cheap lower bound/filter for edit distance.

```python
from strsimpy.bag import Bag

bag = Bag()
print(bag.distance('qwe', 'ewq'))
print(bag.distance('qwe', 'rtys'))
print(bag.distance('', 'abc'))
```

will produce:

```
0
4
3
```

Limitations:
- Operates on characters, not words, and does not normalize whitespace.
- Only `distance()` is provided. The measure is a distance, not a normalized
  similarity; use `max(len(s0), len(s1))` to normalize it if needed.

### Monge-Elkan
Monge-Elkan compares two token sequences with a secondary string similarity:

```
ME(A, B) = (1 / |A|) * sum over a in A of max over b in B of sim_inner(a, b)
```

`similarity(s0, s1)` splits both strings on Python-style whitespace. The
secondary similarity is `"jaro_winkler"` by default; `"normalized_levenshtein"`
is also available. `symmetric=True` averages `ME(A, B)` and `ME(B, A)`.

```python
from strsimpy.monge_elkan import MongeElkan

monge_elkan = MongeElkan()
print(monge_elkan.similarity('Niall', 'Neal'))
print(monge_elkan.similarity('a b', 'b c'))
print(MongeElkan(symmetric=True).similarity('a b', 'a'))
```

will produce:

```
0.8049999999999999
0.5
0.75
```

Limitations:
- Tokenization is whitespace-based only; pass pre-tokenized text by joining
  tokens with spaces, or split/join around the call.
- The default measure is asymmetric, like the original Monge-Elkan method.
  Use `symmetric=True` when a symmetric score is required.
- Both token lists being empty (including whitespace-only inputs) yields
  similarity 1; one empty token list yields 0.
- TextDistance's multi-token implementation divides by `|A|^2`, which only
  matches the standard formula for single-token inputs. This library uses the
  standard formula.

## Normalized compression distance
Normalized compression distance (NCD) compares the compressed sizes of the two
inputs and their concatenation:

```
(C(s0 + s1) - min(C(s0), C(s1))) / max(C(s0), C(s1))
```

The two concatenation orders are evaluated and the smaller compressed size is
used, which makes the measure symmetric. Only a run-length encoder (RLE) is
currently available.

```python
from strsimpy.normalized_compression_distance import NormalizedCompressionDistance

ncd = NormalizedCompressionDistance()
print(ncd.distance('aaaa', 'aaab'))
print(ncd.distance('abc', 'abc'))
print(ncd.distance('', 'abc'))
```

will produce:

```
0.3333333333333333
1.0
1.0
```

Limitations:
- Only the `"rle"` compressor is implemented; zlib, bz2 and lzma are not
  shipped, to keep the Rust core dependency-free.
- Values are compressor-dependent. **Identical strings do not necessarily
  score 0** (RLE gives 1.0 for `'abc'` vs `'abc'`, but 0.0 for `'aaa'` vs
  `'aaa'`), and values are not guaranteed to lie in [0, 1].
- RLE operates on Unicode code points and measures the compressed size in
  characters, not bytes.
- Only `distance()` is provided.

## Semantics, limitations and divergences
This section collects the deliberate choices that differ from other
implementations (notably TextDistance 4.6.2):

- **Tversky** uses k-shingle **sets**; TextDistance uses multisets.
- **Tanimoto** is the standard set measure (equal to Jaccard); TextDistance
  applies `log2` and can return `-inf`.
- **Ratcliff-Obershelp** follows `difflib`'s tie-breaking (earliest start in
  the first string, then the second), so it can be asymmetric on repeated
  patterns. Whitespace is not normalized.
- **MLIPNS** is a binary product-name heuristic, not a general similarity, and
  is very permissive on short inputs.
- **StrCmp95** strips surrounding whitespace and uppercases both
  inputs. Confusion-table credit is ASCII-only and requires at least one exact
  match. Unicode uppercase tables can differ from Python's for exotic code
  points.
- **Monge-Elkan** uses whitespace tokenization, a bounded inner similarity
  (`jaro_winkler` or `normalized_levenshtein`), and the standard formula; it
  is asymmetric by default.
- **Bag** is character-based and exposes only `distance()`.
- **Needleman-Wunsch, Smith-Waterman and Gotoh** expose raw alignment
  **scores**, not distances or normalized similarities. Scores may be
  negative. Default scoring is match=+1, mismatch=-1, gap=1
  (`Gotoh` gap_open=1, gap_extend=0.5). Smith-Waterman returns the maximum
  matrix cell rather than the bottom-right cell.
- **Normalized compression distance** uses RLE only, is compressor-dependent,
  and identical inputs are not guaranteed to score 0.

## Experimental

### SIFT4
SIFT4 is a general purpose string distance algorithm inspired by JaroWinkler and Longest Common Subsequence. It was developed to produce a distance measure that matches as close as possible to the human perception of string distance. Hence it takes into account elements like character substitution, character distance, longest common subsequence etc. It was developed using experimental testing, and without theoretical background.

```python
from strsimpy import SIFT4

s = SIFT4()

# result: 11
s.distance('This is the first string', 'And this is another string') # 11
# result: 12
s.distance('Lorem ipsum dolor sit amet, consectetur adipiscing elit.', 'Amet Lorm ispum dolor sit amet, consetetur adixxxpiscing elit.', maxoffset=10)
```

A tokenizer can be supplied as a callable or as one of the named presets
`"ngram"`, `"wordsplit"` and `"characterfrequency"`. The `"ngram"` preset
splits into overlapping character bigrams (`SIFT4Options.ngramtokenizer` with
its default `n=2`); use `functools.partial(SIFT4Options.ngramtokenizer, n=3)`
to choose another n-gram size.

## Development

Prerequisites: Python 3.10+, Rust 1.85+ and a C compiler. [maturin](https://www.maturin.rs/) drives the build.

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install maturin pytest "black==26.10.1" "ruff==0.17.3"
maturin develop          # build the extension and install it in the venv
pytest                   # Python integration tests
black --check python tests   # verify formatting
ruff check --select RUF022 python tests   # verify __all__ ordering
cargo test --workspace   # Rust unit tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Python code is formatted with [Black](https://black.readthedocs.io/) using its
recommended defaults (88 columns, configured in `pyproject.toml`). Apply the
formatter with `black python tests`. `__all__` lists are checked with Ruff's
`RUF022` rule.

Build release artifacts locally with:

```bash
maturin build --release --out dist
maturin sdist --out dist
```

CI runs the Rust checks and the Python test suite on Python 3.10-3.13. The
release workflow builds abi3 wheels for Linux, macOS and Windows and publishes
them to PyPI together with the source distribution.

## Changelog

### 0.5.0
- Added token/set metrics: `Tversky`, `Tanimoto`, `Bag` and `MongeElkan`.
- Added edit-based metrics: `MLIPNS` and `StrCmp95`.
- Added `RatcliffObershelp` with difflib-compatible tie-breaking.
- Added sequence alignment scores: `NeedlemanWunsch`, `SmithWaterman` and
  `Gotoh` (score + alignment path).
- Added `NormalizedCompressionDistance` with an RLE compressor.
- Documented semantics, limitations and divergences from TextDistance,
  including set semantics for Tversky, the standard Tanimoto definition,
  asymmetric Ratcliff-Obershelp tie-breaking, raw alignment score APIs and
  the RLE-only compressor.

### 0.4.4
- Added `OptimalStringAlignment.alignment()`, which returns the edit
  operations (`insert`, `delete`, `substitute`, `transpose`) behind the
  distance score as `(op, source, target)` tuples (#48).

### 0.4.3
- Fixed `Jaccard` returning `NaN` when whitespace normalization removed every
  shingle from both inputs; similarity is now 0 and distance is 1 in that case
  (#47).

### 0.4.2
- Restored `JaroWinkler.matches()` as a public static method returning
  `[matches, transpositions, prefix length, longer input length]` (#45).
- Added pickle support to every calculator, preserving constructor options
  (`JaroWinkler` threshold, `NGram.n`, the shingle `k` and weighted-Levenshtein
  cost functions). This restores multiprocessing workflows that pass bound
  `distance` methods to workers (#44).
- `Cosine.similarity_profiles()` and `QGram.distance_profile()` accept any
  Python mapping again, including `MappingProxyType`, `UserDict` and `Counter`
  (#46).
- Fixed `SIFT4Options.ngramtokenizer()` dropping the final two n-grams, which
  made suffix-only differences invisible; it now returns all `len(s) - n + 1`
  windows (#42).
- Fixed the `tokenizer="ngram"` SIFT4 preset raising `TypeError`; n-gram
  tokenization now defaults to `n=2` (#43).

### 0.4.1
- Fixed `NGram` treating literal newline characters in the input as its internal
  padding marker, which produced incorrect edit costs and normalized distances
  above 1 (for example, `NGram(1).distance("\na", "\nb")` returned 1.5 instead
  of 0.5) (#41). Thanks to @Narek-Khachikyan.

### 0.4.0
- Reimplemented all algorithms in Rust and exposed them through PyO3. The
  Python API, package root exports and per-module imports are unchanged.
- Published abi3 wheels (Python 3.10+) for Linux (manylinux and musllinux,
  x86_64/aarch64), macOS (x86_64/arm64) and Windows x64.
- Fixed `OptimalStringAlignment` returning 0 when one of the strings is empty.
- Fixed `SorensenDice` raising `ZeroDivisionError` when both shingle profiles
  are empty; similarity is now 0 in that case.
- `NGram` now uses the upstream `java-string-similarity` loop bounds, fixing
  too-small distances for some length-mismatched inputs.
- Added a Rust test suite and expanded the Python tests.
- Python sources are formatted with Black (`black --check` in CI).
- `__all__` ordering is enforced in CI with Ruff's `RUF022` rule.

### 0.3.0
- Export `JaroWinkler` and `OverlapCoefficient` from the package root, so every public class is importable as `from strsimpy import ...`.
- Fix `Cosine` and `OverlapCoefficient` raising `ZeroDivisionError` when whitespace normalization leaves an empty shingle profile; similarity is now 0 in that case.
- Fix named SIFT4 token matchers (`options={'tokenmatcher': ...}`) raising `KeyError`.
- Faster `Levenshtein` implementation and a memory-efficient rolling-row `LongestCommonSubsequence` (same results, fewer allocations).
- Test on Python 3.10-3.13.

## Users
* [StringSimilarity.NET](https://github.com/feature23/StringSimilarity.NET) a .NET port of java-string-similarity

Use java-string-similarity in your project and want it to be mentioned here? Don't hesitate to drop me a line!

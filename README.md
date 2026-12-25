# python-string-similarity

[![CI](https://github.com/luozhouyang/python-string-similarity/actions/workflows/python-package.yml/badge.svg)](https://github.com/luozhouyang/python-string-similarity/actions/workflows/python-package.yml)
[![Docs](https://img.shields.io/badge/docs-luozhouyang.com-blue)](https://luozhouyang.com/python-string-similarity/)
[![PyPI version](https://badge.fury.io/py/strsimpy.svg)](https://badge.fury.io/py/strsimpy)
[![Python](https://img.shields.io/pypi/pyversions/strsimpy.svg?style=plastic)](https://badge.fury.io/py/strsimpy)

A library implementing string similarity and distance measures, written in
Rust and exposed to Python through [PyO3](https://pyo3.rs/). It is inspired by
[tdebatty/java-string-similarity](https://github.com/tdebatty/java-string-similarity)
and keeps the original Python API.

**Full documentation:** https://luozhouyang.com/python-string-similarity/

The documentation site covers installation, quick start, every algorithm,
selection guidance, the API reference and the known limitations. This README is
a short overview. The docs source lives in the unified
[`luozhouyang.com`](https://github.com/luozhouyang/luozhouyang.com/tree/main/src/content/docs/python-string-similarity)
site, built with [Cloudflare Nimbus](https://nimbus-docs.com).

## Download

```bash
pip install -U strsimpy
```

Python 3.10+ is supported. Prebuilt abi3 wheels are published for:

- Linux: x86_64 and aarch64, both manylinux (glibc) and musllinux (Alpine)
- macOS: x86_64 and arm64
- Windows: x64

Installing from the source distribution requires a Rust toolchain (1.85 or
newer) and [maturin](https://www.maturin.rs/); `pip` handles both automatically
when no wheel is available.

## Quick start

```python
from strsimpy import (
    JaroWinkler,
    Levenshtein,
    NeedlemanWunsch,
    NormalizedCompressionDistance,
    Tversky,
)

print(Levenshtein().distance("kitten", "sitting"))              # 3
print(JaroWinkler().similarity("MARTHA", "MARHTA"))             # 0.9611111111111111
print(Tversky(2, 1.0, 1.0).similarity("night", "nacht"))        # 0.14285714285714285
print(NeedlemanWunsch().score("GATTACA", "GCATGCU"))            # 0.0
print(NormalizedCompressionDistance().distance("aaaa", "aaab")) # 0.3333333333333333
```

All public classes can be imported from the package root, and the per-module
imports (`from strsimpy.levenshtein import Levenshtein`) remain supported.

## Overview

The algorithms fall into several families:

- **Edit distance:** Levenshtein, Damerau-Levenshtein, Optimal String Alignment,
  MLIPNS, Strcmp95
- **Normalized similarity:** Normalized Levenshtein, Jaro-Winkler, Metric LCS,
  Ratcliff-Obershelp
- **Shingle-based:** N-Gram, Q-Gram, Cosine, Jaccard, Sorensen-Dice, Overlap
  coefficient, Tversky, Tanimoto
- **Token-based:** Bag distance, Monge-Elkan
- **Sequence alignment:** Needleman-Wunsch, Smith-Waterman, Gotoh
- **Compression:** Normalized compression distance (RLE)
- **Experimental:** SIFT4

The docs contain the full comparison table, formulas, complexity and edge-case
behavior:

| Topic | Documentation |
|---|---|
| Installation and first steps | [Getting started](https://luozhouyang.com/python-string-similarity/getting-started/) |
| Edit distances | [Edit distance algorithms](https://luozhouyang.com/python-string-similarity/algorithms/edit-distance/) |
| Jaro-Winkler, LCS, Ratcliff-Obershelp | [Sequence similarity](https://luozhouyang.com/python-string-similarity/algorithms/sequence-similarity/) |
| N-Gram, Jaccard, Tversky, Tanimoto, ... | [Shingle-based algorithms](https://luozhouyang.com/python-string-similarity/algorithms/shingle-based/) |
| Bag, Monge-Elkan | [Token-based algorithms](https://luozhouyang.com/python-string-similarity/algorithms/token-based/) |
| Needleman-Wunsch, Smith-Waterman, Gotoh | [Sequence alignment](https://luozhouyang.com/python-string-similarity/algorithms/alignment/) |
| Normalized compression distance | [Compression](https://luozhouyang.com/python-string-similarity/algorithms/compression/) |
| Choosing an algorithm | [Selection guide](https://luozhouyang.com/python-string-similarity/guides/choosing-an-algorithm/) |
| Semantics and known divergences | [Compatibility guide](https://luozhouyang.com/python-string-similarity/guides/compatibility/) |
| Full class and method reference | [API reference](https://luozhouyang.com/python-string-similarity/reference/api/) |

### Important semantics

- Identical strings return the float `0.0` for historical edit-distance
  classes such as `Levenshtein`, and `1.0` for similarity classes.
- Shingle-based metrics normalize whitespace before shingling.
- `Tversky` uses shingle **sets** and is asymmetric when `alpha != beta`.
- `Tanimoto` is the standard set measure (equivalent to Jaccard), not
  TextDistance's `log2` variant.
- `RatcliffObershelp` follows `difflib` tie-breaking and can be asymmetric on
  repeated patterns.
- Alignment classes expose raw `score()` and `alignment()` values; they are not
  distance/similarity classes.
- `NormalizedCompressionDistance` ships only an RLE compressor; values are
  compressor-dependent and identical strings need not score 0.

See the [compatibility guide](https://luozhouyang.com/python-string-similarity/guides/compatibility/)
for the complete list.

## Implementation

The project is a Rust workspace with a thin Python packaging layer:

```text
crates/strsimpy-core/   Pure Rust implementations of every algorithm
crates/strsimpy-py/     PyO3 bindings (the strsimpy._strsimpy extension module)
python/strsimpy/        Python package, base classes and per-module compatibility shims
tests/                  Python integration tests
```

All algorithms operate on Unicode scalar values (code points), matching
Python's `len(str)` and indexing semantics. The Rust core has its own unit tests
and is usable as a normal Rust library.

## Development

Prerequisites: Python 3.10+, Rust 1.85+ and a C compiler.
[maturin](https://www.maturin.rs/) drives the build.

```bash
# Build and install the extension in editable mode
pip install -e .

# Rust checks
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Python checks
pytest
black --check python tests
ruff check --select RUF022 python tests
```

CI runs the Rust checks and the Python test suite on Python 3.10-3.13. The
release workflow builds abi3 wheels for Linux, macOS and Windows and publishes
them to PyPI together with the source distribution. Documentation is maintained
in the unified `luozhouyang.com` repository.

## Changelog

### 0.5.2

- Fixed `SIFT4` returning the `maxdistance` cutoff for equal or nearly equal
  strings when a cutoff was set (#50, #52).
- `SIFT4Options` now rejects negative `maxdistance` values with `ValueError`.
  The cutoff is documented as an early-exit hint, not an upper bound.

### 0.5.1

- Fixed `Gotoh` to allow a gap to follow a gap in the other string, matching
  the optimal alignment score (#49).

### 0.5.0

- Added token/set metrics: `Tversky`, `Tanimoto`, `Bag` and `MongeElkan`.
- Added edit-based metrics: `MLIPNS` and `StrCmp95`.
- Added `RatcliffObershelp` with difflib-compatible tie-breaking.
- Added sequence alignment scores: `NeedlemanWunsch`, `SmithWaterman` and
  `Gotoh` (score + alignment path).
- Added `NormalizedCompressionDistance` with an RLE compressor.
- Documented semantics, limitations and divergences from TextDistance.

See the [documentation changelog](https://luozhouyang.com/python-string-similarity/reference/changelog/)
and [GitHub Releases](https://github.com/luozhouyang/python-string-similarity/releases)
for earlier versions.

## Users

- [StringSimilarity.NET](https://github.com/feature23/StringSimilarity.NET) — a
  .NET port of java-string-similarity

Using this library in your project and want to be mentioned here? Drop us a
line!

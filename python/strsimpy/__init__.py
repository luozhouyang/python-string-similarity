"""Rust-backed string similarity and distance measures.

The public API is unchanged: every class can be imported from the package
root, and the historical per-module imports (for example
``from strsimpy.levenshtein import Levenshtein``) continue to work.
"""

from importlib.metadata import PackageNotFoundError, version as _package_version

from ._base import (
    MetricStringDistance,
    NormalizedStringDistance,
    NormalizedStringSimilarity,
    ShingleBased,
    StringDistance,
    StringSimilarity,
)
from ._strsimpy import (
    SIFT4,
    SIFT4Options,
    Bag,
    Cosine,
    Damerau,
    Gotoh,
    Jaccard,
    JaroWinkler,
    Levenshtein,
    LongestCommonSubsequence,
    MLIPNS,
    MetricLCS,
    MongeElkan,
    NGram,
    NeedlemanWunsch,
    NormalizedCompressionDistance,
    NormalizedLevenshtein,
    OptimalStringAlignment,
    OverlapCoefficient,
    QGram,
    RatcliffObershelp,
    SmithWaterman,
    SorensenDice,
    StrCmp95,
    Tanimoto,
    Tversky,
    WeightedLevenshtein,
    shingle_profile,
)

try:
    __version__ = _package_version("strsimpy")
except PackageNotFoundError:  # pragma: no cover - only when not installed
    __version__ = "0.5.0"

__all__ = [
    "MLIPNS",
    "SIFT4",
    "Bag",
    "Cosine",
    "Damerau",
    "Gotoh",
    "Jaccard",
    "JaroWinkler",
    "Levenshtein",
    "LongestCommonSubsequence",
    "MetricLCS",
    "MetricStringDistance",
    "MongeElkan",
    "NGram",
    "NeedlemanWunsch",
    "NormalizedCompressionDistance",
    "NormalizedLevenshtein",
    "NormalizedStringDistance",
    "NormalizedStringSimilarity",
    "OptimalStringAlignment",
    "OverlapCoefficient",
    "QGram",
    "RatcliffObershelp",
    "SIFT4Options",
    "ShingleBased",
    "SmithWaterman",
    "SorensenDice",
    "StrCmp95",
    "StringDistance",
    "StringSimilarity",
    "Tanimoto",
    "Tversky",
    "WeightedLevenshtein",
    "shingle_profile",
]

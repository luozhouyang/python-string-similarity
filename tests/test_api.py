import unittest

import strsimpy
from strsimpy import (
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
    MetricStringDistance,
    MongeElkan,
    NGram,
    NeedlemanWunsch,
    NormalizedCompressionDistance,
    NormalizedLevenshtein,
    NormalizedStringDistance,
    NormalizedStringSimilarity,
    OptimalStringAlignment,
    OverlapCoefficient,
    QGram,
    RatcliffObershelp,
    ShingleBased,
    SmithWaterman,
    SorensenDice,
    StrCmp95,
    StringDistance,
    StringSimilarity,
    Tanimoto,
    Tversky,
    WeightedLevenshtein,
    shingle_profile,
)


class TestPublicApi(unittest.TestCase):

    def test_root_exports_every_public_class(self):
        for name in (
            "Bag",
            "Cosine",
            "Damerau",
            "Gotoh",
            "Jaccard",
            "JaroWinkler",
            "Levenshtein",
            "LongestCommonSubsequence",
            "MLIPNS",
            "MetricLCS",
            "MongeElkan",
            "NGram",
            "NeedlemanWunsch",
            "NormalizedCompressionDistance",
            "NormalizedLevenshtein",
            "OptimalStringAlignment",
            "OverlapCoefficient",
            "QGram",
            "RatcliffObershelp",
            "SIFT4",
            "SIFT4Options",
            "SmithWaterman",
            "SorensenDice",
            "StrCmp95",
            "Tanimoto",
            "Tversky",
            "WeightedLevenshtein",
        ):
            self.assertTrue(hasattr(strsimpy, name), name)
            self.assertIn(name, strsimpy.__all__)

    def test_per_module_imports_still_work(self):
        from strsimpy.cosine import Cosine as ModuleCosine
        from strsimpy.damerau import Damerau as ModuleDamerau
        from strsimpy.jaccard import Jaccard as ModuleJaccard
        from strsimpy.jaro_winkler import JaroWinkler as ModuleJaroWinkler
        from strsimpy.levenshtein import Levenshtein as ModuleLevenshtein
        from strsimpy.longest_common_subsequence import (
            LongestCommonSubsequence as ModuleLCS,
        )
        from strsimpy.metric_lcs import MetricLCS as ModuleMetricLCS
        from strsimpy.ngram import NGram as ModuleNGram
        from strsimpy.normalized_levenshtein import (
            NormalizedLevenshtein as ModuleNormalizedLevenshtein,
        )
        from strsimpy.optimal_string_alignment import (
            OptimalStringAlignment as ModuleOSA,
        )
        from strsimpy.overlap_coefficient import (
            OverlapCoefficient as ModuleOverlapCoefficient,
        )
        from strsimpy.qgram import QGram as ModuleQGram
        from strsimpy.shingle_based import ShingleBased as ModuleShingleBased
        from strsimpy.sift4 import SIFT4 as ModuleSIFT4
        from strsimpy.sift4 import SIFT4Options as ModuleSIFT4Options
        from strsimpy.sorensen_dice import SorensenDice as ModuleSorensenDice
        from strsimpy.string_distance import (
            MetricStringDistance as ModuleMetricStringDistance,
        )
        from strsimpy.string_distance import (
            NormalizedStringDistance as ModuleNormalizedStringDistance,
        )
        from strsimpy.string_distance import StringDistance as ModuleStringDistance
        from strsimpy.string_similarity import (
            NormalizedStringSimilarity as ModuleNormalizedStringSimilarity,
        )
        from strsimpy.string_similarity import (
            StringSimilarity as ModuleStringSimilarity,
        )
        from strsimpy.weighted_levenshtein import (
            WeightedLevenshtein as ModuleWeightedLevenshtein,
        )
        from strsimpy.bag import Bag as ModuleBag
        from strsimpy.gotoh import Gotoh as ModuleGotoh
        from strsimpy.mlipns import MLIPNS as ModuleMLIPNS
        from strsimpy.monge_elkan import MongeElkan as ModuleMongeElkan
        from strsimpy.needleman_wunsch import (
            NeedlemanWunsch as ModuleNeedlemanWunsch,
        )
        from strsimpy.normalized_compression_distance import (
            NormalizedCompressionDistance as ModuleNCD,
        )
        from strsimpy.ratcliff_obershelp import (
            RatcliffObershelp as ModuleRatcliffObershelp,
        )
        from strsimpy.smith_waterman import SmithWaterman as ModuleSmithWaterman
        from strsimpy.strcmp95 import StrCmp95 as ModuleStrcmp95
        from strsimpy.tanimoto import Tanimoto as ModuleTanimoto
        from strsimpy.tversky import Tversky as ModuleTversky

        self.assertIs(ModuleBag, Bag)
        self.assertIs(ModuleGotoh, Gotoh)
        self.assertIs(ModuleMLIPNS, MLIPNS)
        self.assertIs(ModuleMongeElkan, MongeElkan)
        self.assertIs(ModuleNeedlemanWunsch, NeedlemanWunsch)
        self.assertIs(ModuleNCD, NormalizedCompressionDistance)
        self.assertIs(ModuleRatcliffObershelp, RatcliffObershelp)
        self.assertIs(ModuleSmithWaterman, SmithWaterman)
        self.assertIs(ModuleStrcmp95, StrCmp95)
        self.assertIs(ModuleTanimoto, Tanimoto)
        self.assertIs(ModuleTversky, Tversky)

        self.assertIs(ModuleCosine, Cosine)
        self.assertIs(ModuleDamerau, Damerau)
        self.assertIs(ModuleJaccard, Jaccard)
        self.assertIs(ModuleJaroWinkler, JaroWinkler)
        self.assertIs(ModuleLevenshtein, Levenshtein)
        self.assertIs(ModuleLCS, LongestCommonSubsequence)
        self.assertIs(ModuleMetricLCS, MetricLCS)
        self.assertIs(ModuleNGram, NGram)
        self.assertIs(ModuleNormalizedLevenshtein, NormalizedLevenshtein)
        self.assertIs(ModuleOSA, OptimalStringAlignment)
        self.assertIs(ModuleOverlapCoefficient, OverlapCoefficient)
        self.assertIs(ModuleQGram, QGram)
        self.assertIs(ModuleShingleBased, ShingleBased)
        self.assertIs(ModuleSIFT4, SIFT4)
        self.assertIs(ModuleSIFT4Options, SIFT4Options)
        self.assertIs(ModuleSorensenDice, SorensenDice)
        self.assertIs(ModuleMetricStringDistance, MetricStringDistance)
        self.assertIs(ModuleNormalizedStringDistance, NormalizedStringDistance)
        self.assertIs(ModuleStringDistance, StringDistance)
        self.assertIs(ModuleNormalizedStringSimilarity, NormalizedStringSimilarity)
        self.assertIs(ModuleStringSimilarity, StringSimilarity)
        self.assertIs(ModuleWeightedLevenshtein, WeightedLevenshtein)

    def test_isinstance_relationships(self):
        self.assertIsInstance(Levenshtein(), StringDistance)
        self.assertIsInstance(Levenshtein(), MetricStringDistance)
        self.assertIsInstance(Damerau(), MetricStringDistance)
        self.assertIsInstance(OptimalStringAlignment(), StringDistance)
        self.assertNotIsInstance(OptimalStringAlignment(), MetricStringDistance)
        self.assertIsInstance(NormalizedLevenshtein(), NormalizedStringDistance)
        self.assertIsInstance(NormalizedLevenshtein(), NormalizedStringSimilarity)
        self.assertIsInstance(JaroWinkler(), NormalizedStringSimilarity)
        self.assertIsInstance(NGram(2), NormalizedStringDistance)
        self.assertIsInstance(LongestCommonSubsequence(), StringDistance)
        self.assertIsInstance(WeightedLevenshtein(), StringDistance)
        self.assertIsInstance(SIFT4Options(), MetricStringDistance)

        jaccard = Jaccard(1)
        self.assertIsInstance(jaccard, ShingleBased)
        self.assertIsInstance(jaccard, MetricStringDistance)
        self.assertIsInstance(jaccard, NormalizedStringDistance)
        self.assertIsInstance(jaccard, NormalizedStringSimilarity)

        for shingle_metric in (
            QGram(1),
            Cosine(1),
            SorensenDice(1),
            OverlapCoefficient(1),
            Tversky(1),
            Tanimoto(1),
        ):
            self.assertIsInstance(shingle_metric, ShingleBased)

        self.assertIsInstance(Tanimoto(1), MetricStringDistance)
        self.assertIsInstance(Bag(), MetricStringDistance)
        self.assertIsInstance(Bag(), StringDistance)
        self.assertNotIsInstance(Bag(), StringSimilarity)
        for normalized_metric in (
            Tversky(1),
            Tanimoto(1),
            MongeElkan(),
            RatcliffObershelp(),
            MLIPNS(),
            StrCmp95(),
        ):
            self.assertIsInstance(normalized_metric, NormalizedStringSimilarity)
            self.assertIsInstance(normalized_metric, NormalizedStringDistance)
            self.assertIsInstance(normalized_metric, StringSimilarity)

        self.assertNotIsInstance(NeedlemanWunsch(), StringDistance)
        self.assertNotIsInstance(SmithWaterman(), StringDistance)
        self.assertNotIsInstance(Gotoh(), StringDistance)
        self.assertNotIsInstance(NormalizedCompressionDistance(), StringDistance)

        self.assertNotIsInstance(SIFT4(), StringDistance)

    def test_base_classes_raise_not_implemented(self):
        with self.assertRaises(NotImplementedError):
            StringDistance().distance("a", "b")
        with self.assertRaises(NotImplementedError):
            NormalizedStringDistance().distance("a", "b")
        with self.assertRaises(NotImplementedError):
            MetricStringDistance().distance("a", "b")
        with self.assertRaises(NotImplementedError):
            StringSimilarity().similarity("a", "b")
        with self.assertRaises(NotImplementedError):
            NormalizedStringSimilarity().similarity("a", "b")

    def test_shingle_based_base_class_can_be_used_directly(self):
        base = ShingleBased(2)
        self.assertEqual(2, base.get_k())
        self.assertEqual({"ab": 1, "bc": 1}, base.get_profile("abc"))
        self.assertEqual({"ab": 1, "bc": 1}, shingle_profile("abc", 2))

    def test_version(self):
        self.assertEqual("0.5.0", strsimpy.__version__)

    def test_integral_distance_return_types(self):
        # The original Python implementation returned an int for non-identical
        # strings and 0.0 for identical strings. Keep that behaviour.
        self.assertIsInstance(Levenshtein().distance("a", "b"), int)
        self.assertIsInstance(Levenshtein().distance("a", "a"), float)
        self.assertIsInstance(Damerau().distance("a", "b"), int)
        self.assertIsInstance(OptimalStringAlignment().distance("a", "b"), int)
        self.assertIsInstance(LongestCommonSubsequence().distance("ab", "ac"), int)
        self.assertIsInstance(LongestCommonSubsequence().distance("a", "a"), float)
        self.assertIsInstance(QGram(2).distance("ab", "ac"), int)
        self.assertIsInstance(QGram(2).distance("ab", "ab"), float)
        self.assertIsInstance(SIFT4().distance("hello", "hallo"), int)
        self.assertIsInstance(Bag().distance("ab", "ac"), int)

    def test_public_attributes(self):
        ngram = NGram(2)
        self.assertEqual(2, ngram.n)
        ngram.n = 3
        self.assertEqual(3, ngram.n)
        with self.assertRaises(ValueError):
            ngram.n = 0

        self.assertEqual(2, Cosine(2).get_k())
        self.assertEqual(2, Cosine(2).k)

        jaro_winkler = JaroWinkler()
        self.assertEqual(0.7, jaro_winkler.get_threshold())
        self.assertEqual(0.7, jaro_winkler.threshold)
        self.assertEqual(3, jaro_winkler.three)
        self.assertEqual(0.1, jaro_winkler.jw_coef)

        self.assertEqual(1, NormalizedLevenshtein().levenshtein.distance("a", "b"))
        self.assertEqual(2, MetricLCS().lcs.length("AGCAT", "GAC"))

        options = SIFT4Options({"maxdistance": 3})
        self.assertEqual(3, options.options["maxdistance"])
        self.assertTrue(callable(options.options["tokenizer"]))

        tversky = Tversky(2, 0.5, 2.0)
        self.assertEqual(2, tversky.get_k())
        self.assertEqual(2, tversky.k)
        self.assertEqual(0.5, tversky.alpha)
        self.assertEqual(2.0, tversky.beta)
        self.assertEqual({"AB": 1, "BC": 1}, tversky.get_profile("ABC"))

        tanimoto = Tanimoto(2)
        self.assertEqual(2, tanimoto.get_k())
        self.assertEqual(2, tanimoto.k)

        monge_elkan = MongeElkan(symmetric=True, inner="normalized_levenshtein")
        self.assertTrue(monge_elkan.symmetric)
        self.assertEqual("normalized_levenshtein", monge_elkan.inner)

        mlipns = MLIPNS(0.5, 3)
        self.assertEqual(0.5, mlipns.threshold)
        self.assertEqual(3, mlipns.max_mismatches)

        self.assertFalse(StrCmp95().long_strings)
        self.assertTrue(StrCmp95(long_strings=True).long_strings)

        needleman_wunsch = NeedlemanWunsch(2.0, -1.0, 3.0)
        self.assertEqual(2.0, needleman_wunsch.match_score)
        self.assertEqual(-1.0, needleman_wunsch.mismatch_score)
        self.assertEqual(3.0, needleman_wunsch.gap_cost)

        gotoh = Gotoh(2.0, -1.0, 3.0, 0.25)
        self.assertEqual(2.0, gotoh.match_score)
        self.assertEqual(-1.0, gotoh.mismatch_score)
        self.assertEqual(3.0, gotoh.gap_open)
        self.assertEqual(0.25, gotoh.gap_extend)

        self.assertEqual("rle", NormalizedCompressionDistance().compressor)

    def test_native_module_path(self):
        self.assertEqual("strsimpy.levenshtein", Levenshtein.__module__)
        self.assertEqual("strsimpy.jaro_winkler", JaroWinkler.__module__)
        self.assertEqual("strsimpy.sift4", SIFT4Options.__module__)
        self.assertEqual("strsimpy.sift4", SIFT4.__module__)
        self.assertEqual(
            "strsimpy.weighted_levenshtein", WeightedLevenshtein.__module__
        )
        self.assertEqual("strsimpy.string_distance", StringDistance.__module__)
        self.assertEqual("strsimpy.string_similarity", StringSimilarity.__module__)
        self.assertEqual("strsimpy.shingle_based", ShingleBased.__module__)
        self.assertEqual("strsimpy.tversky", Tversky.__module__)
        self.assertEqual("strsimpy.tanimoto", Tanimoto.__module__)
        self.assertEqual("strsimpy.bag", Bag.__module__)
        self.assertEqual("strsimpy.monge_elkan", MongeElkan.__module__)
        self.assertEqual("strsimpy.mlipns", MLIPNS.__module__)
        self.assertEqual("strsimpy.strcmp95", StrCmp95.__module__)
        self.assertEqual("strsimpy.ratcliff_obershelp", RatcliffObershelp.__module__)
        self.assertEqual("strsimpy.needleman_wunsch", NeedlemanWunsch.__module__)
        self.assertEqual("strsimpy.smith_waterman", SmithWaterman.__module__)
        self.assertEqual("strsimpy.gotoh", Gotoh.__module__)
        self.assertEqual(
            "strsimpy.normalized_compression_distance",
            NormalizedCompressionDistance.__module__,
        )


if __name__ == "__main__":
    unittest.main()

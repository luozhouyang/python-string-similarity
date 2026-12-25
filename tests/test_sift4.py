import unittest
from functools import partial

from strsimpy.sift4 import SIFT4, SIFT4Options


class SIFT4Test(unittest.TestCase):

    def test_named_token_matcher(self):
        strings = ("hello world", "hallo world")
        named = {"tokenizer": "wordsplit", "tokenmatcher": "sift4tokenmatcher"}
        callable_option = {
            "tokenizer": "wordsplit",
            "tokenmatcher": SIFT4Options.sift4tokenmatcher,
        }
        self.assertEqual(SIFT4().distance(*strings, options=callable_option), 0)
        self.assertEqual(SIFT4().distance(*strings, options=named), 0)
        self.assertEqual(SIFT4().distance("cat dog", "cat pig", options=named), 1)

    def test_unknown_named_token_matcher(self):
        with self.assertRaisesRegex(ValueError, "sift4tokenmatcher"):
            SIFT4Options({"tokenmatcher": "unknown"})

    def testSIFT4(self):
        s = SIFT4()

        results = [
            ("This is the first string", "And this is another string", 5, 11.0),
            (
                "Lorem ipsum dolor sit amet, consectetur adipiscing elit.",
                "Amet Lorm ispum dolor sit amet, consetetur adixxxpiscing elit.",
                10,
                12.0,
            ),
        ]

        for a, b, offset, res in results:
            self.assertEqual(res, s.distance(a, b, maxoffset=offset))

    def test_empty_strings(self):
        s = SIFT4()
        self.assertEqual(0, s.distance("", ""))
        self.assertEqual(3, s.distance("", "abc"))
        self.assertEqual(3, s.distance("abc", ""))

    def test_options_attributes(self):
        options = SIFT4Options()
        self.assertEqual(0, options.maxdistance)
        self.assertTrue(callable(options.tokenizer))
        self.assertTrue(callable(options.tokenmatcher))
        self.assertTrue(callable(options.matchingevaluator))
        self.assertTrue(callable(options.locallengthevaluator))
        self.assertTrue(callable(options.transpositioncostevaluator))
        self.assertTrue(callable(options.transpositionsevaluator))

        options = SIFT4Options({"maxdistance": 10})
        self.assertEqual(10, options.maxdistance)

    def test_options_validation(self):
        with self.assertRaises(ValueError):
            SIFT4Options({"unknown": 1})
        with self.assertRaises(ValueError):
            SIFT4Options({"maxdistance": 1.5})
        with self.assertRaisesRegex(ValueError, "maxdistance"):
            SIFT4Options({"maxdistance": -1})
        with self.assertRaises(ValueError):
            SIFT4Options("not a dict")

    def test_custom_option_callables(self):
        calls = []

        def matching_evaluator(token1, token2):
            calls.append((token1, token2))
            return 1

        options = {"matchingevaluator": matching_evaluator}
        self.assertEqual(0, SIFT4().distance("abc", "abc", options=options))
        self.assertTrue(calls)

        options = {
            "tokenizer": "characterfrequency",
            "locallengthevaluator": "rewardlengthevaluator",
            "transpositioncostevaluator": "longertranspositionsaremorecostly",
            "transpositionsevaluator": lambda lcss, trans: lcss - trans,
        }
        self.assertIsInstance(SIFT4().distance("abc", "abd", options=options), int)

    def test_maxdistance_option(self):
        options = {"maxdistance": 2}
        self.assertLessEqual(SIFT4().distance("abcdef", "uvwxyz", options=options), 2)

    def test_maxdistance_keeps_smaller_distances(self):
        options = {"maxdistance": 5}
        for s1, s2, expected in [
            ("kitten", "kitten", 0),
            ("abcdefghij", "abcdefghiX", 1),
            ("This is a string", "This is a strong", 1),
        ]:
            self.assertEqual(expected, SIFT4().distance(s1, s2))
            self.assertEqual(expected, SIFT4().distance(s1, s2, options=options))
        # Strings that are too different still stop early.
        self.assertEqual(5, SIFT4().distance("abcdefgh", "stuvwxyz", options=options))
        # The cutoff is an early-exit hint, not an upper bound: no mismatch
        # triggers it when one string is a prefix of the other.
        self.assertEqual(
            7, SIFT4().distance("abcdefghij", "abc", options={"maxdistance": 2})
        )

    def test_options_setters(self):
        options = SIFT4Options()
        options.maxdistance = 5
        self.assertEqual(5, options.maxdistance)
        with self.assertRaisesRegex(ValueError, "maxdistance"):
            options.maxdistance = -1
        self.assertEqual(5, options.maxdistance)
        options.tokenizer = list
        self.assertIs(options.tokenizer, list)

    def test_ngram_tokenizer_windows(self):
        self.assertEqual(["ab", "bc", "cd"], SIFT4Options.ngramtokenizer("abcd", 2))
        self.assertEqual(["ab"], SIFT4Options.ngramtokenizer("ab", 2))
        self.assertEqual(
            ["he", "el", "ll", "lo"], SIFT4Options.ngramtokenizer("hello", 2)
        )
        self.assertEqual(["abcd"], SIFT4Options.ngramtokenizer("abcd", 4))
        self.assertEqual([], SIFT4Options.ngramtokenizer("abc", 5))
        self.assertEqual([], SIFT4Options.ngramtokenizer("abc", 0))
        self.assertEqual([], SIFT4Options.ngramtokenizer("", 2))
        # The default n matches NGram's default of 2.
        self.assertEqual(["ab", "bc", "cd"], SIFT4Options.ngramtokenizer("abcd"))

    def test_named_ngram_tokenizer(self):
        strings = ("abcd", "abXY")
        options = {"tokenizer": "ngram"}
        expected = SIFT4().distance(
            *strings,
            options={"tokenizer": partial(SIFT4Options.ngramtokenizer, n=2)},
        )
        self.assertEqual(2, expected)
        self.assertEqual(expected, SIFT4().distance(*strings, options=options))
        self.assertIsInstance(
            SIFT4().distance("alpha beta", "alpha gamma", options=options), int
        )

    def test_static_helpers(self):
        self.assertEqual(
            ["he", "el", "ll", "lo"], SIFT4Options.ngramtokenizer("hello", 2)
        )
        self.assertEqual(
            ["hello", "world"],
            SIFT4Options.wordsplittokenizer("  hello\tworld\n"),
        )
        expected_counts = [0] * 26
        expected_counts[0] = 2  # a, A
        expected_counts[1] = 1  # b
        expected_counts[2] = 1  # c
        self.assertEqual(
            expected_counts,
            SIFT4Options.characterfrequencytokenizer("abcA"),
        )
        self.assertAlmostEqual(5.0 / 3.0, SIFT4Options.rewardlengthevaluator(2.0))
        self.assertAlmostEqual(8.0, SIFT4Options.rewardlengthevaluator2(4.0))
        self.assertAlmostEqual(
            2.0, SIFT4Options.longertranspositionsaremorecostly(0, 9)
        )
        self.assertAlmostEqual(
            1.0, SIFT4Options.sift4matchingevaluator("hello", "hello")
        )
        self.assertTrue(SIFT4Options.sift4tokenmatcher("hello", "hallo"))
        self.assertFalse(SIFT4Options.sift4tokenmatcher("cat", "dog"))


if __name__ == "__main__":
    unittest.main()

import difflib
import itertools
import random
import unittest

from strsimpy.ratcliff_obershelp import RatcliffObershelp


class TestRatcliffObershelp(unittest.TestCase):

    def test_known_values(self):
        similarity = RatcliffObershelp().similarity
        self.assertEqual(0.75, similarity("abcd", "bcde"))
        self.assertEqual(0.75, similarity("abab", "baba"))
        self.assertAlmostEqual(
            0.6, similarity("GESTALT PATTERN MATCHING", "GESTALT PRACTICE")
        )
        self.assertAlmostEqual(2.0 / 3.0, similarity("abcabc", "abc"))

    def test_empty_and_identical(self):
        similarity = RatcliffObershelp().similarity
        self.assertEqual(1.0, similarity("", ""))
        self.assertEqual(0.0, similarity("", "abc"))
        self.assertEqual(0.0, similarity("abc", ""))
        self.assertEqual(1.0, similarity("上海", "上海"))

    def test_difflib_tie_breaking_can_be_asymmetric(self):
        similarity = RatcliffObershelp().similarity
        self.assertAlmostEqual(1.0 / 3.0, similarity("bcd", "aadcbbddd"))
        self.assertAlmostEqual(1.0 / 6.0, similarity("aadcbbddd", "bcd"))

    def test_whitespace_is_not_normalized(self):
        self.assertAlmostEqual(0.8, RatcliffObershelp().similarity("a b", "ab"))

    def test_matches_difflib_exhaustively(self):
        strings = [
            "".join(chars)
            for n in range(4)
            for chars in itertools.product("ab", repeat=n)
        ]
        for left, right in itertools.product(strings, repeat=2):
            expected = difflib.SequenceMatcher(
                None, left, right, autojunk=False
            ).ratio()
            self.assertAlmostEqual(
                expected,
                RatcliffObershelp().similarity(left, right),
                places=12,
                msg=(left, right),
            )

    def test_matches_difflib_on_long_strings(self):
        generator = random.Random(7)
        for _ in range(5):
            left = "".join(generator.choice("abcd") for _ in range(220))
            right = "".join(generator.choice("abcd") for _ in range(210))
            expected = difflib.SequenceMatcher(
                None, left, right, autojunk=False
            ).ratio()
            self.assertAlmostEqual(
                expected, RatcliffObershelp().similarity(left, right), places=12
            )

    def test_long_repetitive_input_does_not_overflow(self):
        self.assertAlmostEqual(
            0.9994997498749375,
            RatcliffObershelp().similarity("a" * 1000, "a" * 999),
            delta=1e-12,
        )

    def test_distance_complements_similarity(self):
        calculator = RatcliffObershelp()
        self.assertAlmostEqual(
            1.0 - calculator.similarity("abcd", "bcde"),
            calculator.distance("abcd", "bcde"),
        )


if __name__ == "__main__":
    unittest.main()

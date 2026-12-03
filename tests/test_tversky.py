import unittest

from strsimpy.jaccard import Jaccard
from strsimpy.tversky import Tversky


class TestTversky(unittest.TestCase):

    def test_known_values(self):
        self.assertAlmostEqual(0.5, Tversky(1, 1.0, 1.0).similarity("abc", "bcd"))
        self.assertAlmostEqual(2.0 / 3.0, Tversky(1, 0.5, 0.5).similarity("abc", "bcd"))
        self.assertAlmostEqual(
            1.0 / 7.0, Tversky(2, 1.0, 1.0).similarity("night", "nacht")
        )

    def test_jaccard_is_the_symmetric_default(self):
        tversky = Tversky(2, 1.0, 1.0)
        jaccard = Jaccard(2)
        for left, right in (
            ("night", "nacht"),
            ("abc", "abd"),
            ("", ""),
            ("a", "b"),
            ("上海", "上海市"),
        ):
            with self.subTest(left=left, right=right):
                self.assertAlmostEqual(
                    jaccard.similarity(left, right),
                    tversky.similarity(left, right),
                )
                self.assertAlmostEqual(
                    jaccard.distance(left, right),
                    tversky.distance(left, right),
                )

    def test_asymmetry_when_alpha_and_beta_differ(self):
        tversky = Tversky(1, 1.0, 0.0)
        self.assertAlmostEqual(2.0 / 3.0, tversky.similarity("abc", "ab"))
        self.assertEqual(1.0, tversky.similarity("ab", "abc"))

    def test_set_semantics_ignore_shingle_counts(self):
        # TextDistance treats shingles as a multiset and returns 2/3 here.
        self.assertEqual(1.0, Tversky(2, 1.0, 1.0).similarity("aaa", "aa"))

    def test_whitespace_is_normalized(self):
        self.assertEqual(1.0, Tversky(3, 1.0, 1.0).similarity("a b", "a  b"))

    def test_empty_profiles(self):
        tversky = Tversky(3, 1.0, 1.0)
        self.assertEqual(1.0, tversky.similarity("", ""))
        self.assertEqual(0.0, tversky.similarity("a", "b"))
        self.assertEqual(1.0, tversky.distance("a", "b"))
        self.assertEqual(0.0, tversky.similarity("", "abc"))

    def test_constructor_and_profile(self):
        tversky = Tversky(2, 0.5, 2.0)
        self.assertEqual(2, tversky.get_k())
        self.assertEqual(2, tversky.k)
        self.assertEqual(0.5, tversky.alpha)
        self.assertEqual(2.0, tversky.beta)
        self.assertEqual({"AB": 1, "BC": 1}, tversky.get_profile("ABC"))

    def test_invalid_parameters(self):
        for alpha, beta in ((-1.0, 1.0), (1.0, -1.0), (0.0, 0.0)):
            with self.subTest(alpha=alpha, beta=beta):
                with self.assertRaises(ValueError):
                    Tversky(3, alpha, beta)


if __name__ == "__main__":
    unittest.main()

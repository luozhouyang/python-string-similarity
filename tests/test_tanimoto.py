import unittest

from strsimpy.jaccard import Jaccard
from strsimpy.tanimoto import Tanimoto


class TestTanimoto(unittest.TestCase):

    def test_matches_jaccard_on_shingle_sets(self):
        for k in (1, 2, 3):
            tanimoto = Tanimoto(k)
            jaccard = Jaccard(k)
            for left, right in (
                ("night", "nacht"),
                ("abc", "abd"),
                ("", ""),
                ("a", "b"),
                ("上海", "上海市"),
                ("aaa", "aa"),
            ):
                with self.subTest(k=k, left=left, right=right):
                    self.assertAlmostEqual(
                        jaccard.similarity(left, right),
                        tanimoto.similarity(left, right),
                    )
                    self.assertAlmostEqual(
                        jaccard.distance(left, right),
                        tanimoto.distance(left, right),
                    )

    def test_known_values(self):
        tanimoto = Tanimoto(2)
        self.assertAlmostEqual(1.0 / 7.0, tanimoto.similarity("night", "nacht"))
        self.assertAlmostEqual(6.0 / 7.0, tanimoto.distance("night", "nacht"))

    def test_default_k_and_profile(self):
        tanimoto = Tanimoto()
        self.assertEqual(3, tanimoto.get_k())
        self.assertEqual(3, tanimoto.k)
        self.assertEqual({"AB": 1, "BC": 1}, Tanimoto(2).get_profile("ABC"))

    def test_empty_and_identical(self):
        tanimoto = Tanimoto(3)
        self.assertEqual(1.0, tanimoto.similarity("", ""))
        self.assertEqual(0.0, tanimoto.similarity("", "abc"))
        self.assertEqual(1.0, tanimoto.distance("", "abc"))
        self.assertEqual(1.0, tanimoto.similarity("Shanghai", "Shanghai"))


if __name__ == "__main__":
    unittest.main()

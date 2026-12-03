import unittest

from strsimpy.monge_elkan import MongeElkan


class TestMongeElkan(unittest.TestCase):

    def test_single_token_values(self):
        monge_elkan = MongeElkan()
        self.assertAlmostEqual(
            0.805, monge_elkan.similarity("Niall", "Neal"), delta=1e-12
        )
        self.assertAlmostEqual(
            0.7866666666666667,
            monge_elkan.similarity("Niall", "Nigel"),
            delta=1e-12,
        )

    def test_multi_token_uses_standard_formula(self):
        # TextDistance divides by |A|^2 for more than one token and returns
        # 0.25 / 0.5 for these cases; the standard formula gives the values
        # asserted here.
        monge_elkan = MongeElkan()
        self.assertEqual(0.5, monge_elkan.similarity("a b", "b c"))
        self.assertEqual(1.0, monge_elkan.similarity("new york", "york new"))

    def test_symmetric_mode(self):
        monge_elkan = MongeElkan(symmetric=True, inner="jaro_winkler")
        self.assertAlmostEqual(0.75, monge_elkan.similarity("a b", "a"))

    def test_inner_similarity_option(self):
        monge_elkan = MongeElkan(inner="normalized_levenshtein")
        self.assertAlmostEqual(0.6, monge_elkan.similarity("Niall", "Neal"))
        self.assertEqual("normalized_levenshtein", monge_elkan.inner)
        self.assertFalse(monge_elkan.symmetric)

    def test_empty_and_whitespace(self):
        monge_elkan = MongeElkan()
        self.assertEqual(1.0, monge_elkan.similarity("", ""))
        self.assertEqual(1.0, monge_elkan.similarity("   ", "\t\n"))
        self.assertEqual(0.0, monge_elkan.similarity("a", ""))
        self.assertEqual(0.0, monge_elkan.similarity("", "a"))
        self.assertEqual(0.0, monge_elkan.similarity("   ", "a"))

    def test_distance_complements_similarity(self):
        monge_elkan = MongeElkan()
        self.assertAlmostEqual(
            1.0 - monge_elkan.similarity("a b", "b c"),
            monge_elkan.distance("a b", "b c"),
        )

    def test_invalid_inner(self):
        with self.assertRaises(ValueError):
            MongeElkan(inner="unknown")


if __name__ == "__main__":
    unittest.main()

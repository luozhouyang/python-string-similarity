import unittest

from strsimpy.mlipns import MLIPNS


class TestMLIPNS(unittest.TestCase):

    def test_reference_values(self):
        mlipns = MLIPNS()
        cases = [
            ("", "", 1),
            ("a", "", 0),
            ("", "a", 0),
            ("a", "a", 1),
            ("ab", "a", 1),
            ("abc", "abc", 1),
            ("abc", "abcde", 1),
            ("abcg", "abcdeg", 1),
            ("abcg", "abcdefg", 0),
            ("Tomato", "Tamato", 1),
            ("ato", "Tam", 1),
        ]
        for left, right, expected in cases:
            with self.subTest(left=left, right=right):
                self.assertEqual(expected, mlipns.similarity(left, right))
                self.assertEqual(1 - expected, mlipns.distance(left, right))

    def test_short_strings_are_permissive(self):
        # MLIPNS is a product-name matching heuristic, not a general metric.
        mlipns = MLIPNS()
        self.assertEqual(1, mlipns.similarity("ab", "cd"))
        self.assertEqual(1, mlipns.similarity("上海", "北京"))
        self.assertEqual(0, mlipns.similarity("abcd", "wxyz"))

    def test_threshold_and_max_mismatches(self):
        self.assertEqual(
            1, MLIPNS(threshold=0.5, max_mismatches=2).similarity("abcg", "abcdefg")
        )
        self.assertEqual(
            0, MLIPNS(threshold=0.0, max_mismatches=2).similarity("abcg", "abcdefg")
        )
        self.assertEqual(
            0, MLIPNS(threshold=0.0, max_mismatches=2).similarity("abcg", "abcdeg")
        )

    def test_symmetry(self):
        mlipns = MLIPNS()
        for left, right in (("Tomato", "Tamato"), ("ab", "cd"), ("abcdef", "abcxyz")):
            with self.subTest(left=left, right=right):
                self.assertEqual(
                    mlipns.similarity(left, right), mlipns.similarity(right, left)
                )

    def test_constructor_options(self):
        mlipns = MLIPNS(0.5, 3)
        self.assertEqual(0.5, mlipns.threshold)
        self.assertEqual(3, mlipns.max_mismatches)

    def test_invalid_threshold(self):
        for threshold in (-0.1, 1.1):
            with self.subTest(threshold=threshold):
                with self.assertRaises(ValueError):
                    MLIPNS(threshold=threshold)


if __name__ == "__main__":
    unittest.main()

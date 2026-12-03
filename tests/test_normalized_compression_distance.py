import unittest

from strsimpy.normalized_compression_distance import NormalizedCompressionDistance


class TestNormalizedCompressionDistance(unittest.TestCase):

    def test_rle_reference_values(self):
        calculator = NormalizedCompressionDistance()
        cases = [
            ("abc", "abc", 1.0),
            ("aaa", "aaa", 0.0),
            ("aaaa", "aaab", 1.0 / 3.0),
            ("a" * 100, "a" * 99 + "b", 0.25),
            ("", "abc", 1.0),
            ("abc", "", 1.0),
            ("", "", 0.0),
        ]
        for left, right, expected in cases:
            with self.subTest(left=left, right=right):
                self.assertAlmostEqual(
                    expected, calculator.distance(left, right), delta=1e-12
                )

    def test_identical_strings_are_not_always_zero(self):
        # RLE cannot exploit the repetition in "abcabc", so NCD("abc", "abc")
        # is 1.0. Do not add an equality shortcut to the implementation.
        calculator = NormalizedCompressionDistance()
        self.assertEqual(1.0, calculator.distance("abc", "abc"))
        self.assertEqual(0.0, calculator.distance("aaa", "aaa"))

    def test_symmetry(self):
        calculator = NormalizedCompressionDistance()
        for left, right in (
            ("abc", "abd"),
            ("hello world", "hello there"),
            ("aaaa", "aaab"),
            ("", "abc"),
            ("上海", "上每"),
        ):
            with self.subTest(left=left, right=right):
                self.assertEqual(
                    calculator.distance(left, right),
                    calculator.distance(right, left),
                )

    def test_unicode(self):
        calculator = NormalizedCompressionDistance()
        self.assertEqual(1.0, calculator.distance("上海", "上海"))
        self.assertEqual(1.0, calculator.distance("上海", "上每"))

    def test_compressor_option(self):
        calculator = NormalizedCompressionDistance(compressor="rle")
        self.assertEqual("rle", calculator.compressor)
        with self.assertRaises(ValueError):
            NormalizedCompressionDistance(compressor="zlib")


if __name__ == "__main__":
    unittest.main()

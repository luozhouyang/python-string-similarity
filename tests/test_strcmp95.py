import unittest

from strsimpy.strcmp95 import StrCmp95


class TestStrcmp95(unittest.TestCase):

    def test_reference_values(self):
        strcmp95 = StrCmp95()
        cases = [
            ("MARTHA", "MARHTA", 0.9611111111111111),
            ("DWAYNE", "DUANE", 0.873),
            ("DIXON", "DICKSONX", 0.8393333333333334),
            ("TEST", "TEXT", 0.9066666666666666),
        ]
        for left, right, expected in cases:
            with self.subTest(left=left, right=right):
                self.assertAlmostEqual(
                    expected, strcmp95.similarity(left, right), delta=1e-12
                )
                self.assertAlmostEqual(
                    1.0 - expected, strcmp95.distance(left, right), delta=1e-12
                )
                self.assertAlmostEqual(
                    expected, strcmp95.similarity(right, left), delta=1e-12
                )

    def test_inputs_are_stripped_and_uppercased(self):
        self.assertAlmostEqual(
            0.9611111111111111,
            StrCmp95().similarity("  martha  ", "marhta"),
            delta=1e-12,
        )
        self.assertEqual(1.0, StrCmp95().similarity("ß", "SS"))

    def test_confusion_table_partial_credit(self):
        strcmp95 = StrCmp95()
        # Partial credit requires at least one exact match.
        self.assertEqual(0.0, strcmp95.similarity("O", "0"))
        self.assertAlmostEqual(0.79, strcmp95.similarity("A0", "AO"), delta=1e-12)
        # Partial credit is limited to ASCII-range characters.
        self.assertEqual(0.0, strcmp95.similarity("Ä", "A"))

    def test_unicode(self):
        strcmp95 = StrCmp95()
        self.assertEqual(1.0, strcmp95.similarity("上海", "上海"))
        self.assertAlmostEqual(2.0 / 3.0, strcmp95.similarity("上海", "上每"))

    def test_empty_and_short(self):
        strcmp95 = StrCmp95()
        self.assertEqual(1.0, strcmp95.similarity("", ""))
        self.assertEqual(0.0, strcmp95.similarity("", "abc"))
        self.assertAlmostEqual(0.8500000000000001, strcmp95.similarity("a", "ab"))

    def test_long_strings_option(self):
        default = StrCmp95()
        long_strings = StrCmp95(long_strings=True)
        self.assertAlmostEqual(
            0.9708333333333333,
            long_strings.similarity("  martha  ", "marhta"),
            delta=1e-12,
        )
        self.assertAlmostEqual(
            0.9714285714285714,
            long_strings.similarity("abcdefghij", "abcdefghiX"),
            delta=1e-12,
        )
        self.assertAlmostEqual(
            0.96, default.similarity("abcdefghiX", "abcdefghij"), delta=1e-12
        )
        self.assertTrue(long_strings.long_strings)
        self.assertFalse(default.long_strings)


if __name__ == "__main__":
    unittest.main()

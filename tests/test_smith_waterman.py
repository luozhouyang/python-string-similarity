import unittest

from strsimpy.smith_waterman import SmithWaterman


def score_ops(ops, match_score=1.0, mismatch_score=-1.0, gap_cost=1.0):
    total = 0.0
    for op, _source, _target in ops:
        if op == "match":
            total += match_score
        elif op == "substitute":
            total += mismatch_score
        else:
            total -= gap_cost
    return total


class TestSmithWaterman(unittest.TestCase):

    def test_known_scores(self):
        calculator = SmithWaterman()
        self.assertEqual(2.0, calculator.score("GATTACA", "GCATGCU"))
        # The optimal local alignment does not end in the bottom-right cell;
        # returning the last cell (as TextDistance does) would give 1.0.
        self.assertEqual(4.0, calculator.score("AGACTAGTTAC", "CGAGACGT"))
        self.assertEqual(3.0, calculator.score("kitten", "sitting"))

    def test_no_local_match(self):
        calculator = SmithWaterman()
        self.assertEqual(0.0, calculator.score("abc", "xyz"))
        self.assertEqual(0.0, calculator.score("", ""))
        self.assertEqual(0.0, calculator.score("", "abc"))
        self.assertEqual(0.0, calculator.score("abc", ""))
        self.assertEqual([], calculator.alignment("abc", "xyz"))
        self.assertEqual([], calculator.alignment("", "abc"))

    def test_alignment_is_local_and_consistent(self):
        calculator = SmithWaterman()
        for left, right in (
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("上海", "上海市"),
        ):
            with self.subTest(left=left, right=right):
                ops = calculator.alignment(left, right)
                source = "".join(source for _, source, _ in ops)
                target = "".join(target for _, _, target in ops)
                self.assertIn(source, left)
                self.assertIn(target, right)
                self.assertAlmostEqual(calculator.score(left, right), score_ops(ops))
                self.assertGreater(len(ops), 0)

    def test_parameters_are_configurable(self):
        calculator = SmithWaterman(match_score=2.0, mismatch_score=-1.0, gap_cost=1.0)
        self.assertEqual(2.0, calculator.score("a", "a"))
        self.assertEqual(4.0, calculator.score("ab", "ab"))

    def test_invalid_parameters(self):
        with self.assertRaises(ValueError):
            SmithWaterman(gap_cost=-1.0)
        with self.assertRaises(ValueError):
            SmithWaterman(match_score=float("nan"))


if __name__ == "__main__":
    unittest.main()

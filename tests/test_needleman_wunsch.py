import unittest

from strsimpy.needleman_wunsch import NeedlemanWunsch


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


class TestNeedlemanWunsch(unittest.TestCase):

    def test_known_scores(self):
        calculator = NeedlemanWunsch()
        self.assertEqual(0.0, calculator.score("GATTACA", "GCATGCU"))
        self.assertEqual(-1.0, calculator.score("AGACTAGTTAC", "CGAGACGT"))
        self.assertEqual(1.0, calculator.score("kitten", "sitting"))
        self.assertEqual(3.0, calculator.score("abc", "abc"))

    def test_empty_strings(self):
        calculator = NeedlemanWunsch()
        self.assertEqual(0.0, calculator.score("", ""))
        self.assertEqual(-3.0, calculator.score("", "abc"))
        self.assertEqual(-3.0, calculator.score("abc", ""))
        self.assertEqual(
            [("insert", "", "a"), ("insert", "", "b"), ("insert", "", "c")],
            calculator.alignment("", "abc"),
        )
        self.assertEqual(
            [("delete", "a", ""), ("delete", "b", ""), ("delete", "c", "")],
            calculator.alignment("abc", ""),
        )

    def test_alignment_reconstructs_inputs_and_matches_score(self):
        calculator = NeedlemanWunsch()
        for left, right in (
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("上海", "上海市"),
            ("", "abc"),
            ("abc", ""),
            ("abc", "abc"),
        ):
            with self.subTest(left=left, right=right):
                ops = calculator.alignment(left, right)
                self.assertEqual(left, "".join(source for _, source, _ in ops))
                self.assertEqual(right, "".join(target for _, _, target in ops))
                self.assertAlmostEqual(calculator.score(left, right), score_ops(ops))
                for op, source, target in ops:
                    if op == "match":
                        self.assertEqual(source, target)
                        self.assertNotEqual("", source)
                    elif op == "substitute":
                        self.assertNotEqual(source, target)
                        self.assertNotEqual("", source)
                        self.assertNotEqual("", target)
                    elif op == "insert":
                        self.assertEqual("", source)
                        self.assertNotEqual("", target)
                    elif op == "delete":
                        self.assertNotEqual("", source)
                        self.assertEqual("", target)
                    else:
                        self.fail(f"unknown op {op!r}")

    def test_parameters_are_configurable(self):
        calculator = NeedlemanWunsch(match_score=2.0, mismatch_score=-1.0, gap_cost=3.0)
        self.assertEqual(2.0, calculator.match_score)
        self.assertEqual(-1.0, calculator.mismatch_score)
        self.assertEqual(3.0, calculator.gap_cost)
        self.assertEqual(2.0, calculator.score("a", "a"))
        self.assertEqual(-3.0, calculator.score("a", ""))

    def test_invalid_parameters(self):
        with self.assertRaises(ValueError):
            NeedlemanWunsch(gap_cost=-1.0)
        with self.assertRaises(ValueError):
            NeedlemanWunsch(match_score=float("nan"))
        with self.assertRaises(ValueError):
            NeedlemanWunsch(mismatch_score=float("inf"))


if __name__ == "__main__":
    unittest.main()

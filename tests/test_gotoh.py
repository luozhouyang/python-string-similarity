import unittest

from strsimpy.gotoh import Gotoh
from strsimpy.needleman_wunsch import NeedlemanWunsch


def score_ops(ops, match_score=1.0, mismatch_score=-1.0, gap_open=1.0, gap_extend=0.5):
    total = 0.0
    gap_length = 0
    for op, _source, _target in ops:
        if op in {"match", "substitute"}:
            if gap_length:
                total -= gap_open + gap_extend * (gap_length - 1)
                gap_length = 0
            total += match_score if op == "match" else mismatch_score
        else:
            gap_length += 1
    if gap_length:
        total -= gap_open + gap_extend * (gap_length - 1)
    return total


class TestGotoh(unittest.TestCase):

    def test_known_scores(self):
        calculator = Gotoh()
        self.assertEqual(0.0, calculator.score("GATTACA", "GCATGCU"))
        self.assertEqual(1.0, calculator.score("AGACTAGTTAC", "CGAGACGT"))
        self.assertEqual(1.0, calculator.score("kitten", "sitting"))
        self.assertEqual(3.0, calculator.score("abc", "abc"))

    def test_empty_strings(self):
        calculator = Gotoh()
        self.assertEqual(0.0, calculator.score("", ""))
        self.assertEqual(-2.0, calculator.score("", "abc"))
        self.assertEqual(-2.0, calculator.score("abc", ""))
        self.assertEqual(
            [("insert", "", "a"), ("insert", "", "b"), ("insert", "", "c")],
            calculator.alignment("", "abc"),
        )

    def test_affine_gap_cost(self):
        calculator = Gotoh(gap_open=1.0, gap_extend=0.5)
        self.assertEqual(-1.0, calculator.score("a", "aaaa"))
        self.assertEqual(0.0, calculator.score("a", "aa"))
        self.assertEqual(-0.5, calculator.score("a", "aaa"))

    def test_alignment_is_consistent_including_gap_runs(self):
        calculator = Gotoh()
        for left, right in (
            ("GATTACA", "GCATGCU"),
            ("AGACTAGTTAC", "CGAGACGT"),
            ("kitten", "sitting"),
            ("a", "aaaa"),
            ("上海", "上海市"),
            ("", "abc"),
            ("abc", ""),
        ):
            with self.subTest(left=left, right=right):
                ops = calculator.alignment(left, right)
                self.assertEqual(left, "".join(source for _, source, _ in ops))
                self.assertEqual(right, "".join(target for _, _, target in ops))
                self.assertAlmostEqual(
                    calculator.score(left, right), score_ops(ops), delta=1e-12
                )

    def test_zero_extension_is_not_linear_gaps(self):
        # With gap_extend=0 a whole gap run costs gap_open once, while a
        # linear-gap alignment charges gap_cost for every gap character.
        affine = Gotoh(gap_open=1.0, gap_extend=0.0)
        linear = NeedlemanWunsch(gap_cost=1.0)
        self.assertEqual(-1.0, affine.score("", "abc"))
        self.assertEqual(-3.0, linear.score("", "abc"))
        self.assertEqual(0.0, affine.score("a", "aaaa"))
        self.assertEqual(-2.0, linear.score("a", "aaaa"))

    def test_parameters_are_configurable(self):
        calculator = Gotoh(
            match_score=2.0,
            mismatch_score=-1.0,
            gap_open=3.0,
            gap_extend=0.25,
        )
        self.assertEqual(2.0, calculator.match_score)
        self.assertEqual(-1.0, calculator.mismatch_score)
        self.assertEqual(3.0, calculator.gap_open)
        self.assertEqual(0.25, calculator.gap_extend)

    def test_invalid_parameters(self):
        with self.assertRaises(ValueError):
            Gotoh(gap_open=-1.0)
        with self.assertRaises(ValueError):
            Gotoh(gap_extend=-0.5)
        with self.assertRaises(ValueError):
            Gotoh(match_score=float("nan"))


if __name__ == "__main__":
    unittest.main()

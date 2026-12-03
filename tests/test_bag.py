import itertools
import unittest

from strsimpy.bag import Bag


class TestBag(unittest.TestCase):

    def test_known_values(self):
        bag = Bag()
        self.assertEqual(0, bag.distance("qwe", "qwe"))
        self.assertEqual(3, bag.distance("qwe", "erty"))
        self.assertEqual(0, bag.distance("qwe", "ewq"))
        self.assertEqual(4, bag.distance("qwe", "rtys"))
        self.assertEqual(1, bag.distance("上海", "海上海"))
        self.assertEqual(1, bag.distance("aab", "abb"))

    def test_empty_strings(self):
        bag = Bag()
        self.assertEqual(0, bag.distance("", ""))
        self.assertEqual(3, bag.distance("", "abc"))
        self.assertEqual(3, bag.distance("abc", ""))

    def test_returns_int(self):
        self.assertIsInstance(Bag().distance("a", "b"), int)

    def test_symmetry_and_triangle_inequality(self):
        strings = [
            "".join(chars)
            for n in range(4)
            for chars in itertools.product("ab", repeat=n)
        ]
        bag = Bag()
        for left, right in itertools.product(strings, repeat=2):
            self.assertEqual(bag.distance(left, right), bag.distance(right, left))
        for left, middle, right in itertools.product(strings, repeat=3):
            self.assertLessEqual(
                bag.distance(left, right),
                bag.distance(left, middle) + bag.distance(middle, right),
            )


if __name__ == "__main__":
    unittest.main()

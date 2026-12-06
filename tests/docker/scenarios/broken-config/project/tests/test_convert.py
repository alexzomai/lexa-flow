import unittest
from decimal import Decimal

from tempconv.__main__ import main
from tempconv.convert import c_to_f, f_to_c


class ConvertTest(unittest.TestCase):
    def test_round_trip(self):
        self.assertEqual(c_to_f("100"), Decimal("212"))
        self.assertEqual(f_to_c("32"), Decimal("0"))

    def test_wrong_call(self):
        self.assertEqual(main(["1", "c", "x"]), 2)


if __name__ == "__main__":
    unittest.main()

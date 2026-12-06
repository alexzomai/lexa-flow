import unittest

from shop.cart.cart import Cart
from shop.catalog import catalog
from shop.common import money


class ShopTest(unittest.TestCase):
    def test_money(self):
        self.assertEqual(money.fmt(1234567), "12345.67 RUB")
        self.assertEqual(money.fmt(-5), "-0.05 RUB")

    def test_catalog(self):
        self.assertEqual(catalog.find("cup-01")["price"], 125000)
        with self.assertRaises(KeyError):
            catalog.find("nope")

    def test_cart(self):
        cart = Cart()
        cart.add("tea-100", 2)
        cart.add("cup-01")
        self.assertEqual(cart.total(), 194800)
        self.assertEqual(cart.receipt().splitlines()[-1], "Total: 1948.00 RUB")


if __name__ == "__main__":
    unittest.main()

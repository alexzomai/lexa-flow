import unittest

from slugkit import slugify


class SlugifyTest(unittest.TestCase):
    def test_basic(self):
        self.assertEqual(slugify("Hello, World!"), "hello-world")

    def test_edges(self):
        self.assertEqual(slugify("  --A  b--  "), "a-b")
        self.assertEqual(slugify(""), "")


if __name__ == "__main__":
    unittest.main()

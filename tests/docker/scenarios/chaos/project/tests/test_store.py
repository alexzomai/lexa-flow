import unittest

from kvstore.store import Store


class StoreTest(unittest.TestCase):
    def test_set_get_delete(self):
        store = Store()
        store.set("a", 1)
        self.assertEqual(store.get("a"), 1)
        self.assertTrue(store.delete("a"))
        self.assertFalse(store.delete("a"))
        self.assertIsNone(store.get("a"))

    def test_bad_key(self):
        with self.assertRaises(ValueError):
            Store().set("", 1)


if __name__ == "__main__":
    unittest.main()

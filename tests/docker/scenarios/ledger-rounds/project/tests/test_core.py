import unittest

from ledger.core import Ledger, LedgerError


class LedgerTest(unittest.TestCase):
    def test_deposit(self):
        ledger = Ledger()
        ledger.open("alice", "RUB")
        ledger.deposit("alice", 1500)
        self.assertEqual(ledger.balance("alice"), 1500)

    def test_duplicate_account(self):
        ledger = Ledger()
        ledger.open("alice", "RUB")
        with self.assertRaises(LedgerError):
            ledger.open("alice", "USD")


if __name__ == "__main__":
    unittest.main()

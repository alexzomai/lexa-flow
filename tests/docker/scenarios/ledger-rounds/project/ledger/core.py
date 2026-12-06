class LedgerError(Exception):
    pass


class Ledger:
    def __init__(self):
        self.balances = {}

    def open(self, account, currency):
        if account in self.balances:
            raise LedgerError("account exists")
        self.balances[account] = {"currency": currency, "amount": 0}

    def deposit(self, account, amount):
        if amount <= 0:
            raise LedgerError("amount must be positive")
        self.balances[account]["amount"] += amount

    def balance(self, account):
        return self.balances[account]["amount"]

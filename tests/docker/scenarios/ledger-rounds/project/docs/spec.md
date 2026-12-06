# Ledger rules

1. **Accounts** have one currency (`RUB`, `USD`, `JPY`). `JPY` has no minor units; the others have two digits. An unknown account or currency is a `LedgerError`.
2. **Transfer** `transfer(key, src, dst, amount, fee_percent=0)` moves `amount` from `src` to `dst`. Both accounts must have the same currency. `amount` is positive. The fee is `amount * fee_percent / 100`, rounded half to even to a whole minor unit; it is taken from `src` on top of the amount and credited to the account `fees:<currency>`, which is opened on first use. `fee_percent` is an integer or a string like `"1.5"`; never a float.
3. **Available** money is the balance minus the active holds. A transfer or a hold needs `available >= what it takes`, otherwise `LedgerError("insufficient funds")`.
4. **Idempotency.** Every mutating call takes a `key`. Repeating a call with the same key and the same arguments returns the first result and changes nothing. The same key with different arguments is `LedgerError("key reused")`. A call that failed is not remembered: the key may be used again.
5. **Holds.** `hold(key, account, amount)` returns a hold id and reserves the amount. `capture(key, hold_id, dst, amount=None)` transfers the held amount, or a smaller `amount`, to `dst` and releases the rest. `void(key, hold_id)` releases it. A hold is captured or voided once; a second capture or void with another key is `LedgerError("hold is closed")`.
6. **Reversal.** `reverse(key, transfer_key)` undoes a transfer, fee included, as a new entry. A transfer is reversed at most once. Reversing needs the money to be available on the receiving side; otherwise `insufficient funds`.
7. **History.** `history(account)` lists that account's entries in order: `(kind, key, delta, balance_after)`. Failed calls leave no entry. A repeated idempotent call adds none.
8. Money is never created or destroyed: the sum of all balances per currency changes only by deposits.

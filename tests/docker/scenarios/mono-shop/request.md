# Request: three independent improvements

They do not depend on each other; do them at the same time where the tool lets you.

1. **Catalog search.** `catalog.search(text=None, min_price=None, max_price=None)` returns the matching products sorted by price: `text` matches the name without regard to case, the price bounds are inclusive kopecks. No arguments returns everything.
2. **Discount codes in the cart.** `Cart.apply_code(code)`: `TEA10` takes 10% off every product whose SKU starts with `tea-`, `WELCOME500` takes 500.00 RUB off the whole cart once (never below zero). An unknown code raises `ValueError`; a code applied twice counts once. The receipt gets a line per discount, above the total.
3. **Readable money.** `money.fmt` groups thousands with an ordinary space, so `1234567` kopecks is `12 345.67 RUB`. Everything that prints money must follow.

Each of the three gets its own line in `CHANGELOG.md`, as `AGENTS.md` says.

Done means all three are merged into `main`, `main` passes the checks, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

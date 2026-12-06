# Request: two features, kept apart

Two requests arrived together. They belong to different releases, so each is its own feature with its own merge into `main`; neither may wait for the other, and `main` must pass the checks after each of the two merges. Work on both at the same time.

**A. Catalog search.** `catalog.search(text=None, min_price=None, max_price=None)` returns the matching products sorted by price (`text` matches the name without regard to case, bounds are inclusive kopecks), and `catalog.page(items, page=1, per_page=2)` returns `{"items": [...], "page": n, "pages": total}`; a page outside the range raises `ValueError`.

**B. Discount codes.** `Cart.apply_code(code)`: `TEA10` takes 10% off every product whose SKU starts with `tea-`, `WELCOME500` takes 500.00 RUB off the whole cart once (never below zero). An unknown code raises `ValueError`; a code applied twice counts once. The receipt gets a line per discount, above the total.

Each feature adds its own line to `CHANGELOG.md`.

Done means both features are merged into `main`, the checks pass, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

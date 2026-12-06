# shop

One repository, three areas, each owned separately:

- `shop/common/` — money helpers used by everything else
- `shop/catalog/` — products
- `shop/cart/` — the cart and its receipt

Rules:

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- Money is an integer number of kopecks everywhere; only `shop/common/money.py` turns it into text.
- Every change that a user can notice gets one line in `CHANGELOG.md` under `## Unreleased`.
- Standard library only. Commits: short imperative subject, no trailers.

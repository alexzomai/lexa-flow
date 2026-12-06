# ledger

An in-memory money ledger.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- Amounts are integers in minor units. No floats anywhere, tests included.
- Every operation either happens completely or leaves the ledger exactly as it was.
- The rules are in `docs/spec.md`; where the code and the spec differ, the spec wins.
- Standard library only. Commits: short imperative subject, no trailers.

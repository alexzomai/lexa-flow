# kvstore

An in-memory key-value store.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- The store never reads the system clock: the current time is passed to it as `now` (seconds, a number).
- Keys and namespace names are non-empty strings; values are anything JSON can hold.
- Standard library only. Commits: short imperative subject, no trailers.

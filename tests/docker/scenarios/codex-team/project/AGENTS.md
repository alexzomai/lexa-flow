# slugkit

Turns titles into URL slugs.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- Public functions live in `slugkit/core.py`; data tables in `slugkit/tables.py`.
- A slug has only `a-z`, `0-9` and single hyphens, and never starts or ends with a hyphen.
- Standard library only. Commits: short imperative subject, no trailers.

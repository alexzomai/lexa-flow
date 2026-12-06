# textstats

Counts things in plain text.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- One function per statistic in `textstats/stats.py`, each with tests in `tests/`.
- A word is a run of letters, digits or apostrophes; counting ignores case.
- Standard library only. Commits: short imperative subject, no trailers.

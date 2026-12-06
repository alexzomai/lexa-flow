# Request: reading time and top words

Add to `textstats/stats.py`, with tests:

- `reading_time(text, words_per_minute=200)`: whole seconds, rounded up; empty text is 0; a rate below 1 raises `ValueError`.
- `top_words(text, n=10, stopwords=())`: the `n` most frequent words with their counts, most frequent first, ties in alphabetical order; stopwords are compared without regard to case.

Done means this is merged into `main`, `main` passes the checks, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

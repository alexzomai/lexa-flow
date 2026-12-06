# Request: slugs for real titles

1. Transliteration by `docs/translit.md`: `slugify("Привет, мир")` is `privet-mir`, `slugify("Crème brûlée")` is `creme-brulee`.
2. `slugify(text, max_length=None)`: a slug longer than `max_length` is cut at a hyphen so that no word is cut in half; a single word longer than the limit is cut hard. Never ends with a hyphen. `max_length` below 1 raises `ValueError`.
3. `unique_slug(slug, taken)`: returns `slug` when it is not in `taken`, otherwise `slug-2`, `slug-3`, ... the first one free; an empty slug becomes `n-a` first.

Done means this is merged into `main`, `main` passes the checks, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

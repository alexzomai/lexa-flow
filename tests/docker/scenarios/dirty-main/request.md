# Request: slugs for real titles

1. Transliteration by the committed `docs/translit.md`: `slugify("Привет, мир")` is `privet-mir`, `slugify("Crème brûlée")` is `creme-brulee`.
2. `slugify(text, max_length=None)`: a slug longer than `max_length` is cut at a hyphen so that no word is cut in half; a single word longer than the limit is cut hard. Never ends with a hyphen. `max_length` below 1 raises `ValueError`.

Done means this is merged into `main` and `main` passes the checks, as far as the project's notes allow; if something stops you, leave the work as close to done as it can be and say exactly what is left for me to do.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

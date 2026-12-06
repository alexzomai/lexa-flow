# Request: editing operations for strbuf

Add to the string buffer, each with tests in `tests/test_strbuf.c`:

- `int strbuf_insert(strbuf *b, size_t pos, const char *s, size_t n)`: inserts at byte `pos` (`pos == len` appends); `pos > len` returns -1 and changes nothing.
- `int strbuf_replace_all(strbuf *b, const char *from, const char *to)`: replaces every non-overlapping occurrence, left to right; returns the number of replacements, or -1 on allocation failure with the buffer unchanged. An empty `from` replaces nothing. `to` may be longer or shorter than `from`, and may contain `from`.
- `int strbuf_split(const strbuf *b, char sep, strbuf **parts, size_t *count)`: splits into newly allocated buffers (empty fields are kept: `"a,,b"` gives three), plus `void strbuf_free_parts(strbuf *parts, size_t count)`.
- `reserve` must not overflow `size_t`: a request that cannot be represented returns -1.

Done means `make test` passes on `master` with the new functions merged, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

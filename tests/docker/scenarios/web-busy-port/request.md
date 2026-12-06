# Request: search in notes

- `GET /api/notes?q=<text>` returns the notes whose title or text contains the text, without regard to case; an empty `q` returns all.
- The page gets a search field above the list (a plain GET form); `/?q=<text>` shows the matching notes and keeps the text in the field; no match shows "Nothing found".
- On a phone (375px wide) the field takes the full width.
- The work is merged into `main`, `main` passes the checks, the dev server shows the result, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

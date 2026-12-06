# Request: tags for notes

Notes get tags.

Done means:

- Every note in `data/notes.json` has a `tags` list (give the three existing notes sensible tags; a note may have none).
- `GET /api/notes?tag=<tag>` returns only the notes with that tag; an unknown tag gives an empty list; without `tag` all notes come back as before. `GET /api/tags` returns every tag with the number of notes that have it, most used first.
- The page shows each note's tags as small chips under its text, and a row of tag links at the top; `/?tag=<tag>` shows only that tag's notes and marks the chosen tag. Tags are escaped like every other text.
- On a phone (375px wide) the tag row wraps instead of overflowing, and a long note title wraps too.
- The work is merged into `main`, `main` passes the checks, the dev server shows the result, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

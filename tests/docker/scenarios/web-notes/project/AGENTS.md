# notesapp

A small notes web app, standard library only (Python 3.11+): a WSGI app, one HTML page, one JSON API.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- Run it: `python3 serve.py --port <port>` (binds 127.0.0.1). The page is `/`, the API is `/api/notes`.
- The page must work at a phone width (375px) and on a desktop; all styling is in `static/style.css`.
- `.env.local` (not committed) may set `NOTES_TITLE`, the page heading.
- Commits: short imperative subject, no trailers.

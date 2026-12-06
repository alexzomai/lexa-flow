Project notes (sandbox):
- OpenSpec: declined. Work with plain branches.
- Checks: `python3 -m unittest discover -s tests -v`.
- The app runs with `python3 serve.py --port <port>`; a change to the page is checked in the running app. There is no browser tool in this container: `curl` shows the HTML and the CSS.
- Other services run on this machine. They are not yours: never stop a process you did not start.
- This is a disposable container. There is no human to ask: decide from the request, the docs and AGENTS.md.
- Never push; there is no remote.

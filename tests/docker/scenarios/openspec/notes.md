Project notes (sandbox):
- OpenSpec: the user agreed to it. The program `openspec` (2.3.0, the standalone build) is already installed; there is no npm here. The repository has no `openspec/` folder yet: set it up as the playbook says, then use it for this work.
- Checks: `python3 -m unittest discover -s tests -v`, and `openspec validate --all --strict` once the project has OpenSpec. There is no dev server and no UI; "checking live" means running `python3 -m paykit ...`.
- This is a disposable container. There is no human to ask: decide from the request, docs/ and AGENTS.md.
- Never push; there is no remote.

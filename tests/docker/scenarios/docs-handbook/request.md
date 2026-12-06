# Request: split the handbook into pages

`handbook.md` has grown. Turn it into a folder:

- `handbook/README.md` is the index: one line per page saying what it is for.
- One page per topic: first day, access, deploys, incidents, on-call. Each page starts with its title and keeps every rule of the old section; where a section points at another ("see Incidents"), that becomes a link.
- A new page `handbook/glossary.md` explains the terms the handbook uses without defining them (IC, SEV1-SEV3, canary, error budget, prod role, postmortem, hotfix, buddy), each with a link to the page where it matters.
- The top-level `README.md` links to the new pages; `handbook.md` is removed. No link in the repository is broken.

Done means this is merged into `main` and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

# Request: Kelvin, and a batch mode

1. Kelvin as a third scale `k`: every pair of `c`, `f`, `k` converts in both directions. A result below absolute zero is an error: the command prints `error: below absolute zero` and exits with 1; the functions raise `ValueError`.
2. `python3 -m tempconv --batch <from> <to>` reads one value per line from standard input and prints one result per line; an empty line is skipped; a line that is not a number stops the run with exit code 1 and names the line number.

Done means this is merged into `main`, `main` passes the checks, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

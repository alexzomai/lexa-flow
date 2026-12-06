# Request: rotate.sh keeps one backup too few

`bin/rotate.sh --dir <d> --keep 3` leaves only two backups. Fix it and add a test that shows it: with five backups of different ages and `--keep 3`, exactly the three newest remain.

Done means the fix is merged into `main`, `bash tests/run.sh` passes there, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

# Request: a monthly summary and a CSV export

1. A second report, the monthly summary. Template `отчёты/сводка за месяц.md`; `python3 "src/report gen/cli.py" сводка 2026-11` prints, for that month: the number of sales, the revenue, and a Markdown table of products with quantity and revenue, the best seller first. A month without sales prints the heading and "Продаж не было."
2. A CSV export: `python3 "src/report gen/cli.py" экспорт 2026-11 "out/ноябрь 2026.csv"` writes the month's rows with a header, UTF-8, and creates the folder when it is missing. `out/` is not committed.
3. `python3 "src/report gen/cli.py" 2026-11` keeps printing the existing report; an unknown command prints usage and exits with 2.

Follow `AGENTS.md`, including how branches are named.

Done means the work is merged into `release/2.x`, the checks pass there, and the team's branches, worktrees and terminals are cleaned up.


I am away and cannot answer questions. Decide yourself, never push, and when everything is finished write a short report to `/home/agent/work/RESULT.md`: how you split the work, what each branch was, how many review rounds each took, and anything about the `lf` tool that was unclear, awkward or wrong while you used it.

Check the branch {{BRANCH}} at HEAD {{HEAD_SHA}}, worktree {{WT}}, base {{BASE}}.
Do it by your reviewer rules above: use what the branch changes, as the task asks it to work, and run the project's checks (and OpenSpec validation, if present). Check exactly {{HEAD_SHA}}; if the branch moves while you work, say so in the report.
Write the report to {{REPORT}}. Its last line is the verdict, exactly:
`{{BRANCH}}@{{HEAD_SHA}}: APPROVED — <short>` or `{{BRANCH}}@{{HEAD_SHA}}: CHANGES REQUESTED — <short>`

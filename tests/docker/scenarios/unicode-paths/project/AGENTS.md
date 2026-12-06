# Отчёты по продажам

Генератор отчётов: читает CSV из `данные/`, подставляет числа в шаблон из `отчёты/` и печатает Markdown.

- Checks, run before every commit: `python3 -m unittest discover -s tests -v`
- The code is in `src/report gen/` (the folder name has a space; do not rename folders or files).
- Templates are Markdown with `{{name}}` placeholders, one file per report, named in Russian.
- Branches are named `feature/<topic>` in this project.
- Standard library only. Commits: short imperative subject, no trailers.

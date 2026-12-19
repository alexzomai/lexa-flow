[English](config.md) · [Русский](config.ru.md) · [עברית](config.he.md)

<div dir="rtl">

[← README](../README.he.md) · [פקודות](commands.he.md)

# הגדרת lexa-flow

## הגדרה ראשונית

בקשו מהבוס להגדיר את הפרויקט או ערכו את `.lexa-flow/config.env` בעותק הראשי. בדוגמה הזו הבוס משתמש ב־Codex עם Sol, העובדים ב־OpenCode עם Terra והסוקר והממזג ב־Codex עם Terra.

```bash
AGENT_HARNESS=codex
AGENT_MODEL=gpt-terra-latest
BOSS_MODEL=gpt-sol-latest
WORKER_HARNESS=opencode
```

אחרי העריכה בדקו את השינויים, אשרו את הקובץ ובדקו את השורה `Agents:`.

```sh
lf trust --show
lf trust
lf status
```

הפקודה `lf status` מציגה את ההגדרות לפני הפעלת כללי הבחירה. הפקודה `lf boss "request"` מפעילה בוס חדש עם המודל שנבחר. סשן קיים שומר על המודל שלו.

## בחירת מודל לכל תפקיד

`AGENT_HARNESS` בוחר את התוכנה ו־`AGENT_MODEL` את המודל. כדי לשנות הגדרה לתפקיד אחד החליפו את `AGENT` ב־`BOSS`, `WORKER`, `REVIEWER` או `MERGER`. למשל `REVIEWER_MODEL=gpt-6.2-sol` מקבע רק את גרסת הסוקר, ואילו `REVIEWER_MODEL=""` משאיר את הבחירה לתוכנה.

כדי לא לקבע גרסה, הגדירו למשל `BOSS_MODEL=gpt-astra-latest` או `WORKER_MODEL=gpt-terra-latest`. במשפחות `astra`, `sol`, `terra` ו־`luna` נבחרת בכל הפעלה הגרסה בעלת המספר הגבוה ביותר במטמון המקומי של Codex או ברשימת OpenAI של `opencode models --standalone`. ב־OpenCode אפשר גם לציין את הקידומת `openai/`. גרסאות כמו `-fast` לא נכללות. אם אין גרסה מתאימה, ההפעלה נעצרת.

## החלפת מודל מהסקירה השנייה

הוסיפו את הפונקציה לדוגמה למעלה. מהסבב השני הסוקר ישתמש במודל של הבוס.

```bash
lf_select_agent() {
  if [[ $1 == reviewer && $3 -gt 1 ]]; then REVIEWER_MODEL=$BOSS_MODEL; fi
}
```

הפונקציה `lf_select_agent` מקבלת תפקיד, ענף וסבב (0 מחוץ לסקירה). ערך חזרה שאינו אפס מבטל את ההפעלה. אחרי שינוי הריצו `lf trust`.

## פקודה מותאמת אישית

```bash
WORKER_HARNESS=my-agent
WORKER_CMD=(my-agent --engine {model} --input {prompt})
WORKER_MODEL=builder
```

`*_CMD` הוא מערך Bash עם התוכנה והארגומנטים. אם זו מעטפת, `*_HARNESS` מציין אילו דגלים היא מקבלת. אפשר להשתמש ב־`{model}`, `{role}`, `{prompt}` וב־`{reviews}` (תיקיית הדוחות). בלי `{prompt}` הטקסט יתווסף אוטומטית.

## קובצי הפרויקט והגדרות מקומיות

כל מה ש-lexa-flow שומר על פרויקט נמצא במאגר של הפרויקט, בתיקייה `.lexa-flow/`:

| נתיב | מה זה | ב-git |
| --- | --- | --- |
| `config.env` | קובץ ההגדרות של הפרויקט | נכנס ל-commit |
| `notes.md` | כללים לכל הסוכנים של הפרויקט | נכנס ל-commit |
| `lessons.md` | לקחים ממשימות קודמות | נכנס ל-commit |
| `hints/<kind>.md` | הרמזים הערוכים של הפרויקט | נכנס ל-commit |
| `local/` | מצב העבודה במחשב הזה: רישום המשימות, בריפים, דוחות, סקירות | git מתעלם |
| `local/config.env` | הגדרות רשות של המחשב הזה בלבד (פרוקסי, מודל אחר), נקרא אחרי `config.env` | git מתעלם |

כללים לכל הסוכנים של פרויקט אחד נכתבים ב-`.lexa-flow/notes.md`. כללים לכל הפרויקטים הם תבניות התפקידים שב-[`roles/`](../roles/), המקומפלות לתוך התוכנה; עותק ב-`~/.config/lexa-flow/roles/` עוקף תבנית.

## טבלת הגדרות

קובץ ההגדרות הוא bash שמורץ, ו-clone, pull או מיזוג יכולים לשנות אותו. לכן `lf` מריץ אותו רק אחרי שאישרתם בדיוק את הטקסט הזה עם `lf trust` (`lf trust --show` מציג מה השתנה). העותק המאושר נשמר מחוץ למאגר. המפתחות העיקריים:

| מפתח | דוגמה | משמעות |
| --- | --- | --- |
| `BASE` | `main` | הענף שאליו ממזגים |
| `PREFIX` | `myproj-` | קידומת לשמות הטרמינלים |
| `AGENT_HARNESS` / `AGENT_MODEL` | `codex` / `gpt-terra-latest` | ברירות מחדל משותפות |
| `*_HARNESS` / `*_MODEL` | `opencode` / `openai/gpt-6.1-terra` | `BOSS`, `WORKER`, `REVIEWER`, `MERGER` |
| `*_CMD` | `(my-agent --engine {model} --input {prompt})` | פקודה לכל תפקיד |
| `MAX_REVIEW_ROUNDS` | `3` | סבבי סקירה לפני שהבוס שואל אתכם |
| `REVIEWER_KEEP_ROUNDS` | `1` | כמה סבבים רצופים של אותו ענף מלווה אותו סוקר לפני שסוקר חדש מחליף אותו (`1`: סוקר חדש בכל סבב) |
| `SLICE_DEPTH` | `normal` | כמה דק הבוס פורס פיצ'ר: `off` (ענף אחד), `coarse` (2–3 פרוסות), `normal`, `fine` (התנהגות אחת לפרוסה) |
| `MAX_SLICE_LINES` | `400` | עוקף את מגבלת הגודל של העומק שנבחר: מספר השורות ששונו בענף שמעליו הבוס מקבל אזהרה |
| `PROJECT_KIND` | `(web backend)` | סוגי הפרויקט שהסוכנים מקבלים את הרמזים שלהם: `web`, `backend`, `mobile`, `cli`, `library`, `data`, `desktop`, `infra`, `extension`, או סוג משלכם. ריק: בלי רמזים |
| `MAX_HINT_KB` | `4` | קובץ רמזים גדול מזה מקבל אזהרה |
| `LESSONS_FILE` / `MAX_LESSONS_KB` | `.lexa-flow/lessons.md` / `4` | איפה נשמרים הלקחים ממשימות קודמות, והגודל שמעליו הקובץ מקבל אזהרה |
| `MAX_PARALLEL_WORKERS` | `3` | מספר המשימות הפתוחות בו-זמנית; גם התנגשות בבעלות על קבצים מעמידה משימות בתור |
| `FB_TASK_HOME` | `.lexa-flow/local/tasks` | הרישום, עותקי הבריפים, הדוחות ואישורי המסירה |
| `DEV_CMD` / `DEV_PORT` | `(npm run dev -- -p 3000)` | שרת הפיתוח הראשי |
| `WORKER_PORTS` | `3100-3199` | טווח הפורטים של העובדים |
| `COPY` / `WT_SETUP` | `(node_modules .env.local)` | איך מכינים worktree חדש |

כל האפשרויות נמצאות ב-[`config.example.env`](../config.example.env) (או `lf playbook config`).

</div>

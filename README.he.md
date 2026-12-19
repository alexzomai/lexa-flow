<p align="center">
  <img src="assets/banner.png" alt="lexa-flow — role-based agentic engineering" width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.he.md">עברית</a>
</p>

<p align="center" dir="rtl">
  <b>נהלו צוות סוכני קוד מסשן אחד.</b><br>
  בחרו תוכנה ומודל לכל תפקיד. העובדים פועלים במקביל בעותקי עבודה נפרדים, עם סקירה עצמאית וממזג ייעודי.
</p>

<p align="center">
  <a href="https://herdr.dev/"><img alt="Runs on Herdr" src="https://img.shields.io/badge/runs%20on-Herdr-111111?style=flat-square"></a>
  <a href="https://github.com/Fission-AI/OpenSpec"><img alt="OpenSpec ready" src="https://img.shields.io/badge/OpenSpec-ready-2EA44F?style=flat-square"></a>
  <img alt="macOS | Linux" src="https://img.shields.io/badge/platform-macOS%20%7C%20Linux-lightgrey?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-B7410E?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-blue?style=flat-square"></a>
</p>

<p align="center" dir="rtl">
  <a href="#איך-זה-עובד">איך זה עובד</a> ·
  <a href="#התקנה">התקנה</a> ·
  <a href="#התחלה-מהירה">התחלה מהירה</a> ·
  <a href="#הגדרות">הגדרות</a> ·
  <a href="#פקודות">פקודות</a> ·
  <a href="#שאלות-נפוצות">שאלות נפוצות</a> ·
  <a href="roles/boss.md">המדריך המלא (באנגלית)</a>
</p>

---

<div dir="rtl">

## למה

סוכן אחד בעותק אחד של המאגר הוא צוואר בקבוק: הוא עובד על דבר אחד בכל פעם, סוקר את הקוד של עצמו ומחכה שתמזגו. lexa-flow מחלק את העבודה לתפקידים, כמו בצוות אמיתי:

- **אתם** מדברים רק עם הבוס: מה לבנות, והאם התוצאה נכונה.
- **הבוס** מתכנן, מחלק משימות ומאשר סקירות ומיזוגים. הוא לא כותב קוד מוצר.
- **העובדים** בונים פיצ'רים במקביל, כל אחד בענף, ב-worktree, בפורט ובמרחב משלו.
- **הסוקרים** בודקים את התוצאה כמו משתמשים: בדפדפן, דרך API או בשורת הפקודה.
- **הממזג** הוא הסוכן היחיד שנוגע בענף הראשי.

כל העברת עבודה נבדקת על ידי הכלי ולא על בסיס אמון: סקירה רצה רק על הקומיט המדויק שהבוס אישר, ומיזוג מתבצע רק כשההכרעה מתאימה ל-HEAD הנוכחי של הענף.

## יכולות

- **רישום משימות ותור עמידים.** מזהים קבועים, עותקי בריף, בעלות מפורשת על קבצים, תלויות ומגבלת מקביליות. משימות תלויות משתחררות רק אחרי שהעבודה שנסקרה באמת מוזגה והתקבלה על ידי הבוס. פקודת דיווח אחת שומרת את תוצאת העובד ומודיעה לבעלים הרשום; שחזור מתחיל בבדיקה בלבד ולעולם לא משכפל עובדים חיים. החוזה נמצא ב-[TASKS.md](TASKS.md).
- **פרוסות קטנות במקום ענף אחד גדול.** פיצ'ר מקבל ענף אינטגרציה (`lf feature add`) ונבנה בפרוסות קטנות (`lf task add --into`), לכל אחת עובד, סקירה ומיזוג משלה. פרוסות בלתי תלויות רצות במקביל; הפיצ'ר מגיע ל-`BASE` פעם אחת, כשכל הפרוסות בפנים. עומק החיתוך נקבע לכל פרויקט (`SLICE_DEPTH`), וענף שחורג מ-`MAX_SLICE_LINES` מסומן לבוס.
- **כל סוג פרויקט, עם רמזים לסוג שלכם.** הלולאה זהה לאפליקציית ווב, ל-CLI או ל-pipeline של נתונים. `PROJECT_KIND` מוסיף רמזים לסוג הזה: מה לבדוק בטלפון ובדסקטופ, איך לחתוך את העבודה, מה הסוקר צריך לנסות. אלה הצעות — הסוכנים מחליטים מה מתאים. הבוס יכול לא להסכים עם רמז, לומר לכם ולערוך עותק לפרויקט הזה (`lf hints`).
- **לקחים ממשימות קודמות.** כשמשימה לימדה משהו שהעובד הבא היה צריך לגלות מחדש (איפה כבר נמצא פתרון, איזו גישה נכשלה), הבוס שומר זאת עם `lf lessons add`. כל העובדים והסוקרים מקבלים את הרשימה, כך שבעיה שנפתרה לא נפתרת פעמיים.
- **עובדים במקביל.** `lf mkworker` יוצר worktree, מעתיק קבצים שב-gitignore (`node_modules`, `.env.local`), מריץ הכנה, מקצה פורט פנוי ופותח את העובד במרחב Herdr משלו.
- **סקירה עצמאית.** כברירת מחדל בכל סבב מופעל סוקר חדש לצד העובד. הוא משתמש במה שהענף משנה כפי שהמשימה דורשת ומדווח מה לא עבד — לא איך לשכתב את הקוד ולא אילו בדיקות להוסיף. העובד קורא את ההכרעה ומתקן את הממצאים בעצמו.
- **הכרעה צמודה לקומיט.** `lf verdict` מחזיר `APPROVED`, `STALE` (הבסיס שינה את אותם קבצים) או `NONE`, ו-`lf merge` מסרב לכל דבר מלבד `APPROVED` עבור ה-HEAD הנוכחי.
- **לולאות סקירה תחומות.** אחרי `MAX_REVIEW_ROUNDS` סבבים הבוס עוצר ושואל אתכם. סקירה שהסתיימה בלי הכרעה (הסוקר קרס) אינה נספרת כסבב.
- **השגחה שמתקנת את עצמה.** `babysit` אחד משגיח על עובד לאורך כל המשימה: מחדש חיבורי API שנפלו, ממתין למגבלות שימוש ומסתיים רק כשהעובד צריך את הבוס (נתקע על שאלה, נעלם, או סיים תור בלי דוח). דוח שהבוס כבר קיבל לא מעיר אף אחד פעם שנייה.
- **ניקוי בטוח.** `lf cleanup-worker` מריץ את כל הבדיקות לפני שהוא מוחק משהו, ומסרב לענפים שלא מוזגו ול-worktree עם שינויים שלא נשמרו.
- **שורד הפעלות מחדש.** מצב הענפים (עובד, פורט, סוקר, ה-SHA שנסקר, סבב, שלב) נשמר ב-`state.json`; `lf status` בונה מחדש את התמונה אחרי קריסה או דחיסת הקשר.
- **עובד עם OpenSpec.** change אחד לכל עובד עצמאי, ולפיצ'ר פרוס — change אחד עם סעיף ב-`tasks.md` לכל פרוסה. הסוקרים מריצים `openspec validate <change> --type change --strict`, ו-changes שמוזגו אך לא נכנסו לארכיון הופכים לרשימת ה"לבדוק" שלכם.
- **המפתחות נשארים אצלכם.** push, ארכוב וכל פעולה הרסנית מתבצעים רק בפקודה מפורשת שלכם.

## איך זה עובד

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/loop-dark.svg">
  <img alt="הלולאה: משתמש ← בוס ← עובד ← סוקר ← ממזג" src="assets/loop-light.svg" width="100%">
</picture>

| תפקיד | סוכן | איפה רץ | אורך חיים |
| --- | --- | --- | --- |
| בוס | `BOSS_HARNESS` | העותק הראשי של המאגר | כל הסשן |
| עובד | `WORKER_HARNESS` | worktree, מרחב ופורט משלו | ענף אחד |
| סוקר | `REVIEWER_HARNESS` | חלונית מימין לעובד שלו | סבב סקירה אחד |
| ממזג | `MERGER_HARNESS` | העותק הראשי, לשונית `MERGE_TAB` | קבוע; ההקשר מתאפס לפני כל מיזוג |
| שרת פיתוח | `DEV_CMD` | לשונית `DEV_TAB` | קבוע; מופעל מחדש אחרי כל מיזוג |

עם [OpenSpec](https://github.com/Fission-AI/OpenSpec), ענף = worktree = מזהה change. הבוס יוצר את ה-change של כל עובד בעותק הראשי לפני שה-worktree קיים; תוכנית משותפת לכמה עובדים נשארת אצל הבוס. גם פרויקטים בלי OpenSpec עובדים, עם ענפים רגילים.

## התקנה

</div>

```sh
cargo install --git https://github.com/alexzomai/lexa-flow   # the program `lf`, once per machine
cd /path/to/big-project && lf install-skill           # the boss role, in this project only
```

<div dir="rtl">

התוכנה היא כל מה שהצוות מריץ. אחרי ההתקנה היא לא עושה דבר עד שקוראים לה, והיא נושאת את ההוראות בתוכה: `lf playbook` מדפיס את מדריך הבוס בדיוק עבור הגרסה המותקנת.

ה-skill קובע איפה הסוכן שלכם מציע את תפקיד בוס הפיצ'רים. אלה כמה שורות שאומרות לסוכן לקרוא את המדריך, ולכן הוא לא מתיישן. כברירת מחדל הוא מותקן בפרויקט הנוכחי (`.agents/skills/lexa-flow/`, ש-git מתעלם ממנו מקומית), כך שאפשר לנהל פרויקט גדול דרך lexa-flow ולהמשיך לעבוד על הקטנים כרגיל. `lf install-skill --remove` מסיר אותו.

| יעד | לאן | מי מקבל את התפקיד |
| --- | --- | --- |
| `install-skill` | `<project>/.agents/skills/lexa-flow/` | סוכנים בפרויקט הזה בלבד |
| `install-skill --link-claude` | `.claude/skills/lexa-flow` → `.agents/skills/lexa-flow` | הסוכן שמבצע את ההתקנה מוסיף קישור רק אם הבוס זקוק לנתיב הזה |
| `install-skill agents` | `~/.agents/skills/lexa-flow/` | סוכנים שקוראים את התיקייה הזו, בכל הפרויקטים |
| `install-skill <dir>` | כל תיקיית skills | מי שקורא אותה |

לעדכון, הריצו שוב `cargo install`; ה-skills נשארים כמו שהם.

### דרישות

| כלי | בשביל מה |
| --- | --- |
| [Herdr](https://herdr.dev/) עם `hc` (herdr-core) | טרמינלים, חלוניות, מרחבים |
| תוכנות סוכן אינטראקטיביות הנתמכות על ידי `hc` | אחת או יותר לפי תפקיד |
| `git`, `bash` | worktrees; קובץ ההגדרות של הפרויקט הוא קובץ bash |
| Rust (`cargo`) | בניית `lf`, פעם אחת |
| `lsof` *(רשות)* | עצירת שרת הפיתוח של עובד בזמן ניקוי |
| [`openspec`](https://github.com/Fission-AI/OpenSpec) *(רשות)* | מפרטים ורשימת ה"לבדוק" |

רץ על macOS (מספיק bash 3.2 של המערכת) ועל Linux. אין צורך ב-`jq` או ב-Python בזמן ריצה; Python 3 משמש רק את בדיקות הקצה-לקצה. בלי `lsof` הניקוי מזהיר על פורט תפוס במקום לעצור את התהליך.

## התחלה מהירה

1. פתחו את תיקיית הפרויקט בסשן של הסוכן שלכם בתוך אפליקציית Herdr.
2. אמרו **"you are the feature boss"** או הריצו `/lexa-flow`.
3. בהגדרה הראשונה הבוס מבקש מכם לאשר תוכנת סוכן ומודל לכל תפקיד. לעצמו הוא מציע מודל ברמה אחת מתחת למודל החזק ביותר שזמין, ולעובדים, לסוקרים ולממזג שתי רמות מתחתיו. הוא שומר את הבחירות בקובץ `.lexa-flow/config.env` לפי התבנית [`config.example.env`](config.example.env), מריץ `lf trust`, מציע להגדיר OpenSpec ומפעיל את הצוות עם `lf team-up`.
4. בקשו פיצ'ר:

   > הוסף ייצוא CSV לעמוד הדוחות.

   הבוס נותן שם לענף, כותב את המשימה, מפעיל עובד ומדווח כשהעבודה מוזגה ומוכנה לבדיקה שלכם ב-`DEV_URL`.

## הגדרות

כל מה ש-lexa-flow שומר על פרויקט נמצא במאגר של הפרויקט, בתיקייה `.lexa-flow/`:

| נתיב | מה זה | ב-git |
| --- | --- | --- |
| `config.env` | קובץ ההגדרות של הפרויקט | נכנס ל-commit |
| `notes.md` | כללים לכל הסוכנים של הפרויקט | נכנס ל-commit |
| `lessons.md` | לקחים ממשימות קודמות | נכנס ל-commit |
| `hints/<kind>.md` | הרמזים הערוכים של הפרויקט | נכנס ל-commit |
| `local/` | מצב העבודה במחשב הזה: רישום המשימות, בריפים, דוחות, סקירות | git מתעלם |
| `local/config.env` | הגדרות רשות של המחשב הזה בלבד (פרוקסי, מודל אחר), נקרא אחרי `config.env` | git מתעלם |

קובץ ההגדרות הוא bash שמורץ, ו-clone, pull או מיזוג יכולים לשנות אותו. לכן `lf` מריץ אותו רק אחרי שאישרתם בדיוק את הטקסט הזה עם `lf trust` (`lf trust --show` מציג מה השתנה). העותק המאושר נשמר מחוץ למאגר. המפתחות העיקריים:

| מפתח | דוגמה | משמעות |
| --- | --- | --- |
| `REPO_PATH` | `/path/to/repo` | המאגר שההגדרות שייכות לו |
| `BASE` | `main` | הענף שאליו ממזגים |
| `PREFIX` | `myproj-` | קידומת לשמות הטרמינלים |
| `AGENT_HARNESS` / `AGENT_MODEL` | `codex` / `gpt-6.2-sol` | ברירות מחדל משותפות |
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
| `DEV_CMD` / `DEV_PORT` / `DEV_URL` | `(npm run dev -- -p 3000)` | שרת הפיתוח הראשי |
| `WORKER_PORTS` | `3100-3199` | טווח הפורטים של העובדים |
| `COPY` / `WT_SETUP` | `(node_modules .env.local)` | איך מכינים worktree חדש |

דוגמה ל־`.lexa-flow/config.env`: מודל משותף, בחירה נפרדת לעובדים והחלפת מודל הסוקר מהסבב השני.

```bash
AGENT_HARNESS=codex
AGENT_MODEL=gpt-6.1-terra
BOSS_MODEL=gpt-6.2-sol
WORKER_HARNESS=opencode
WORKER_MODEL=openai/gpt-6.1-terra
lf_select_agent() {
  if [[ $1 == reviewer && $3 -gt 1 ]]; then REVIEWER_MODEL=$BOSS_MODEL; fi
}
```

הפונקציה `lf_select_agent` מקבלת תפקיד, ענף וסבב (0 מחוץ לסקירה). ערך חזרה שאינו אפס מבטל את ההפעלה. אחרי שינוי הריצו `lf trust`. הפקודה `lf boss "request"` מפעילה בוס חדש; סשן קיים שומר על המודל שלו. בפרויקטים שהסתמכו על בחירת סוכן מובנית יש להגדיר תוכנה או פקודה.

כל האפשרויות נמצאות ב-[`config.example.env`](config.example.env) (או `lf playbook config`).

כללים לכל הסוכנים של פרויקט אחד נכתבים ב-`.lexa-flow/notes.md`. כללים לכל הפרויקטים הם תבניות התפקידים שב-[`roles/`](roles), המקומפלות לתוך התוכנה; עותק ב-`~/.config/lexa-flow/roles/` עוקף תבנית.

## פקודות

תוכנה אחת, `lf`, כתובה ב-Rust (`lexa-flow` היא אותה פקודה בשמה המלא). היא מזהה את הפרויקט לפי תיקיית ה-git הנוכחית. `lf help` מציג את הפקודות ו-`lf <command> --help` מסביר פקודה אחת: ארגומנטים, מי מריץ אותה וקודי יציאה. סוכני הצוות קוראים את העזרה הזו בעצמם.

| פקודה | מי מריץ | מה היא עושה |
| --- | --- | --- |
| `lf boss <request>` | אתם | מפעיל בוס לפי ההגדרות |
| `lf status` | בוס | הגדרות, עומק החיתוך, טרמינלים, ענפים בעבודה, worktrees, ענפים שלא מוזגו, changes של OpenSpec |
| `lf team-up` | בוס | מעלה את הממזג ואת שרת הפיתוח; בטוח להרצה חוזרת |
| `lf task add/start/list/show/schedule` | בוס | תכנון משימות, בעלות, תלויות והפעלה |
| `lf task brief <ID> --file <brief>` | בוס | מחליף את הבריף של משימה שלא הסתיימה; עובד שכבר התחיל אינו מקבל על כך הודעה |
| `lf task depend <ID> --on <ID>...` / `--on-nothing` | בוס | משנה במה תלויה משימה שעוד לא התחילה |
| `lf feature add/list/check/merge/cleanup` | בוס | ענף האינטגרציה של פיצ'ר: יצירה, הצגת הפרוסות, מיזוג ל-`BASE`, הסרה |
| `lf task report <ID> --state <state> --file <report>` | עובד | שומר את התוצאה ומודיע למתאם, באופן אידמפוטנטי |
| `lf task accept <ID>` | בוס | מוודא שה-SHA שנסקר מוזג, מקבל את המשימה ומשחרר את התלויות בה |
| `lf task recover [--apply]` / `resume <ID>` | בוס | בדיקה ויישור של המטא-דאטה; חידוש מפורש של עובד שאבד, ב-worktree הקיים שלו |
| `lf task takeover` | בוס | בוס שמחליף בוס שאבד לוקח את המשימות הפתוחות שלו ואת הדוחות שלא נמסרו; נדחה כל עוד אותו בוס חי |
| `lf task adopt <branch> --worktree <path> --owns <path>... --brief <file>` | בוס | רישום ענף שיש לו worktree ואין לו עובד כמשימה שאבדה, בלי להפעיל דבר; לאחר מכן `resume` מפעיל בו עובד |
| `lf mkworker <branch> <name> <task>` | בוס | הפעלה ישירה; הבעלות היא על כל המאגר |
| `lf babysit <name>` | בוס | משגיח על עובד לאורך כל המשימה ומסתיים כשהוא צריך את הבוס; מתאושש מנפילות, מזהה חסימות |
| `lf send <name> <text>` | בוס | שולח הודעה לסוכן כך ש-babysit יחכה לתשובה |
| `lf review-ok <branch>` | בוס | מאשר סקירה של ה-HEAD הנוכחי בדיוק |
| `lf review` | עובד | מפעיל סוקר חדש לידו |
| `lf verdict <branch>` | בוס | `APPROVED` / `STALE` / `NONE` עבור ה-HEAD הנוכחי |
| `lf merge [--wait] <branch>` | בוס | מעביר ענף מאושר לממזג; עם `--wait` מסתיים ב-`MERGED` או `NOT MERGED` |
| `lf archive-check <change>` | ממזג | לפני כל ארכוב שאישרתם, בודק שענף הבסיס נקי, שכל המשימות הושלמו ושהשינוי עובר אימות קפדני של OpenSpec |
| `lf team-down [--keep-dev]` / `watch --stop` | בוס | עוצר את הממזג ואת שרת הפיתוח (או רק את הממזג) / את כלב השמירה כשהעבודה הסתיימה |
| `lf restart-dev` | בוס | מפעיל מחדש את שרת הפיתוח במקומו |
| `lf cleanup-worker <branch>` | בוס | מסיר עובד, סוקר, מרחב, worktree וענף |
| `lf hints [show\|copy\|diff\|reset]` | בוס | רמזים לפי סוג פרויקט, והעותקים הערוכים של הפרויקט הזה |
| `lf lessons [add\|rm]` | בוס | לקחים ממשימות קודמות; העובדים והסוקרים מקבלים את הרשימה |
| `lf trust [--show]` | אתם או הבוס | מאשר את קובץ ההגדרות של הפרויקט אחרי יצירה או שינוי |
| `lf playbook [boss\|tasks\|config]` | כל אחד | מדפיס את מדריך הבוס, את חוזה המשימות או את תבנית ההגדרות |
| `lf install-skill [--remove] [target]` | אתם | מתקין או מסיר את ה-skill המצביע |
| `lf layout` | הכלי עצמו | קורא ועורך את פריסת Herdr, עם גיבויים |

## גבולות לסוכנים

- הבוס לא כותב קוד מוצר, לא מחליף ענף בעותק הראשי ולא ממזג.
- סוכנים לא מפעילים סוכנים אחרים; היוצא מן הכלל הוא עובד שמפעיל את הסוקר שלו אחרי `lf review-ok`.
- סודות (`.env*`, מפתחות) לעולם לא מודפסים, לא נכנסים לקומיט ולא מצוטטים.
- לא נוגעים בטרמינלים, בתהליכים, בפורטים ובמרחבים של אחרים.
- push, ארכוב ב-OpenSpec, מחיקת נתונים ונגיעה במערכות חיצוניות דורשים פקודה מפורשת שלכם.

## שאלות נפוצות

<details>
<summary><b>האם הסוקר חייב להשתמש במודל אחר?</b></summary>

לא. אפשר להגדיר `REVIEWER_MODEL` או להשאיר אותו לא מוגדר כדי להשתמש ב־`AGENT_MODEL`.
</details>

<details>
<summary><b>למה לפרוס פיצ'ר לפרוסות?</b></summary>

לענף גדול יש סקירה גדולה: הממצאים נערמים, כל תיקון חושף עוד, ולא ברור איזה חלק אשם. פרוסה של כמה מאות שורות נסקרת מול הבריף שלה, כך שבעיה קשורה לענף קטן אחד, ופרוסות בלתי תלויות נבנות באותו זמן. הפרוסות מתמזגות לענף האינטגרציה של הפיצ'ר, כך ש-`BASE` אף פעם לא מכיל פיצ'ר חצי בנוי.
</details>

<details>
<summary><b>איך שולטים בעומק החיתוך?</b></summary>

במפתח `SLICE_DEPTH` בהגדרות הפרויקט: `off` — לא לפרוס בכלל, `coarse` — 2–3 פרוסות לאורך תפרים גדולים, `normal` — חוזה, פרוסות מקבילות וחיווט, `fine` — התנהגות אחת לפרוסה. לבקשה מסוימת אפשר לומר לבוס אחרת: "עשה את זה בענף אחד" או "פרוס דק יותר".
</details>

<details>
<summary><b>אפשר להפעיל את lexa-flow רק בפרויקט אחד?</b></summary>

כן, זו ברירת המחדל: `lf install-skill` בתיקיית הפרויקט מתקין את ה-skill רק שם. בשאר הפרויקטים הסוכן עובד כרגיל.
</details>

<details>
<summary><b>חייבים OpenSpec?</b></summary>

לא. בלעדיו העובדים משתמשים בענפים רגילים, והסוקרים מנסים את התוצאה בפועל ומריצים את הבדיקות, ה-linter וה-build של הפרויקט בלי מפרט. הבוס מציע OpenSpec פעם אחת וזוכר אם סירבתם.

בפרויקט חדש עם OpenSpec 2.3 הריצו `openspec init --tools agents --profile core --no-animation --scope project`. לשדרוג skills מגרסה 1.x בדקו את הפלט של `openspec update --dry-run` לפני `openspec update`: פקודות ישנות עלולות להימחק. הכניסו את ה-skills והקישורים שלהם ל-Git לפני יצירת worktrees. אחרי הארכוב הריצו גם `openspec validate --all --strict` וגם `openspec validate --archived --strict`; רק הבדיקה השנייה בודקת משימות בארכיון.
</details>

<details>
<summary><b>מה קורה אם הסשן קורס או שההקשר נדחס?</b></summary>

שום דבר לא הולך לאיבוד. הריצו `lf status`: שלבי הענפים, הפורטים, הסוקרים וה-SHA שנסקרו נמצאים ב-`.lexa-flow/local/state.json`. ממזג או שרת פיתוח שקרסו יוקמו מחדש על ידי `lf team-up` במקומם הקודם בפריסה.
</details>

<details>
<summary><b>אפשר לעבוד עם שני מאגרים בעלי אותו שם תיקייה?</b></summary>

כן. הגדירו `FB_PROJ` כדי לתת לאחד מהם שם פרויקט אחר.
</details>

<details>
<summary><b>Windows?</b></summary>

לא נתמך. macOS ו-Linux בלבד.
</details>

## מבנה הפרויקט

</div>

```text
lexa-flow/
├── SKILL.md              # the pointer skill that `install-skill` gives an agent
├── TASKS.md              # the durable task and feature contract
├── AGENTS.md             # for agents changing this repository: build, tests, code map
├── config.example.env    # per-project config template
├── roles/                # the boss's playbook and the other roles, compiled into the binary
├── hints/                # hints by kind of project (web, cli, …), compiled into the binary
├── src/                  # the `lf` CLI (Rust)
├── tests/test_cli.py     # end-to-end tests of the built binary against a fake hc
└── tests/docker/         # the sandbox for trying it with real agents
```

<div dir="rtl">

קובצי העבודה (רישום המשימות, `state.json`, דוחות סקירה, לוגים של הכנה, גיבויי פריסה) נשמרים ב-`.lexa-flow/local/` בעותק הראשי של הפרויקט; git מתעלם מהתיקייה. אל תריצו שם `git clean -x`: הוא ימחק את רישום המשימות.

## רישיון

[MIT](LICENSE)

</div>

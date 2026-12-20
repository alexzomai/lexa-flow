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
  <a href="LICENSE"><img alt="MITNC-1.0 License" src="https://img.shields.io/badge/license-MITNC--1.0-red?style=flat-square"></a>
</p>

<p align="center" dir="rtl">
  <a href="#איך-זה-עובד">איך זה עובד</a> ·
  <a href="#התקנה">התקנה</a> ·
  <a href="#התחלה-מהירה">התחלה מהירה</a> ·
  <a href="docs/config.he.md">הגדרות</a> ·
  <a href="docs/commands.he.md">פקודות</a> ·
  <a href="#שאלות-נפוצות">שאלות נפוצות</a> ·
  <a href="roles/boss.md">המדריך המלא (באנגלית)</a>
</p>

---

<div dir="rtl">

## למה

**אפשר להריץ את `lf` מכל טרמינל, גם דרך SSH.** ניהול הסשנים של הסוכנים נעשה באמצעות `hc` (Herdr Core). אפליקציית Herdr היא אופציונלית ומאפשרת לראות את הצוות במרחבים, בלשוניות ובחלוניות.

סוכן אחד בעותק אחד של המאגר הוא צוואר בקבוק: הוא עובד על דבר אחד בכל פעם, סוקר את הקוד של עצמו ומחכה שתמזגו. lexa-flow מחלק את העבודה לתפקידים, כמו בצוות אמיתי:

- **אתם** מדברים רק עם הבוס: מה לבנות, והאם התוצאה נכונה.
- **הבוס** מתכנן, מחלק משימות ומאשר סקירות ומיזוגים. הוא לא כותב קוד מוצר.
- **העובדים** בונים פיצ'רים במקביל, כל אחד בענף, ב-worktree ובפורט משלו.
- **הסוקרים** בודקים את התוצאה כמו משתמשים: בדפדפן, דרך API או בשורת הפקודה.
- **הממזג** הוא הסוכן היחיד שנוגע בענף הראשי.

כל העברת עבודה נבדקת על ידי הכלי ולא על בסיס אמון: סקירה רצה רק על הקומיט המדויק שהבוס אישר, ומיזוג מתבצע רק כשההכרעה מתאימה ל-HEAD הנוכחי של הענף.

## יכולות

- **רישום משימות ותור עמידים.** מזהים קבועים, עותקי בריף, בעלות מפורשת על קבצים, תלויות ומגבלת מקביליות. משימות תלויות משתחררות רק אחרי שהעבודה שנסקרה באמת מוזגה והתקבלה על ידי הבוס. פקודת דיווח אחת שומרת את תוצאת העובד ומודיעה לבעלים הרשום; שחזור מתחיל בבדיקה בלבד ולעולם לא משכפל עובדים חיים. החוזה נמצא ב-[TASKS.md](TASKS.md).
- **פרוסות קטנות במקום ענף אחד גדול.** פיצ'ר מקבל ענף אינטגרציה (`lf feature add`) ונבנה בפרוסות קטנות (`lf task add --into`), לכל אחת עובד, סקירה ומיזוג משלה. פרוסות בלתי תלויות רצות במקביל; הפיצ'ר מגיע ל-`BASE` פעם אחת, כשכל הפרוסות בפנים. עומק החיתוך נקבע לכל פרויקט (`SLICE_DEPTH`), וענף שחורג מ-`MAX_SLICE_LINES` מסומן לבוס.
- **כל סוג פרויקט, עם רמזים לסוג שלכם.** הלולאה זהה לאפליקציית ווב, ל-CLI או ל-pipeline של נתונים. `PROJECT_KIND` מוסיף רמזים לסוג הזה: מה לבדוק בטלפון ובדסקטופ, איך לחתוך את העבודה, מה הסוקר צריך לנסות. אלה הצעות — הסוכנים מחליטים מה מתאים. הבוס יכול לא להסכים עם רמז, לומר לכם ולערוך עותק לפרויקט הזה (`lf hints`).
- **לקחים ממשימות קודמות.** כשמשימה לימדה משהו שהעובד הבא היה צריך לגלות מחדש (איפה כבר נמצא פתרון, איזו גישה נכשלה), הבוס שומר זאת עם `lf lessons add`. כל העובדים והסוקרים מקבלים את הרשימה, כך שבעיה שנפתרה לא נפתרת פעמיים.
- **עובדים במקביל.** `lf mkworker` יוצר worktree, מעתיק קבצים שב-gitignore (`node_modules`, `.env.local`), מריץ הכנה, מקצה פורט פנוי ומפעיל את העובד בטרמינל `hc` נפרד.
- **סקירה עצמאית.** כברירת מחדל בכל סבב מופעל סוקר חדש לצד העובד. הוא משתמש במה שהענף משנה כפי שהמשימה דורשת ומדווח מה לא עבד — לא איך לשכתב את הקוד ולא אילו בדיקות להוסיף. העובד קורא את ההכרעה ומתקן את הממצאים בעצמו.
- **הכרעה צמודה לקומיט.** `lf verdict` מחזיר `APPROVED`, `CHANGES`, `STALE` (הבסיס שינה את אותם קבצים) או `NONE`, ו-`lf merge` מסרב לכל דבר מלבד `APPROVED` עבור ה-HEAD הנוכחי.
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
| עובד | `WORKER_HARNESS` | worktree ופורט משלו | ענף אחד |
| סוקר | `REVIEWER_HARNESS` | טרמינל נפרד ב־worktree של העובד | סבב סקירה אחד |
| ממזג | `MERGER_HARNESS` | העותק הראשי של המאגר | קבוע; ההקשר מתאפס לפני כל מיזוג |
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
| [`hc` (Herdr Core)](https://herdr.dev/) | הפעלה וניהול של טרמינלים לסוכנים |
| תוכנות סוכן אינטראקטיביות הנתמכות על ידי `hc` | אחת או יותר לפי תפקיד |
| `git`, `bash` | worktrees; קובץ ההגדרות של הפרויקט הוא קובץ bash |
| Rust (`cargo`) | בניית `lf`, פעם אחת |
| `lsof` *(רשות)* | עצירת שרת הפיתוח של עובד בזמן ניקוי |
| [`openspec`](https://github.com/Fission-AI/OpenSpec) *(רשות)* | מפרטים ורשימת ה"לבדוק" |

רץ על macOS (מספיק bash 3.2 של המערכת) ועל Linux. אין צורך ב-`jq` או ב-Python בזמן ריצה; Python 3 משמש רק את בדיקות הקצה-לקצה. בלי `lsof` הניקוי מזהיר על פורט תפוס במקום לעצור את התהליך.

## התחלה מהירה

1. פתחו את תיקיית הפרויקט בכל טרמינל. אם הצוות כבר מוגדר, הפעילו בוס ב־`hc` באמצעות `lf boss "הוסף ייצוא CSV לעמוד הדוחות"`. להגדרה ראשונית, הפעילו את הסוכן שלכם בטרמינל של `hc` והמשיכו בשלבים הבאים.
2. אמרו **"you are the feature boss"** או הריצו `/lexa-flow`.
3. בהגדרה הראשונה הבוס מבקש מכם לאשר תוכנת סוכן ומודל לכל תפקיד. לעצמו הוא מציע מודל ברמה אחת מתחת למודל החזק ביותר שזמין, ולעובדים, לסוקרים ולממזג שתי רמות מתחתיו. הוא שומר את הבחירות בקובץ `.lexa-flow/config.env` לפי התבנית [`config.example.env`](config.example.env), מריץ `lf trust`, מציע להגדיר OpenSpec ומפעיל את הצוות עם `lf team-up`.
4. בקשו פיצ'ר:

   > הוסף ייצוא CSV לעמוד הדוחות.

   הבוס נותן שם לענף, כותב את המשימה, מפעיל עובד ומדווח כשהעבודה מוזגה ומוכנה לבדיקה שלכם ב-`DEV_URL`.

## תיעוד

- [**הגדרות**](docs/config.he.md) — בחירת תוכנות ומודלים, כללי סקירה והגדרות מקומיות.
- [**פקודות**](docs/commands.he.md) — הפעלת צוות, מעקב אחר משימות, בדיקת תוצאות סקירה והתאוששות מתקלה.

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
├── docs/                 # מדריכי הגדרות ופקודות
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

[MITNC-1.0](LICENSE)

</div>

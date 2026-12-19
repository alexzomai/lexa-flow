//! Project discovery and config. Everything of a project lives in its repository, in `.lexa-flow/`:
//!   config.env, notes.md, lessons.md, hints/   shared, committed with the project
//!   local/                                     this machine's working state and its own config.env; ignored by git
//! The config is bash and is executed, so it runs only once the user approved its text (`lf trust`).
use crate::bail;
use crate::agents::Agent;
use crate::util::*;
use std::collections::HashMap;
use std::path::PathBuf;

pub struct Ctx {
    pub exe: String,
    pub repo: PathBuf,
    pub proj: String,
    /// `.lexa-flow/` in the main checkout: the project's own lexa-flow files.
    pub home_dir: PathBuf,
    pub conf: Option<PathBuf>,
    /// This machine's overrides, read after `conf`: `.lexa-flow/local/config.env`.
    pub local_conf: Option<PathBuf>,
    pub notes_file: PathBuf,
    pub base: String,
    pub prefix: String,
    pub wt_root: PathBuf,
    pub state: PathBuf,
    pub state_file: PathBuf,
    pub reviews: PathBuf,
    pub task_home: PathBuf,
    pub features_file: PathBuf,
    pub max_review_rounds: i64,
    pub reviewer_keep_rounds: i64,
    pub max_parallel: i64,
    pub max_slice_lines: i64,
    /// How deep the Boss cuts features: off, coarse, normal or fine.
    pub slice_depth: String,
    /// PROJECT_KIND: which hint sets the project's agents get (web, cli, …); empty: none.
    pub kinds: Vec<String>,
    /// The user's own hints for every project: ~/.config/lexa-flow/hints/<kind>.md.
    pub hints_home: PathBuf,
    /// This project's edited hints: .lexa-flow/hints/<kind>.md.
    pub project_hints: PathBuf,
    /// A hint file larger than this many KB is reported (0: never).
    pub max_hint_kb: i64,
    /// What earlier tasks taught, one `- ` line each; workers and reviewers get them.
    pub lessons_file: PathBuf,
    /// A lessons file larger than this many KB is reported (0: never).
    pub max_lessons_kb: i64,
    pub merge_tab: String,
    pub dev_tab: String,
    pub dev_name: String,
    pub dev_port: String,
    pub dev_cmd: Vec<String>,
    pub worker_ports: String,
    pub boss_agent: Agent,
    pub worker: Agent,
    pub merger_agent: Agent,
    pub reviewer: Agent,
    pub selector: bool,
    pub copy: Vec<String>,
    pub wt_setup: String,
    pub merger_reset: Option<String>,
    /// The Boss terminal this command runs in, if any. Never guessed from focus.
    pub boss: Option<String>,
}

// Sources the config (it is bash: arrays in parentheses) and prints what it set, NUL-separated.
// Variables already in the environment show through, exactly as when the scripts sourced it.
const DUMP: &str = r#"
# A config with a syntax error must stop the tool: sourcing it would apply only the lines before the error.
if [ -n "$1" ]; then bash -n "$1" || exit 3; . "$1"; fi
# This machine's overrides come second, so they win.
if [ -n "$2" ]; then bash -n "$2" || exit 4; . "$2"; fi
if declare -F lf_select_agent >/dev/null; then
  printf 'S\0SELECTOR\0%s\0' 1
  if [ -n "$3" ]; then lf_select_agent "$3" "$4" "$5" >/dev/null || exit 5; fi
fi
for v in BASE PREFIX WT_ROOT REVIEWS MAX_REVIEW_ROUNDS REVIEWER_KEEP_ROUNDS MERGE_TAB DEV_TAB DEV_NAME DEV_PORT WORKER_PORTS WT_SETUP MERGER_RESET NOTES_FILE MAX_PARALLEL_WORKERS MAX_SLICE_LINES SLICE_DEPTH MAX_HINT_KB LESSONS_FILE MAX_LESSONS_KB FB_TASK_HOME {AGENT,BOSS,WORKER,MERGER,REVIEWER}_{HARNESS,MODEL}; do
  eval "[ \"\${$v+x}\" ]" && eval "printf 'S\\0%s\\0%s\\0' \"$v\" \"\${$v}\""
done
for v in BOSS_CMD WORKER_CMD MERGER_CMD REVIEWER_CMD DEV_CMD COPY PROJECT_KIND; do
  eval "n=\${#$v[@]}"; printf 'A\0%s\0%s\0' "$v" "$n"
  [ "$n" -gt 0 ] && eval "printf '%s\\0' \"\${$v[@]}\""
done
# COPY=() is a decision (copy nothing), not a missing key: say that it was written.
declare -p COPY >/dev/null 2>&1 && printf 'S\0COPY_SET\0%s\0' 1
exit 0
"#;

/// The project's main checkout (also when called from a worker's worktree) and the project's name.
pub fn locate() -> Res<(PathBuf, String)> {
    let repo = match env("FB_REPO") {
        Some(r) => r,
        None => run(&["git", "worktree", "list", "--porcelain"])
            .ok()
            .and_then(|o| o.out.lines().next().and_then(|l| l.strip_prefix("worktree ")).map(String::from))
            .unwrap_or_default(),
    };
    if repo.is_empty() {
        bail!("run it from the project's git repository (or set FB_REPO)");
    }
    let repo = PathBuf::from(repo);
    // FB_PROJ separates two repositories that have the same folder name.
    let proj = env("FB_PROJ").unwrap_or_else(|| repo.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    Ok((repo, proj))
}

struct Settings {
    scalars: HashMap<String, String>,
    arrays: HashMap<String, Vec<String>>,
}

fn settings(repo: &std::path::Path, role: &str, branch: &str, round: i64) -> Res<Settings> {
    // The config is bash and gets executed, and a clone or a merge can change it: it runs only
    // when the user approved exactly this text.
    crate::trust::check(repo)?;
    let [conf, local_conf] = crate::trust::files(repo).map(|(_, f)| f.is_file().then_some(f));
    let arg = |c: &Option<PathBuf>| c.as_ref().map(|c| show(c)).unwrap_or_default();
    let o = exec(&["bash", "-c", DUMP, "lexa-flow-config", &arg(&conf), &arg(&local_conf), role, branch, &round.to_string()], Some(repo), None)?;
    if o.code == 5 {
        bail!("lf_select_agent failed for {role}; check the function in .lexa-flow/config.env and its local override, then run `lf trust`");
    }
    if !o.ok() {
        // Bash quotes the offending line in its message, and a config line may hold a secret: only the line number is shown.
        let file = arg(if o.code == 4 { &local_conf } else { &conf });
        let line = regex::Regex::new(r"line (\d+):").unwrap().captures(&o.err).map(|c| format!(" at line {}", &c[1])).unwrap_or_default();
        bail!("cannot read the project config {file}: bash syntax error{line}. Nothing was run with it; fix the file, check it with `bash -n {file}`, then `lf trust`");
    }
    let mut scalars: HashMap<String, String> = HashMap::new();
    let mut arrays: HashMap<String, Vec<String>> = HashMap::new();
    let mut it = o.out.split('\0');
    while let Some(kind) = it.next() {
        match kind {
            "S" => {
                let k = it.next().unwrap_or("").to_string();
                scalars.insert(k, it.next().unwrap_or("").to_string());
            }
            "A" => {
                let k = it.next().unwrap_or("").to_string();
                let n: usize = it.next().unwrap_or("0").parse().unwrap_or(0);
                arrays.insert(k, (0..n).map(|_| it.next().unwrap_or("").to_string()).collect());
            }
            _ => {}
        }
    }
    Ok(Settings { scalars, arrays })
}

impl Settings {
    fn agent(&self, role: &'static str) -> Agent {
        let key = role.to_uppercase();
        let cmd = self.arrays.get(&format!("{key}_CMD")).cloned().unwrap_or_default();
        let harness = self.scalars.get(&format!("{key}_HARNESS")).filter(|v| !v.is_empty());
        let model = self.scalars.get(&format!("{key}_MODEL"));
        if role == "merger" && cmd.is_empty() && harness.is_none() && !self.scalars.contains_key("AGENT_HARNESS") {
            let mut agent = self.agent("worker");
            agent.role = role;
            if let Some(model) = model { agent.model = model.clone(); }
            return agent;
        }
        let default = if cmd.is_empty() { self.scalars.get("AGENT_HARNESS") } else { None };
        Agent::new(role, cmd, harness.or(default).cloned(), model.or(self.scalars.get("AGENT_MODEL")).cloned().unwrap_or_default())
    }
}

impl Ctx {
    pub fn select(&self, default: &Agent, branch: &str, round: i64) -> Res<Agent> {
        let agent = if self.selector {
            settings(&self.repo, default.role, branch, round)?.agent(default.role)
        } else {
            default.clone()
        };
        agent.resolve()
    }
}

pub fn load() -> Res<Ctx> {
    let (repo, proj) = locate()?;
    let home_dir = repo.join(".lexa-flow");
    let state = home_dir.join("local");
    let [conf, local_conf] = crate::trust::files(&repo).map(|(_, f)| f.is_file().then_some(f));
    let cfg = settings(&repo, "", "", 0)?;
    let Settings { scalars, arrays } = &cfg;
    let set = |k: &str| scalars.get(k).cloned();
    let get = |k: &str, d: &str| scalars.get(k).filter(|v| !v.is_empty()).cloned().unwrap_or_else(|| d.to_string());
    let arr = |k: &str| arrays.get(k).cloned().unwrap_or_default();
    let num = |k: &str, d: i64| -> Res<i64> {
        get(k, &d.to_string()).parse::<i64>().map_err(|_| fail(format!("{k} must be a number")))
    };


    // SLICE_DEPTH sets how deep features are cut; its size limit applies unless MAX_SLICE_LINES is set.
    let slice_depth = get("SLICE_DEPTH", "normal");
    let Some((_, depth_lines, _)) = DEPTHS.iter().find(|(name, _, _)| *name == slice_depth) else {
        bail!("SLICE_DEPTH must be one of off, coarse, normal, fine (not {slice_depth})");
    };
    let reviews = PathBuf::from(get("REVIEWS", &show(&state.join("reviews"))));
    let task_home = PathBuf::from(get("FB_TASK_HOME", &show(&state.join("tasks"))));
    let prefix = set("PREFIX").unwrap_or_else(|| format!("{proj}-")); // an explicitly empty prefix is kept
    let mut copy = arr("COPY");
    // The default is for a config that does not mention COPY; `COPY=()` copies nothing.
    if copy.is_empty() && set("COPY_SET").is_none() {
        copy = ["node_modules", ".env", ".env.local"].map(String::from).to_vec();
    }
    // PROJECT_KIND=(web backend) or PROJECT_KIND="web backend"
    let kinds: Vec<String> = arr("PROJECT_KIND").iter().flat_map(|k| k.split_whitespace().map(String::from).collect::<Vec<_>>()).collect();
    let ctx = Ctx {
        kinds,
        hints_home: home().join(".config/lexa-flow/hints"),
        project_hints: home_dir.join("hints"),
        max_hint_kb: num("MAX_HINT_KB", 4)?,
        lessons_file: PathBuf::from(get("LESSONS_FILE", &show(&home_dir.join("lessons.md")))),
        max_lessons_kb: num("MAX_LESSONS_KB", 4)?,
        exe: std::env::current_exe().map(|p| show(&p)).unwrap_or_else(|_| "lf".into()),
        notes_file: PathBuf::from(get("NOTES_FILE", &show(&home_dir.join("notes.md")))),
        base: get("BASE", "main"),
        dev_name: get("DEV_NAME", &format!("{prefix}dev")),
        wt_root: PathBuf::from(get("WT_ROOT", &show(&home().join(".herdr/worktrees").join(&proj)))),
        state_file: state.join("state.json"),
        features_file: task_home.join("features.json"),
        max_review_rounds: num("MAX_REVIEW_ROUNDS", 3)?,
        // Rounds of one branch the same reviewer serves in a row. 1, the default: a new reviewer every round.
        reviewer_keep_rounds: num("REVIEWER_KEEP_ROUNDS", 1)?,
        max_parallel: num("MAX_PARALLEL_WORKERS", 3)?,
        // Changed lines per branch before the Boss is warned to split it (0: no warning)
        max_slice_lines: num("MAX_SLICE_LINES", *depth_lines)?,
        slice_depth,
        merge_tab: get("MERGE_TAB", "merge"),
        dev_tab: get("DEV_TAB", "dev"),
        dev_port: get("DEV_PORT", ""),
        dev_cmd: arr("DEV_CMD"),
        worker_ports: get("WORKER_PORTS", "3100-3199"),
        boss_agent: cfg.agent("boss"),
        worker: cfg.agent("worker"),
        merger_agent: cfg.agent("merger"),
        reviewer: cfg.agent("reviewer"),
        selector: set("SELECTOR").is_some(),
        wt_setup: get("WT_SETUP", ""),
        // Slash command that gives the merger a fresh context before each merge (empty: keep the context)
        merger_reset: set("MERGER_RESET"),
        boss: env("HC_TERMINAL_ID"),
        repo, proj, home_dir, conf, local_conf, prefix, state, reviews, task_home, copy,
    };
    if ctx.max_parallel < 1 {
        bail!("MAX_PARALLEL_WORKERS must be positive");
    }
    std::fs::create_dir_all(&ctx.state)?;
    // local/ ignores itself, so the working state can never be committed by accident.
    let ignore = ctx.state.join(".gitignore");
    if !ignore.is_file() {
        std::fs::write(&ignore, "# lexa-flow's working state on this machine: tasks, reviews, reports, this machine's config.env.\n# Nothing here is committed.\n*\n")?;
    }
    std::fs::create_dir_all(&ctx.reviews)?;
    crate::state::init(&ctx.state_file).map_err(|_| fail("cannot initialize runtime state safely"))?;
    crate::hints::validate(&ctx)?;
    Ok(ctx)
}

/// Slicing depths: name, changed lines a slice should stay under (0: no limit), what the Boss does.
pub const DEPTHS: &[(&str, i64, &str)] = &[
    ("off", 0, "do not slice: one branch per feature, as for a small fix"),
    ("coarse", 800, "slice only along big seams (a layer, a subsystem): usually 2-3 slices per feature"),
    ("normal", 400, "contract slice, independent slices in parallel, wiring slice"),
    ("fine", 150, "one behaviour per slice; even a medium change is sliced"),
];

impl Ctx {
    /// One line for the Boss: how deep to cut features in this project.
    pub fn slicing(&self) -> String {
        let what = DEPTHS.iter().find(|(n, _, _)| *n == self.slice_depth).map(|(_, _, w)| *w).unwrap_or("");
        let limit = if self.max_slice_lines > 0 { format!("warn above {} changed lines per branch", self.max_slice_lines) } else { "no size warning".to_string() };
        format!("{} — {what}; {limit}", self.slice_depth)
    }
    /// The Boss's space in the Herdr app, from its own terminal's labels. Without a Boss terminal
    /// we do not guess: another terminal's space would get our tabs.
    pub fn space(&self) -> String {
        self.boss.as_deref().and_then(hc_get).map(|v| label_of(&v, "herdr.space")).unwrap_or_default()
    }
    pub fn merger(&self) -> String {
        format!("{}merger", self.prefix)
    }
    pub fn sent_file(&self, terminal: &str) -> PathBuf {
        self.state.join(format!("sent-{terminal}"))
    }
    pub fn report_file(&self, branch: &str) -> PathBuf {
        self.reviews.join(format!("review-{branch}.md"))
    }
}

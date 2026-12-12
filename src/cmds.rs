//! The team's commands: workers, reviews, verdicts, merges, features, cleanup, status.
use crate::bail;
use crate::config::Ctx;
use crate::roles::render;
use crate::tasks::{Launch, Reg};
use crate::util::*;
use crate::{layout, state};
use regex::Regex;
use std::path::{Path, PathBuf};

fn die(code: i32, msg: String) -> Fail {
    Fail { code, msg }
}
fn arg<'a>(a: &'a [String], i: usize, usage: &str) -> Res<&'a str> {
    a.get(i).map(|s| s.as_str()).filter(|s| !s.is_empty()).ok_or_else(|| fail(format!("usage: lf {usage}")))
}

// ---- shared helpers ----

fn sget(ctx: &Ctx, branch: &str, key: &str) -> String {
    state::get(&ctx.state_file, branch, key)
}
fn sset(ctx: &Ctx, branch: &str, pairs: &[(&str, &str)]) -> Res<()> {
    state::set(&ctx.state_file, branch, pairs)
}
/// The branch a worker branch was forked from and merges into: BASE, or its feature's integration branch.
pub fn base_of(ctx: &Ctx, branch: &str) -> String {
    Some(sget(ctx, branch, "base")).filter(|b| !b.is_empty()).unwrap_or_else(|| ctx.base.clone())
}
fn feature_get(ctx: &Ctx, feature: &str, key: &str) -> String {
    state::get(&ctx.features_file, feature, key)
}
/// The checkout that has a merge target checked out: the main one for BASE, the integration worktree for a feature.
fn target_wt(ctx: &Ctx, base: &str) -> String {
    if base == ctx.base { show(&ctx.repo) } else { feature_get(ctx, base, "wt") }
}
fn worktree_of(ctx: &Ctx, branch: &str) -> PathBuf {
    Some(sget(ctx, branch, "wt")).filter(|w| !w.is_empty()).map(PathBuf::from).unwrap_or_else(|| ctx.wt_root.join(branch))
}
/// The branch of the worktree we are in (a worker runs commands from its own worktree).
/// The branch of the worktree the command runs in; None in the main checkout, where a branch must be named.
/// A worker's worktree is not always under WT_ROOT: an adopted branch keeps the folder it had.
fn cwd_branch(ctx: &Ctx) -> Option<String> {
    let real = |dir: &str| std::fs::canonicalize(dir).ok();
    let top = must(&["git", "rev-parse", "--show-toplevel"]).ok()?;
    if real(&top)? == real(&show(&ctx.repo))? {
        return None;
    }
    must(&["git", "branch", "--show-current"]).ok().filter(|b| !b.is_empty())
}
fn short(ctx: &Ctx, r: &str) -> String {
    git(&ctx.repo, &["rev-parse", "--short", r]).unwrap_or_default()
}

/// Copy that clones where the file system can (APFS: cp -c, Linux: --reflink), and falls back to a plain copy.
fn copy(from: &Path, to: &Path) -> Res<()> {
    let (f, t) = (show(from), show(to));
    if std::env::consts::OS == "macos" {
        if !quiet(&["cp", "-ac", &f, &t]) {
            quiet(&["rm", "-rf", &t]);
            must(&["cp", "-a", &f, &t])?;
        }
    } else {
        must(&["cp", "-a", "--reflink=auto", &f, &t])?;
    }
    Ok(())
}
/// What can be seen wrong in the config without running anything: a program that is not installed.
/// A wrong flag shows only when the program starts; a COPY file that is missing is skipped by design.
fn config_warnings(ctx: &Ctx) -> Vec<String> {
    let mut found = vec![];
    for (key, cmd) in [("WORKER_CMD", &ctx.worker_cmd), ("REVIEWER_CMD", &ctx.reviewer_cmd), ("MERGER_CMD", &ctx.merger_cmd), ("DEV_CMD", &ctx.dev_cmd)] {
        let Some(program) = cmd.first().filter(|p| !p.is_empty()) else { continue };
        let there = if program.contains('/') { ctx.repo.join(program).is_file() } else { crate::tasks::on_path(program) };
        if !there {
            found.push(format!("{key} starts `{program}`, which is not {}: nothing it is for can start", if program.contains('/') { "a file in the main checkout" } else { "on PATH" }));
        }
    }
    // WT_SETUP runs in every new worktree: a script it names by path has to be in the repository.
    let script = ctx.wt_setup.split_whitespace().next().filter(|s| s.contains('/') && !s.contains(['$', '~', '`', '(', '"', '\'']));
    if let Some(script) = script.filter(|s| !ctx.repo.join(s).exists()) {
        found.push(format!("WT_SETUP runs `{script}`, which is not in the main checkout: every worker launch will fail there"));
    }
    found
}
/// Prepare a new worktree: copy COPY from the main checkout, run WT_SETUP (log: setup-<name>.log).
fn prepare_wt(ctx: &Ctx, wt: &Path, log_name: &str) -> Res<()> {
    for f in &ctx.copy {
        let from = ctx.repo.join(f);
        if !from.exists() {
            continue;
        }
        let to = wt.join(f);
        if let Some(d) = to.parent() {
            std::fs::create_dir_all(d)?;
        }
        copy(&from, &to)?;
        if Path::new(f).file_name().is_some_and(|n| n.to_string_lossy().starts_with(".env")) {
            quiet(&["chmod", "600", &show(&to)]);
        }
    }
    if ctx.wt_setup.is_empty() {
        return Ok(());
    }
    let log = ctx.state.join(format!("setup-{log_name}.log"));
    let o = exec(&["bash", "-c", &ctx.wt_setup], Some(wt), None)?;
    let body = format!("{}{}", o.out, o.err);
    let _ = std::fs::write(&log, &body);
    if !o.ok() {
        let lines: Vec<&str> = body.lines().collect();
        bail!("WT_SETUP failed, log {}:\n{}", log.display(), lines[lines.len().saturating_sub(20)..].join("\n"));
    }
    Ok(())
}
/// Variable names from a .env file (KEY=… and export KEY=…).
fn env_keys(path: &Path) -> Vec<String> {
    let re = Regex::new(r"^\s*(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)=").unwrap();
    let mut keys: Vec<String> = std::fs::read_to_string(path).unwrap_or_default().lines().filter_map(|l| re.captures(l).map(|c| c[1].to_string())).collect();
    keys.sort();
    keys.dedup();
    keys
}
/// Something listens on the port? A connect attempt on IPv4 and IPv6 (Node dev servers often listen on ::1 only).
fn port_busy(port: u16) -> bool {
    use std::net::{SocketAddr, TcpStream};
    ["127.0.0.1", "[::1]"].iter().any(|host| {
        format!("{host}:{port}").parse::<SocketAddr>().is_ok_and(|a| TcpStream::connect_timeout(&a, std::time::Duration::from_millis(300)).is_ok())
    })
}
/// A new worktree is a new folder for the agent, and both Claude Code and Codex first ask whether to
/// trust it. It is a worktree we just created, so accept: Claude "Yes, I trust this folder" (the cursor
/// starts on "No, exit", so move to it first), Codex "Trust and continue". Claude asks the same way about a
/// directory added with --add-dir ("Yes, add it"): a Claude reviewer gets the report folder like that, so it
/// may ask twice. Gives up after ~40 s or once the agent works.
fn accept_trust(t: &str) {
    if env("LEXA_FLOW_NO_TRUST").is_some() {
        return;
    }
    let yes = Regex::new(r"Yes, (I trust this folder|add it)").unwrap();
    let selected = Regex::new(r"❯ *Yes, (I trust this folder|add it)").unwrap();
    let mut accepted = 0;
    for _ in 0..20 {
        sleep(2);
        if status(t) == "working" {
            return;
        }
        let screen = hc_read(t, 30);
        if yes.is_match(&screen) {
            if selected.is_match(&screen) {
                quiet(&["hc", "keys", t, "enter"]);
                accepted += 1;
                if accepted >= 2 {
                    return;
                }
                continue; // the folder first, then perhaps an added directory
            }
            quiet(&["hc", "keys", t, "down"]);
        } else if screen.contains("Trust this folder") {
            quiet(&["hc", "keys", t, "enter"]);
            return;
        }
    }
}
/// A program that is already gone a moment after its start (a wrong option, a busy port): what it
/// printed last. None while it runs. The caller waits a moment first.
fn ended_at_start(t: &str) -> Option<String> {
    if hc_get(t).is_some_and(|v| v["state"] == "live" && !crate::tasks::is_shell(&v)) {
        return None;
    }
    let screen = hc_read(t, 30);
    let mut last: Vec<String> = screen.lines().map(str::trim_end).filter(|l| !l.trim().is_empty()).map(|l| format!("  {}", l.chars().take(300).collect::<String>())).collect();
    last.drain(..last.len().saturating_sub(8));
    Some(if last.is_empty() { "It printed nothing.".to_string() } else { format!("Its last output:\n{}", last.join("\n")) })
}
/// A branch with a slash has its worktree one folder down; that folder goes when it is empty.
fn prune_parents(ctx: &Ctx, wt: &Path) {
    let mut dir = wt.parent();
    while let Some(d) = dir {
        if d == ctx.wt_root || !d.starts_with(&ctx.wt_root) || std::fs::remove_dir(d).is_err() {
            break;
        }
        dir = d.parent();
    }
}
fn label(t: &str, space: &str, tab: &str, place: &str) {
    quiet(&["hc", "label", t, &format!("herdr.space={space}"), &format!("herdr.tab={tab}"), &format!("where={place}")]);
}
/// Remember an agent's turn before we send it something: `babysit` then waits for a newer turn
/// instead of reporting the previous one.
fn mark_sent(ctx: &Ctx, t: &str) {
    let _ = std::fs::write(ctx.sent_file(&term_key(t)), turn(t).to_string());
    mark_reports(ctx, t);
}
/// The name a terminal's files are kept under: one command may call it by its name and another by its address.
fn term_key(t: &str) -> String {
    hc_get(t).map(|v| text(&v, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| t.to_string())
}
/// The task this terminal works on, for `babysit`: (id, reports made, state of the latest, delivered to the Boss).
fn reports_of(ctx: &Ctx, t: &str) -> Option<(String, usize, String, bool)> {
    let mut names = vec![t.to_string()];
    if let Some(v) = hc_get(t) {
        names.extend([text(&v, "name"), text(&v, "address")]);
    }
    Reg::new(ctx).ok()?.reports_of(&names)
}
fn reported_file(ctx: &Ctx, t: &str) -> PathBuf {
    ctx.state.join(format!("reported-{}", term_key(t)))
}
/// How many reports the worker had made when it was last given something to do: a turn that ends
/// with more than that has told the Boss what happened.
fn mark_reports(ctx: &Ctx, t: &str) {
    if let Some((_, n, _, _)) = reports_of(ctx, t) {
        let _ = std::fs::write(reported_file(ctx, t), n.to_string());
    }
}
fn send_text(ctx: &Ctx, t: &str, message: &str) -> Res<()> {
    mark_sent(ctx, t);
    must(&["hc", "send", t, message]).map(|_| ())
}
/// Fresh context: slash command, then a short pause so the agent applies it before the next message.
fn reset(t: &str, command: &str) {
    if command.is_empty() {
        return;
    }
    quiet(&["hc", "send", t, command]);
    sleep(3);
}
/// Codex model for reviewers: REVIEWER_MODEL, where "latest-sol" means the newest gpt-<version>-sol
/// in Codex's model cache (falls back to gpt-6.1-sol if the cache has none).
fn reviewer_model(ctx: &Ctx) -> String {
    if ctx.reviewer_model == "none" {
        return String::new();
    }
    if ctx.reviewer_model != "latest-sol" {
        return ctx.reviewer_model.clone();
    }
    if ctx.reviewer_harness != "codex" {
        return String::new(); // "latest-sol" is a Codex notion; another program names its model in REVIEWER_CMD
    }
    let re = Regex::new(r"^gpt-([0-9]+(?:\.[0-9]+)*)-sol$").unwrap();
    let cache: serde_json::Value = std::fs::read_to_string(home().join(".codex/models_cache.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let mut found: Vec<(Vec<u64>, String)> = cache["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["slug"].as_str().or(m["id"].as_str()))
        .filter_map(|id| re.captures(id).map(|c| (c[1].split('.').filter_map(|n| n.parse().ok()).collect(), id.to_string())))
        .collect();
    found.sort();
    found.pop().map(|(_, id)| id).unwrap_or_else(|| "gpt-6.1-sol".into())
}
/// Last verdict in a branch's review report: ("APPROVED" | "CHANGES", sha).
/// Verdict line: "<branch>@<sha>: APPROVED — …" or "<branch>@<sha>: CHANGES REQUESTED — …"
fn report_verdict(ctx: &Ctx, branch: &str) -> Option<(String, String)> {
    verdict_in(&ctx.report_file(branch), branch).map(|(v, sha, _)| (v, sha))
}
/// The verdict of one review report: APPROVED or CHANGES, the reviewed SHA, and the verdict line.
fn verdict_in(report: &Path, branch: &str) -> Option<(String, String, String)> {
    let body = std::fs::read_to_string(report).ok()?;
    let line = body.lines().rfind(|l| !l.trim().is_empty())?.trim_matches(|c: char| c.is_whitespace() || c == '`' || c == '*');
    let rest = line.strip_prefix(&format!("{branch}@"))?;
    let v = if rest.contains(": APPROVED") {
        "APPROVED"
    } else if rest.contains(": CHANGES REQUESTED") {
        "CHANGES"
    } else {
        return None;
    };
    Some((v.to_string(), rest.split(':').next().unwrap_or("").to_string(), line.to_string()))
}

/// One finished review round of a branch.
pub struct Round {
    pub number: i64,
    pub report: PathBuf,
    pub sha: String,
    pub line: String,
}
/// The review rounds this branch has had, oldest first. A round's report is kept under the SHA it
/// reviewed (`review-<branch>.<sha>.md`); the newest is `review-<branch>.md` until the next review.
/// Reports without a verdict are not rounds, and reports of an earlier branch of the same name are
/// left out by the recorded number of rounds.
pub fn review_rounds(ctx: &Ctx, b: &str) -> Vec<Round> {
    let done = sget(ctx, b, "rounds").parse::<usize>().unwrap_or(0);
    // A branch with a slash (feature/x) has its reports one folder down: reviews/review-feature/x.md.
    let file = ctx.report_file(b);
    let stem = file.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let (current, kept) = (format!("{stem}.md"), format!("{stem}."));
    let mut found: Vec<(std::time::SystemTime, PathBuf, String, String)> = std::fs::read_dir(file.parent().unwrap_or(&ctx.reviews))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let tag = name.strip_prefix(&kept).and_then(|n| n.strip_suffix(".md")).unwrap_or("");
            name == current || (!tag.is_empty() && tag.chars().all(|c| c.is_ascii_hexdigit()))
        })
        .filter_map(|e| {
            let (_, sha, line) = verdict_in(&e.path(), b)?;
            Some((e.metadata().and_then(|m| m.modified()).ok()?, e.path(), sha, line))
        })
        .collect();
    found.sort_by_key(|f| f.0);
    let skip = found.len().saturating_sub(done);
    let first = (done - (found.len() - skip)) as i64 + 1;
    found.into_iter().skip(skip).enumerate().map(|(i, (_, report, sha, line))| Round { number: first + i as i64, report, sha, line }).collect()
}
/// What the Boss reads before it allows another review: the earlier verdicts as one set.
pub fn rounds_note(ctx: &Ctx, b: &str) -> String {
    let rounds = review_rounds(ctx, b);
    let asked = rounds.iter().filter(|r| r.line.contains(": CHANGES REQUESTED")).count();
    if rounds.is_empty() || asked == 0 {
        return String::new();
    }
    let mut note = format!("Review rounds so far: {}, {asked} asked for changes:", rounds.len());
    for r in &rounds {
        note += &format!("\n  round {}: {}", r.number, r.line);
    }
    let last = rounds.last().unwrap();
    let pattern = std::fs::read_to_string(&last.report).unwrap_or_default();
    if let Some(p) = pattern.lines().map(|l| l.trim_matches(|c: char| c.is_whitespace() || c == '*' || c == '`' || c == '-')).find(|l| l.starts_with("Pattern:")) {
        note += &format!("\n  the last reviewer: {p}");
    }
    if asked >= 2 {
        note += &format!("\nBefore you allow round {}: read these as a set. Findings of one kind round after round, or findings caused by the fixes of the round before, mean the approach is wrong and another round will only find the next one. Then do not allow the review: settle with the worker what covers the whole kind (`lf playbook`, feature cycle step 7).", last.number + 1);
    }
    note
}
fn nonblank_tail(screen: &str, n: usize) -> Vec<&str> {
    let lines: Vec<&str> = screen.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].to_vec()
}
fn clip(line: &str) -> String {
    line.chars().take(260).collect()
}
fn has_shells(screen: &str) -> bool {
    let re = Regex::new(r"[0-9]+ shells? still running|· [0-9]+ shells? ·").unwrap();
    nonblank_tail(screen, 4).iter().any(|l| re.is_match(l))
}

/// The number the next review of a branch gets. A review that ended without a verdict (the reviewer
/// crashed or could not start) is not a round: its retry keeps the number and does not use up the limit.
fn next_round(ctx: &Ctx, b: &str) -> i64 {
    let rounds = sget(ctx, b, "rounds").parse::<i64>().unwrap_or(0);
    let last = sget(ctx, b, "review_sha");
    let no_verdict = !last.is_empty() && !report_verdict(ctx, b).is_some_and(|(_, sha)| same_commit(&ctx.repo, &sha, &last));
    if no_verdict && rounds > 0 { rounds } else { rounds + 1 }
}

// ---- verdict ----

/// May this branch be merged right now? (exit code, one line)
///   0 APPROVED  the report approves the branch's current HEAD, and its base did not change the same files since
///   3 STALE     approved, but the base has since changed files this branch changes too: the worker merges
///               the base into the branch, then the new HEAD is reviewed again
///   4 CHANGES   the report for the current HEAD asks for changes
///   5 NONE      no report for the current HEAD (none at all, or it is for an older commit)
/// The base is the branch's own target: BASE, or its feature branch for a slice.
pub fn verdict(ctx: &Ctx, b: &str) -> Res<(i32, String)> {
    if !branch_exists(&ctx.repo, b) {
        bail!("no branch {b}");
    }
    let head = short(ctx, b);
    let base = base_of(ctx, b);
    let Some((v, sha)) = report_verdict(ctx, b).filter(|(_, sha)| same_commit(&ctx.repo, sha, b)) else {
        let other = report_verdict(ctx, b).map(|(_, sha)| format!(" (the report is for {sha})")).unwrap_or_default();
        return Ok((5, format!("NONE — no review report for {b}@{head}{other}")));
    };
    let _ = sha;
    if v == "CHANGES" {
        return Ok((4, format!("CHANGES — {}", ctx.report_file(b).display())));
    }
    let mb = git(&ctx.repo, &["merge-base", &base, b])?;
    if mb != git(&ctx.repo, &["rev-parse", &base])? {
        let names = |to: &str| -> Vec<String> { git(&ctx.repo, &["diff", "--name-only", &mb, to]).unwrap_or_default().lines().map(String::from).collect() };
        let (ours, mut both) = (names(b), names(&base));
        both.retain(|f| ours.contains(f));
        both.sort();
        both.dedup();
        if !both.is_empty() {
            return Ok((3, format!("STALE — {base} changed the same files since the review: {}", both.join(" "))));
        }
    }
    Ok((0, format!("APPROVED — {b}@{head}")))
}
pub fn verdict_cmd(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let (code, line) = verdict(ctx, arg(a, 0, "verdict <branch>")?)?;
    println!("{line}");
    Ok(code)
}

// ---- mkworker ----

/// Start one worker: a worktree from BASE (or from its feature's integration branch, for a slice),
/// COPY and WT_SETUP, its own port from WORKER_PORTS, WORKER_CMD with the worker rules and the task,
/// and its own app space.
/// On any failure before the worker starts, the worktree and the branch are removed again.
pub fn mkworker(ctx: &Ctx, b: &str, n: &str, brief: &Path, launch: Option<Launch>) -> Res<String> {
    let reg = Reg::new(ctx)?;
    // Serialize port/worktree allocation, including direct launcher invocations.
    let _guard = if launch.as_ref().is_some_and(|l| l.locked) { None } else { Some(reg.lock("launch")?) };
    if !brief.is_file() {
        bail!("usage: lf mkworker <branch> <name> <task-file>");
    }
    let resume = launch.as_ref().is_some_and(|l| l.resume);
    let wt = launch.as_ref().filter(|l| l.resume).map(|l| PathBuf::from(&l.worktree)).unwrap_or_else(|| ctx.wt_root.join(b));
    // A slice forks from its feature's integration branch and is merged back into it (task add --into).
    let base = launch.as_ref().map(|l| l.base.clone()).unwrap_or_else(|| ctx.base.clone());
    if base != ctx.base {
        if feature_get(ctx, &base, "phase") != "open" {
            bail!("{base} is not an open feature (lf feature add {base})");
        }
        if !branch_exists(&ctx.repo, &base) {
            bail!("no feature branch {base}");
        }
    }
    // Native ownership is independent of the worktree and its app space.
    let Some(parent) = launch.as_ref().map(|l| l.owner.clone()).or_else(|| env("FB_PARENT")).or_else(|| ctx.boss.clone()) else {
        bail!("no Boss terminal: run from the Boss, or set FB_PARENT to its actual hc address")
    };
    let Some(info) = hc_get(&parent) else { bail!("cannot resolve Boss terminal {parent}") };
    if info["state"] != "live" {
        bail!("Boss terminal {parent} is not live");
    }
    let parent = text(&info, "address");
    if parent.is_empty() {
        bail!("hc did not return the Boss address");
    }
    let space = label_of(&info, "herdr.space");
    if !git_ok(&ctx.repo, &["check-ref-format", "--branch", b]) {
        bail!("bad branch name: {b}");
    }
    if resume {
        if !wt.is_dir() || git(&wt, &["branch", "--show-current"]).unwrap_or_default() != b {
            bail!("resume worktree/branch mismatch");
        }
    } else {
        if branch_exists(&ctx.repo, b) {
            bail!("branch {b} already exists");
        }
        if wt.exists() {
            bail!("{} already exists (left from an earlier run?)", wt.display());
        }
    }
    if live(n) {
        bail!("terminal {n} is already in use");
    }

    // A port no other worker holds and nothing listens on
    let mut port = launch.as_ref().filter(|l| l.resume).map(|l| l.port.clone()).unwrap_or_default();
    if port.is_empty() {
        port = free_port(ctx, &reg)?;
    }

    let task_id = reg.reserve(b, n, brief, &parent, launch.as_ref())?;
    let wts = show(&wt);
    let (mut created, mut attempted, mut started) = (false, false, false);
    let result = (|| -> Res<String> {
        reg.phase(b, "preparing", &[("worktree", &wts), ("port", &port)])?;
        if !resume {
            std::fs::create_dir_all(&ctx.wt_root)?;
            git(&ctx.repo, &["worktree", "add", "-q", "-b", b, &wts, &base])?;
            created = true;
            prepare_wt(ctx, &wt, b)?;
        }
        crate::hints::warnings(ctx).iter().for_each(|w| eprintln!("note: {w}"));
        crate::lessons::warnings(ctx).iter().for_each(|w| eprintln!("note: {w}"));
        let mut rules = render(ctx, "worker.md", &[("BASE", &base), ("BRANCH", b), ("WT", &wts), ("WORKER_PORT", &port)])?;
        if base != ctx.base {
            let limit = if ctx.max_slice_lines > 0 { format!("about {} changed lines", ctx.max_slice_lines) } else { "no fixed number, but small".to_string() };
            rules = format!("{rules}\n\n{}", render(ctx, "slice-worker.md", &[("FEATURE", &base), ("PROJECT_BASE", &ctx.base), ("SLICE_LIMIT", &limit)])?);
        }
        let cli = &ctx.exe;
        let prompt = format!(
            "{rules}\n\n## Native coordinator\n\nYour Boss is hc terminal {parent}. You are a worker in your own worktree and app space, not the Boss. This native parent link does not change the review/merge approval workflow.\n\n\
## Durable task and ownership\n\nTask ID: {task_id}. Your recorded owner is {parent}. Read the ownership and previous reports with: {cli} task show {task_id}\n\
Change only the declared ownership paths. A resumed task keeps the existing checkout and all commits/uncommitted work: inspect first, never reset or recreate it.\n\
Report with one command: {cli} task report {task_id} --state <progress|ready_for_review|question|blocked|failed|approved|changes_requested> --file <report.md>\n\
This saves the report and notifies your Boss. A report is data, not permission to merge. Do not use complete/done for an overall user task. Keep the existing review allowance and SHA-pinned gates.\n\n\
## Task\n\n{}",
            std::fs::read_to_string(brief)?.trim_end()
        );
        std::fs::write(ctx.sent_file(n), "0\n")?; // babysit waits for the first real turn
        mark_reports(ctx, n); // a resumed worker starts from the reports its task already has
        reg.phase(b, "launching", &[("worktree", &wts), ("port", &port)])?;
        attempted = true;
        let labels = [format!("lexa.branch={b}"), format!("lexa.task={task_id}"), format!("lexa.project={}", ctx.proj)];
        let envs = [format!("FB_PROJ={}", ctx.proj), format!("FB_REPO={}", ctx.repo.display()), format!("FB_TASK_HOME={}", ctx.task_home.display())];
        let mut argv = vec!["hc", "run", "--bg", "--parent", &parent, "--outlive-parent", "--keep", "--label", "lexa.role=worker"];
        for l in &labels {
            argv.extend(["--label", l.as_str()]);
        }
        argv.extend(["--name", n, "--cwd", &wts, "env"]);
        argv.extend(envs.iter().map(|s| s.as_str()));
        let command = crate::config::agent_argv(&ctx.worker_cmd, &[("prompt", &prompt)], &[&prompt]);
        argv.extend(refs(&command));
        let ran = run(&argv);
        let t = ran.as_ref().ok().and_then(|o| serde_json::from_str::<serde_json::Value>(&o.out).ok()).map(|v| text(&v, "address")).unwrap_or_default();
        if t.is_empty() {
            let _ = std::fs::remove_file(ctx.sent_file(n));
            bail!("hc did not start the worker's terminal {n}: {}", hc_said(&ran));
        }
        started = true;
        reg.phase(b, "working", &[("terminal", &t), ("worktree", &wts), ("port", &port)])?;
        // A worker resumed in the same checkout goes on with the branch's review rounds; only a new branch starts at 0.
        let rounds = Some(sget(ctx, b, "rounds")).filter(|r| !r.is_empty()).unwrap_or_else(|| "0".into());
        sset(ctx, b, &[("worker", n), ("term", &t), ("parent", &parent), ("wt", &wts), ("port", &port), ("phase", "working"), ("rounds", &rounds),
            ("task", &show(brief)), ("task_id", &task_id), ("base", &base)])?;
        accept_trust(&t); // persisted identity comes first
        if !space.is_empty()
            && let Ok((sid, tid)) = layout::add_space(ctx, &wts, "worker", &t)
                && !sid.is_empty() {
                    label(&t, &sid, &tid, &format!("{b} / worker"));
                }
        Ok(format!("{b} {n} {t} {wts} port {port}"))
    })();
    if result.is_err() && !started {
        if attempted {
            let _ = reg.phase(b, "lost", &[]);
            eprintln!("mkworker: launch outcome uncertain; preserved {wts}. Run `lf task recover` before any retry.");
        } else {
            let _ = reg.phase(b, "failed", &[]);
            if resume {
            } else if !created {
                eprintln!("mkworker: checkout creation was not confirmed; preserved any existing branch/files for inspection");
            } else {
                eprintln!("mkworker: failed, removing {wts} and branch {b}");
                if !git_ok(&ctx.repo, &["worktree", "remove", "--force", &wts]) {
                    let _ = std::fs::remove_dir_all(&wt);
                }
                git_ok(&ctx.repo, &["worktree", "prune"]);
                git_ok(&ctx.repo, &["branch", "-D", b]);
            }
        }
    }
    result
}
pub fn mkworker_cmd(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let usage = "mkworker <branch> <terminal-name> <task-file>";
    println!("{}", mkworker(ctx, arg(a, 0, usage)?, arg(a, 1, usage)?, p(arg(a, 2, usage)?), None)?);
    Ok(0)
}

// ---- messages ----

/// Send a message to an agent (findings for a worker, an answer to its question, a command for the
/// merger) so that `babysit` then waits for the reply turn.
fn send_checked(ctx: &Ctx, t: &str, message: &str) -> Res<()> {
    if !live(t) {
        bail!("{t} is not live");
    }
    if status(t) == "working" {
        bail!("{t} is working right now and nothing was sent; wait for the turn to end (lf babysit {t}), then send it again");
    }
    send_text(ctx, t, message)
}
pub fn send(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let wait = a.iter().any(|x| x == "--babysit");
    let a: Vec<String> = a.iter().filter(|x| *x != "--babysit").cloned().collect();
    if a.len() != 2 {
        bail!("usage: lf send [--babysit] <terminal> <text>");
    }
    // A worker's report arrives before its turn is over, so the answer to it often meets a "working"
    // agent: wait for that turn like `review-ok` does, instead of refusing a message that is due.
    if live(&a[0]) && status(&a[0]) == "working" {
        println!("waiting: {} is still working; the message goes in when its turn ends (up to 2 minutes)", a[0]);
        quiet(&["hc", "wait", &a[0], "--timeout", "120"]);
    }
    send_checked(ctx, &a[0], &a[1])?;
    println!("sent to {}", a[0]);
    if wait {
        return babysit_once(ctx, &a[0]);
    }
    Ok(0)
}

// ---- review ----

/// The Boss allows one review of the branch's current HEAD and tells the worker to start it.
/// The worker then runs `review` itself, which refuses any HEAD the Boss has not allowed.
/// Refuses after MAX_REVIEW_ROUNDS rounds for one branch: ask the user, then pass --force.
pub fn review_ok(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let (force, wait, fresh) = (a.iter().any(|x| x == "--force"), a.iter().any(|x| x == "--babysit"), a.iter().any(|x| x == "--fresh"));
    let a: Vec<String> = a.iter().filter(|x| !["--force", "--babysit", "--fresh"].contains(&x.as_str())).cloned().collect();
    let a = &a[..];
    let b = arg(a, 0, "review-ok [--force] [--fresh] [--babysit] <branch> [note]")?;
    let note = a.get(1).map(|s| s.as_str()).unwrap_or("");
    if !branch_exists(&ctx.repo, b) {
        bail!("no branch {b}");
    }
    let (w, wt) = (sget(ctx, b, "worker"), sget(ctx, b, "wt"));
    if w.is_empty() || !p(&wt).is_dir() {
        bail!("{b} has no worker in state.json (a task start creates one)");
    }
    let d = dirty(p(&wt));
    if !d.is_empty() {
        bail!("{wt} has uncommitted changes; the worker commits first:\n{d}");
    }
    let rounds = next_round(ctx, b);
    if rounds > ctx.max_review_rounds && !force {
        let history = Some(rounds_note(ctx, b)).filter(|h| !h.is_empty()).map(|h| format!("\n{h}")).unwrap_or_default();
        return Err(die(3, format!("{b}: this would be review round {rounds} (limit {}). Tell the user what keeps failing and what will be different in this round; after they agree, run with --force.{history}", ctx.max_review_rounds)));
    }
    let forced = rounds > ctx.max_review_rounds;
    if forced && note.trim().is_empty() {
        bail!("{b}: round {rounds} is past MAX_REVIEW_ROUNDS={}, and a forced round needs its reason as the note: what kept failing and what is different this time. It goes to the worker and the reviewer and stays with the branch: lf review-ok --force {b} \"<the reason>\"", ctx.max_review_rounds);
    }
    let head = short(ctx, b);
    // The note settles how the task is to be read, so it is kept for this and every later review of the
    // branch: the reviewer is a new agent each round and knows only what its prompt says.
    let mut notes = sget(ctx, b, "review_notes");
    if !note.is_empty() {
        let why = if forced { format!(" (allowed past the limit of {})", ctx.max_review_rounds) } else { String::new() };
        notes = format!("{notes}{}- round {rounds}{why}: {note}", if notes.is_empty() { "" } else { "\n" });
    }
    sset(ctx, b, &[("review_ok_sha", &head), ("phase", "review-ok"), ("review_notes", &notes), ("review_fresh", if fresh { "1" } else { "" })])?;
    let mut msg = format!("REVIEW ALLOWED for {b}@{head} (round {rounds}). Start it now as your rules say: {} review", ctx.exe);
    if !note.is_empty() {
        msg += &format!("\nBoss: {note}");
    }
    // A worker is often still finishing the turn in which it reported; wait for that turn instead of refusing.
    if status(&w) == "working" {
        quiet(&["hc", "wait", &w, "--timeout", "120"]);
    }
    if let Err(e) = send_checked(ctx, &w, &msg) {
        // The allowance is recorded and `lf review` already works: say that, not "nothing happened".
        bail!("{b}@{head}: the review is allowed and recorded (round {rounds}), but {w} was not told: {}\nDo not run review-ok again (your note would be kept twice). When its turn ends, tell it: lf send {w} \"REVIEW ALLOWED for {b}@{head}: run `{} review` now\"", e.msg, ctx.exe);
    }
    println!("{b}@{head}: review allowed (round {rounds}), told {w}");
    let kept = notes.lines().count() - usize::from(!note.is_empty());
    if kept > 0 {
        println!("your {kept} earlier note(s) for this branch stay in every reviewer's task; no need to repeat them");
    }
    if wait {
        return babysit_once(ctx, &w);
    }
    match watching(ctx, &w) {
        Some(pid) => println!("{w} is watched by the running `lf babysit` (pid {pid}): it ends only when the worker needs you"),
        None => println!("next: nothing watches {w} now; start `lf babysit {w}` in the background (or use review-ok --babysit)"),
    }
    Ok(0)
}

/// Run by the worker in its own worktree (the branch defaults to the worktree's).
/// Starts a NEW reviewer (REVIEWER_CMD; for Codex with the newest sol model) in the worktree, in a pane right of
/// the worker; a previous reviewer of this branch is closed and the new one takes its pane.
/// Only for a HEAD the Boss allowed with `review-ok`, and only once per allowance.
/// Report: <reviews>/review-<branch>.md (the previous one is kept as review-<branch>.<sha>.md).
pub fn review(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let Some(b) = a.first().cloned().or_else(|| cwd_branch(ctx)) else { bail!("usage: lf review [branch] (run it in the worker's worktree)") };
    let b = b.as_str();
    if !branch_exists(&ctx.repo, b) {
        bail!("no branch {b}");
    }
    let wt = worktree_of(ctx, b);
    if !wt.is_dir() {
        bail!("no worktree {} for {b}", wt.display());
    }
    let wts = show(&wt);
    let head = short(ctx, b);
    let ok = sget(ctx, b, "review_ok_sha");
    if !same_commit(&ctx.repo, &ok, b) {
        let allowed = if ok.is_empty() { String::new() } else { format!(" (allowed: {ok})") };
        bail!("the Boss has not allowed a review of {b}@{head}{allowed}. Report to the Boss that the branch is ready for review and wait.");
    }
    let d = dirty(&wt);
    if !d.is_empty() {
        bail!("uncommitted changes in {wts}; commit them, report to the Boss and wait for a new allowance:\n{d}");
    }
    // Resolve the worker before touching the old reviewer or its report. Never guess from UI focus.
    let w = sget(ctx, b, "term");
    if w.is_empty() {
        bail!("no worker terminal recorded for {b}; cannot attach a native reviewer");
    }
    let Some(info) = hc_get(&w) else { bail!("cannot resolve worker terminal {w}") };
    if info["state"] != "live" {
        bail!("worker terminal {w} is not live");
    }
    let w = text(&info, "address");
    if w.is_empty() {
        bail!("hc did not return the worker address");
    }

    // The task becomes `reviewing` only when a reviewer has the round; here it is only checked.
    let reg = Reg::new(ctx)?;
    reg.can_review(b)?;
    let base = base_of(ctx, b);
    let rounds = next_round(ctx, b);
    // A branch name may be longer than a terminal name, or hold what one cannot (capitals, a slash).
    let name = term_name(&format!("{}review-{b}", ctx.prefix));
    let mut old = sget(ctx, b, "reviewer_term");
    // The reviewer of the round before goes on when it can: it knows what it found and what it
    // already looked at. A new one comes when that one is gone or busy, never finished its round,
    // has served REVIEWER_KEEP_ROUNDS rounds in a row, or the Boss asked for a fresh reader.
    let previous = hc_get(&name);
    let served = sget(ctx, b, "reviewer_rounds").parse::<i64>().unwrap_or(0);
    let last = sget(ctx, b, "review_sha");
    let fresh_why = match &previous {
        None => "",
        Some(_) if sget(ctx, b, "review_fresh") == "1" => "the Boss asked for a fresh reviewer",
        Some(_) if ctx.reviewer_keep_rounds <= 1 => "",
        Some(t) if t["state"] != "live" || crate::tasks::is_shell(t) => "the previous reviewer is gone",
        Some(_) if served < 1 || last.is_empty() || !report_verdict(ctx, b).is_some_and(|(_, sha)| same_commit(&ctx.repo, &sha, &last)) => "the previous reviewer did not finish its round",
        Some(_) if served >= ctx.reviewer_keep_rounds => "the previous reviewer has served its rounds (REVIEWER_KEEP_ROUNDS)",
        // hc calls an agent that ended its turn "done" (or "idle" before its first one).
        Some(_) if !["idle", "done"].contains(&status(&name).as_str()) => "the previous reviewer is busy or blocked",
        Some(_) => "keep",
    };
    let mut kept = fresh_why == "keep";
    let report = ctx.report_file(b);
    if report.is_file() {
        let tag = report_verdict(ctx, b).map(|(_, sha)| sha).filter(|s| !s.is_empty()).unwrap_or_else(|| epoch().to_string());
        // Two rounds on one commit (the Boss changed only the rule): the second report must not
        // replace the first. The name stays `<sha><hex digits>`, which an older binary lists too.
        let mut kept_as = ctx.reviews.join(format!("review-{b}.{tag}.md"));
        let mut n = 0xa;
        while kept_as.exists() {
            kept_as = ctx.reviews.join(format!("review-{b}.{tag}{n:x}.md"));
            n += 1;
        }
        std::fs::rename(&report, kept_as)?;
    }
    let (model, reports) = (reviewer_model(ctx), show(&report));
    let rules = render(ctx, "reviewer.md", &[("BASE", &base), ("REVIEWER", &name)])?;
    let mut task = render(ctx, "review-task.md", &[("BASE", &base), ("BRANCH", b), ("WT", &wts), ("HEAD_SHA", &head), ("REPORT", &reports)])?;
    if base != ctx.base {
        // One slice of a feature: judged against its own brief only.
        let brief = Some(sget(ctx, b, "task")).filter(|s| !s.is_empty()).unwrap_or_else(|| "not recorded".into());
        task = format!("{}\n\n{task}", render(ctx, "slice-review.md", &[("FEATURE", &base), ("BRANCH", b), ("BRIEF", &brief)])?);
    }
    // The reviewer has no port of its own: the branch's port is the worker's, and the same checkout.
    let port = sget(ctx, b, "port");
    if !port.is_empty() {
        task += &format!(
            "\n\nIf this review needs the running app (the project's notes and hints say when; a change to what a user sees usually does): the port of this branch is {port}. If the app already answers there, it is the worker's instance of this same checkout: use it. If nothing listens, start the app on that port yourself, the way the project's notes say, and stop what you started before you finish. Do not judge the branch by the main dev server: it runs {}. If you cannot start the app, cannot reach it, or have no browser tool, do not guess from the code: use what you can reach (the HTTP responses, the rendered HTML) and say in the first line of `Coverage` what you could not open.",
            ctx.base
        );
    }
    // A new reviewer each round, with what the earlier ones found: it checks the fixes first.
    let earlier = review_rounds(ctx, b);
    if let Some(last) = earlier.last() {
        let list: Vec<String> = earlier.iter().map(|r| format!("- round {}: {} — {}", r.number, show(&r.report), r.line)).collect();
        let since = if git_ok(&ctx.repo, &["cat-file", "-e", &format!("{}^{{commit}}", last.sha)]) && !same_commit(&ctx.repo, &last.sha, &head) {
            format!("The last reviewed commit was {}: `git diff {}..{head}` is what the worker changed since.", last.sha, last.sha)
        } else {
            "The branch did not move since the last review.".to_string()
        };
        task += &format!(
            "\n\nThis is review round {rounds} of this branch. Earlier reports, oldest first:\n{}\n{since} Work in this order:\n\
1. Read the earlier reports. Repeat what failed in the last one, step for step, and try the same thing in the other places it applies to, not only the reported example.\n\
2. Try again what the fixes touch: a fix is where the next failure comes from, so the cases next to a fixed one that worked before are worth one more run.\n\
3. Then go through the rest of what the task asks, by your rules. Do not raise again what an earlier round settled or a Boss's note decided.\n\
If a failure of this round is of the same kind as an earlier round's, or is caused by an earlier fix, write one line `Pattern: <what keeps recurring and why>` right above the verdict line. The Boss reads it to change the approach instead of allowing one more round.",
            list.join("\n")
        );
    }
    let notes = sget(ctx, b, "review_notes");
    if !notes.is_empty() {
        task += &format!("\n\nThe Boss's notes for the reviews of this branch. They settle how the task is to be read; judge the branch against them, and do not reopen what they decide:\n{notes}");
    }
    if kept {
        let again = format!("Next round of your review, in this same terminal. You know this branch: use what you found and what you already tried, but judge the result as it is now, not as you remember it. Your rules are the same; the earlier report was moved, write a new one.\n\n{task}");
        if send_text(ctx, &name, &again).is_ok() {
            reg.phase(b, "reviewing", &[])?;
            sset(ctx, b, &[("phase", "review"), ("reviewer", &name), ("review_sha", &head), ("rounds", &rounds.to_string()), ("review_ok_sha", ""), ("reviewer_rounds", &(served + 1).to_string()), ("review_fresh", "")])?;
            println!("{b}@{head} -> {name} (the reviewer of the round before, its round {} of {}; round {rounds}), report {reports}", served + 1, ctx.reviewer_keep_rounds);
            println!("next: `lf wait-review` in the background (not babysit: Codex may stay \"working\" after its report), then read the report");
            return Ok(0);
        }
        kept = false; // it could not be reached: a new reviewer, as before
    }
    // Close the previous reviewer; the new one takes its place in the layout
    if let Some(previous) = &previous {
        if old.is_empty() {
            old = text(previous, "address");
        }
        quiet(&["hc", "kill", &name]);
        quiet(&["hc", "rm", &name]);
    }
    std::fs::write(ctx.sent_file(&name), "0\n")?;
    // --add-dir: the report folder is outside the worktree, the sandbox must let Codex write there
    let (label_branch, prompt, reviews) = (format!("lexa.branch={b}"), format!("{rules}\n\n{task}"), show(&ctx.reviews));
    let envs = [format!("FB_PROJ={}", ctx.proj), format!("FB_REPO={}", ctx.repo.display()), format!("FB_TASK_HOME={}", ctx.task_home.display())];
    let mut argv = vec!["hc", "run", "--bg", "--parent", &w, "--outlive-parent", "--keep", "--label", "lexa.role=reviewer", "--label", &label_branch, "--name", &name, "--cwd", &wts, "env"];
    argv.extend(envs.iter().map(|s| s.as_str()));
    // What each program needs to get the prompt, the model and write access to the report folder.
    let tail: Vec<&str> = match ctx.reviewer_harness.as_str() {
        "codex" => vec!["-m", &model, "--add-dir", &reviews, &prompt],
        // Claude's --add-dir takes several values, so it goes after the prompt.
        "claude" if model.is_empty() => vec![&prompt, "--add-dir", &reviews],
        "claude" => vec!["--model", &model, &prompt, "--add-dir", &reviews],
        _ => vec![&prompt], // any other program: REVIEWER_CMD is complete
    };
    let command = crate::config::agent_argv(&ctx.reviewer_cmd, &[("prompt", &prompt), ("model", &model), ("reviews", &reviews)], &tail);
    argv.extend(refs(&command));
    let ran = run(&argv);
    let t = ran.as_ref().ok().and_then(|o| serde_json::from_str::<serde_json::Value>(&o.out).ok()).map(|v| text(&v, "address")).unwrap_or_default();
    if t.is_empty() {
        let _ = std::fs::remove_file(ctx.sent_file(&name));
        bail!("hc did not start the reviewer's terminal {name}: {}. No review of {b}@{head} is running; the round and the Boss's permission are not used up. A worker reports this to the Boss: lf task report <ID> --state blocked --file <this error>", hc_said(&ran));
    }
    // A wrong REVIEWER_CMD ends the program at once (an option it does not know, a config it refuses).
    // That is not a started review: the round and the Boss's permission stay as they were.
    sleep(2);
    if let Some(said) = ended_at_start(&t) {
        quiet(&["hc", "kill", &t]);
        quiet(&["hc", "rm", &t]);
        let _ = std::fs::remove_file(ctx.sent_file(&name));
        bail!(
            "the reviewer's program ended right after it started: no review of {b}@{head} is running. The round and the Boss's permission are not used up.\n{said}\nIts command is REVIEWER_CMD (`lf status` shows it). The Boss fixes it in .lexa-flow/config.env and approves it with `lf trust`; then run `lf review` again. A worker reports this to the Boss: lf task report <ID> --state blocked --file <what the reviewer printed>"
        );
    }
    reg.phase(b, "reviewing", &[])?;
    sset(ctx, b, &[("phase", "review"), ("reviewer", &name), ("reviewer_term", &t), ("review_sha", &head), ("rounds", &rounds.to_string()), ("review_ok_sha", ""), ("reviewer_rounds", "1"), ("review_fresh", "")])?;

    // Pane: the old reviewer's place, else right of the worker; labels: the worker's space and tab
    let placed = !old.is_empty() && layout::swap(ctx, &old, &t).unwrap_or(false);
    if !placed {
        let _ = layout::add_right(ctx, &w, &t);
    }
    if let Some(worker) = hc_get(&w) {
        let sp = label_of(&worker, "herdr.space");
        if !sp.is_empty() {
            label(&t, &sp, &label_of(&worker, "herdr.tab"), &format!("{b} / review"));
        }
    }
    // Codex asks to trust the new worktree (and remembers the answer in ~/.codex/config.toml)
    accept_trust(&t);
    let who = if model.is_empty() { ctx.reviewer_harness.clone() } else { format!("{} {model}", ctx.reviewer_harness) };
    let why = if kept || fresh_why.is_empty() || fresh_why == "keep" { String::new() } else { format!("; a new reviewer: {fresh_why}") };
    println!("{b}@{head} -> {name} ({t}, {who}, round {rounds}{why}), report {reports}");
    println!("next: `lf wait-review` in the background (not babysit: Codex may stay \"working\" after its report), then read the report");
    Ok(0)
}

/// Run by the worker (in the background) after `review`.
/// Waits for the review's RESULT, not for the reviewer's status: Codex can stay "working" in hc long
/// after it has written its report. Done when the report's verdict line is for the reviewed HEAD.
/// Exit codes: 0 verdict written (prints the verdict line and the report path),
///   2 the reviewer is blocked (prints its screen), 1 it died, finished without a verdict, or timed out.
pub fn wait_review(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let Some(b) = a.first().cloned().or_else(|| cwd_branch(ctx)) else { bail!("usage: lf wait-review [branch] (run it in the worker's worktree)") };
    let (r, sha) = (sget(ctx, &b, "reviewer"), sget(ctx, &b, "review_sha"));
    if r.is_empty() || sha.is_empty() {
        bail!("no review of {b} in progress (`lf review` starts one)");
    }
    let screen = || nonblank_tail(&hc_read(&r, 30), 20).iter().map(|l| clip(l)).collect::<Vec<_>>().join("\n");
    let mut idle = 0;
    for _ in 0..360 {
        // 360 x 15 s = 90 minutes
        if report_verdict(ctx, &b).is_some_and(|(_, rsha)| same_commit(&ctx.repo, &rsha, &sha)) {
            sleep(5); // let the reviewer finish writing the file
            println!("== review of {b}@{sha} finished: {}", verdict(ctx, &b)?.1);
            println!("report: {}", ctx.report_file(&b).display());
            let _ = std::fs::remove_file(ctx.sent_file(&r));
            return Ok(0);
        }
        if !live(&r) {
            println!("== {r} is gone and wrote no verdict for {sha}");
            return Ok(1);
        }
        match status(&r).as_str() {
            "blocked" => {
                println!("== {r} is BLOCKED:\n{}", screen());
                return Ok(2);
            }
            "working" => idle = 0,
            _ => {
                idle += 1;
                if idle >= 8 {
                    println!("== {r} stopped 2 minutes ago without a verdict for {sha}:\n{}", screen());
                    return Ok(1);
                }
            }
        }
        sleep(15);
    }
    println!("== no verdict from {r} after 90 minutes:\n{}", screen());
    Ok(1)
}

// ---- merge ----

fn merger_ready(ctx: &Ctx) -> Res<String> {
    let m = ctx.merger();
    if !live(&m) {
        bail!("{m} is not live (lf team-up starts it)");
    }
    if status(&m) == "working" {
        bail!("{m} is busy with another merge: wait for it (lf babysit {m}) and run this again, or use --wait, which waits its turn");
    }
    Ok(m)
}
/// The merger takes one merge at a time. A `--wait` merge waits its turn behind the others: the lock
/// is held until this command ends, and a merger that is still working is waited for.
fn merger_turn(ctx: &Ctx) -> Res<std::fs::File> {
    let path = ctx.task_home.join("merger.lock");
    let queue = std::fs::OpenOptions::new().create(true).append(true).open(&path)?;
    if queue.try_lock().is_err() {
        println!("waiting: another merge is with the merger; this one is next");
        queue.lock()?;
    }
    let m = ctx.merger();
    let mut told = false;
    for _ in 0..360 {
        if !live(&m) || status(&m) != "working" {
            break;
        }
        if !told {
            println!("waiting: {m} is still working");
            told = true;
        }
        sleep(5);
    }
    Ok(queue)
}
/// The merger merges only into a clean checkout of the base: said here, before it is asked.
fn clean_target(what: &str, wt: &str, base: &str) -> Res<()> {
    let d = dirty(p(wt));
    if !d.is_empty() {
        bail!("not merging {what}: {wt} (the checkout of {base}) has uncommitted or untracked files, and the merger does not merge into it then:\n{d}\nYours: commit them on {base}, ignore them or remove them. The user's own work: leave it as it is and tell them, it is their decision. Then run this again.");
    }
    Ok(())
}
/// Hand an approved branch to the merger, with a fresh merger context.
/// Refuses unless the verdict is APPROVED for the current HEAD. The merger replies MERGED <hash> or NOT MERGED — <reason>.
/// A slice (task add --into <feature>) is merged into its feature branch, in that feature's integration worktree.
/// Waits for a merge the merger was just asked to do, until the merger's turn is over: it runs the
/// project's checks after merging and undoes the merge if they fail, so ancestry alone is not the answer.
/// Then git decides: MERGED if `tip` is in `base`, NOT MERGED otherwise.
fn wait_merged(ctx: &Ctx, m: &str, what: &str, tip: &str, base: &str) -> i32 {
    let since: i64 = std::fs::read_to_string(ctx.sent_file(m)).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(-1);
    let (mut idle, mut over) = (0, false);
    for _ in 0..1440 {
        if !live(m) {
            println!("NOT MERGED — {m} is not live (lf team-up)");
            return 1;
        }
        // Over: a turn newer than our message has ended, or the merger has sat idle for a minute.
        idle = if status(m) == "working" { 0 } else { idle + 1 };
        if (idle >= 2 && turn(m) > since) || idle >= 12 {
            over = true;
            break;
        }
        sleep(5);
    }
    // The merger's line with its wrapped continuation: the screen breaks a long line.
    let said = |mark: &str| {
        let screen = hc_read(m, 0);
        let lines: Vec<&str> = screen.lines().collect();
        let at = lines.iter().rposition(|l| l.contains(mark))?;
        Some(wrapped(&lines[at..]))
    };
    if over && git_ok(&ctx.repo, &["merge-base", "--is-ancestor", tip, base]) {
        println!("MERGED: {what} is in {base} ({})", short(ctx, base));
        if let Some(line) = said("MERGED ") {
            println!("merger: {line}");
        }
        let _ = std::fs::remove_file(ctx.sent_file(m));
        return 0;
    }
    if !over {
        println!("NOT MERGED — {m} is still working after 2 hours; look at it: hc read {m}");
        return 1;
    }
    println!("{}", said("NOT MERGED").unwrap_or_else(|| format!("NOT MERGED — {m} stopped and {what} is not in {base}; read its screen: hc read {m}")));
    1
}

pub fn merge(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let wait = a.iter().any(|x| x == "--wait");
    let a: Vec<String> = a.iter().filter(|x| *x != "--wait").cloned().collect();
    let a = &a[..];
    let b = arg(a, 0, "merge [--wait] <branch>")?;
    let (code, line) = verdict(ctx, b)?;
    if code != 0 {
        bail!("not merging {b}: {line}");
    }
    let base = base_of(ctx, b);
    let twt = target_wt(ctx, &base);
    if twt.is_empty() || !p(&twt).is_dir() {
        bail!("no checkout of {base} to merge {b} into (lf feature list)");
    }
    let _turn = if wait { Some(merger_turn(ctx)?) } else { None };
    let m = merger_ready(ctx)?;
    clean_target(b, &twt, &base)?;
    Reg::new(ctx)?.phase(b, "merging", &[])?;
    let rules = render(ctx, "merger.md", &[("BASE", &base), ("TARGET_WT", &twt)])?;
    reset(&m, &ctx.merger_reset);
    // What the Boss settled during review reaches the merger too: it has no other way to know that
    // something it would warn about (a changelog line left to a later slice) was decided.
    let notes = Some(sget(ctx, b, "review_notes")).filter(|n| !n.is_empty()).map(|n| format!("\n\nWhat the Boss settled for this branch during review (context for your remarks; it changes none of your rules):\n{n}")).unwrap_or_default();
    send_text(ctx, &m, &format!("{rules}\n\nCommand: merge {b} into {base} in {twt} (approved HEAD {}).{notes}", short(ctx, b)))?;
    sset(ctx, b, &[("phase", "merging")])?;
    if wait {
        let tip = commit(&ctx.repo, b);
        let code = wait_merged(ctx, &m, b, &tip, &base);
        // Said here, not only at cleanup: `task accept` starts the slices that wait for this one, and
        // a lesson added after that reaches none of them.
        let rounds = sget(ctx, b, "rounds").parse::<i64>().unwrap_or(0);
        if code == 0 && rounds > 1 {
            println!("{}", crate::lessons::reminder(ctx, &format!("{b} took {rounds} review rounds (when tasks wait for this one, add it before `lf task accept`: they start with the lessons there are at that moment)")));
            sset(ctx, b, &[("lesson_told", "1")])?;
        }
        return Ok(code);
    }
    println!("{b} -> {m}; watch it with `lf babysit {m}`, or use `lf merge --wait` to get MERGED / NOT MERGED");
    Ok(0)
}

/// Stops the standing team (merger, dev server). Workers are not touched: they have cleanup-worker.
pub fn team_down(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let force = a.iter().any(|x| x == "--force");
    let keep_dev = a.iter().any(|x| x == "--keep-dev");
    if let Some(other) = a.iter().find(|x| !["--force", "--keep-dev"].contains(&x.as_str())) {
        bail!("unknown argument {other}\nusage: lf team-down [--force] [--keep-dev]");
    }
    let m = ctx.merger();
    if live(&m) && status(&m) == "working" && !force {
        bail!("{m} is working (a merge may be running): wait for it, or pass --force");
    }
    for name in [m.as_str(), ctx.dev_name.as_str()] {
        if keep_dev && name == ctx.dev_name {
            println!("{name}: kept (--keep-dev); `lf team-down` removes it");
            continue;
        }
        if hc_get(name).is_none() {
            println!("{name}: not there");
            continue;
        }
        quiet(&["hc", "kill", name]);
        quiet(&["hc", "rm", name]);
        let _ = std::fs::remove_file(ctx.sent_file(name));
        println!("{name}: stopped and removed");
    }
    println!("`lf team-up` starts them again; `lf watch --stop` stops the watchdog");
    Ok(0)
}

// ---- feature ----

/// A feature too big for one review is built as small slices on an integration branch.
///   feature add <feature>      the integration branch from BASE, in its own worktree. No agent works there:
///                              slices (task add --into <feature>) fork from it and the merger merges them back.
///   feature list               features, their slices, and whether each feature can be merged
///   feature check <feature>    READY (exit 0) once every slice is merged and the worktree is clean
///   feature merge <feature>    hand a READY feature to the merger: <feature> -> BASE
///   feature cleanup [--abandon] <feature>
///                              remove the integration worktree and branch. Without --abandon the feature must be
///                              merged into BASE; --abandon (only after the user agreed) throws an unmerged
///                              feature away. Clean up its slices first.
pub fn feature(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let usage = "feature add|check <feature> | merge [--wait] <feature> | list | cleanup [--abandon] <feature>";
    let wait = a.iter().any(|x| x == "--wait");
    let a: Vec<String> = a.iter().filter(|x| *x != "--wait").cloned().collect();
    let a = &a[..];
    let reg = Reg::new(ctx)?;
    match arg(a, 0, usage)? {
        "add" => {
            let f = arg(a, 1, usage)?;
            let wt = ctx.wt_root.join(f);
            let wts = show(&wt);
            if !git_ok(&ctx.repo, &["check-ref-format", "--branch", f]) {
                bail!("bad branch name: {f}");
            }
            if f == ctx.base {
                bail!("{f} is the base branch");
            }
            if feature_get(ctx, f, "phase") == "open" {
                bail!("feature {f} already exists");
            }
            if !sget(ctx, f, "worker").is_empty() {
                bail!("a worker already uses the branch {f}");
            }
            reg.feature_name_free(f)?;
            if branch_exists(&ctx.repo, f) {
                bail!("branch {f} already exists");
            }
            if wt.exists() {
                bail!("{wts} already exists (left from an earlier run?)");
            }
            std::fs::create_dir_all(&ctx.wt_root)?;
            git(&ctx.repo, &["worktree", "add", "-q", "-b", f, &wts, &ctx.base])?;
            // The merger runs the project's checks here after every slice.
            let done = prepare_wt(ctx, &wt, f).and_then(|_| state::set(&ctx.features_file, f, &[("wt", &wts), ("base", &ctx.base), ("phase", "open")]));
            if let Err(e) = done {
                eprintln!("feature: failed, removing {wts} and branch {f}");
                if !git_ok(&ctx.repo, &["worktree", "remove", "--force", &wts]) {
                    let _ = std::fs::remove_dir_all(&wt);
                }
                git_ok(&ctx.repo, &["worktree", "prune"]);
                git_ok(&ctx.repo, &["branch", "-D", f]);
                return Err(e);
            }
            println!("{f}: integration branch from {} in {wts}; add slices with `lf task add --into {f}`", ctx.base);
        }
        "list" => println!("{}", serde_json::to_string_pretty(&reg.feature_list()?)?),
        "check" => {
            return Ok(match reg.feature_check(&reg.read()?, arg(a, 1, usage)?) {
                Ok(line) => {
                    println!("READY — {line}");
                    0
                }
                Err(e) => {
                    println!("NOT READY — {}", e.msg);
                    1
                }
            });
        }
        "merge" => {
            let f = arg(a, 1, usage)?;
            if let Err(e) = reg.feature_check(&reg.read()?, f) {
                bail!("not merging {f}: NOT READY — {}", e.msg);
            }
            let _turn = if wait { Some(merger_turn(ctx)?) } else { None };
            let m = merger_ready(ctx)?;
            let rules = render(ctx, "merger.md", &[])?;
            reset(&m, &ctx.merger_reset);
            send_text(ctx, &m, &format!("{rules}\n\nCommand: merge feature {f} into {} in {} (integration worktree {}, tip {}).", ctx.base, ctx.repo.display(), feature_get(ctx, f, "wt"), short(ctx, f)))?;
            if wait {
                let tip = commit(&ctx.repo, f);
                return Ok(wait_merged(ctx, &m, &format!("feature {f}"), &tip, &ctx.base));
            }
            println!("{f} -> {m}; watch it with `lf babysit {m}`, or use `lf feature merge --wait` to get MERGED / NOT MERGED");
        }
        "cleanup" => {
            let abandon = a.get(1).is_some_and(|x| x == "--abandon");
            let f = arg(a, if abandon { 2 } else { 1 }, usage)?;
            if feature_get(ctx, f, "phase") != "open" {
                bail!("{f} is not an open feature");
            }
            let wt = feature_get(ctx, f, "wt");
            // Every check runs before anything is deleted.
            reg.feature_slices_done(f)?;
            if !abandon {
                if branch_exists(&ctx.repo, f) && !git_ok(&ctx.repo, &["merge-base", "--is-ancestor", f, &ctx.base]) {
                    bail!("{f} is not merged into {} (abandon it only with the user's consent: --abandon)", ctx.base);
                }
                if p(&wt).is_dir() {
                    let d = dirty(p(&wt));
                    if !d.is_empty() {
                        bail!("{wt} has uncommitted changes:\n{d}");
                    }
                }
            }
            if p(&wt).is_dir() {
                git(&ctx.repo, &["worktree", "remove", "--force", &wt])?;
            }
            prune_parents(ctx, p(&wt));
            git(&ctx.repo, &["worktree", "prune"])?;
            if branch_exists(&ctx.repo, f) {
                git(&ctx.repo, &["branch", "-D", f])?;
            }
            state::set(&ctx.features_file, f, &[("phase", if abandon { "abandoned" } else { "merged" })])?;
            println!("cleaned up feature {f}");
            if !abandon {
                println!("{}", crate::lessons::reminder(ctx, &format!("the feature {f} is done")));
            }
        }
        _ => bail!("usage: lf {usage}"),
    }
    Ok(0)
}

// ---- cleanup ----

/// Cleans up a worker: its dev server, terminal, its reviewer, app space, worktree, branch.
/// Every check runs before anything is deleted. Without --abandon the branch must be merged into
/// its base and the worktree clean. --abandon (only after the user agreed to throw the work away)
/// deletes an unmerged branch and uncommitted changes too.
pub fn cleanup_worker(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let usage = "cleanup-worker [--abandon] <branch> [terminal-name]";
    let abandon = a.first().is_some_and(|x| x == "--abandon");
    let a = if abandon { &a[1..] } else { a };
    let b = arg(a, 0, usage)?;
    // The worker's terminal is the recorded one. A name on the command line is only a cross-check.
    let mut recorded = sget(ctx, b, "worker");
    if recorded.is_empty() {
        let reg = Reg::new(ctx)?;
        let data = reg.read()?;
        recorded = reg.find(&data, b).ok().map(|id| text(&data["tasks"][id.as_str()], "worker")).unwrap_or_default();
    }
    let named = a.get(1).map(|s| s.as_str()).filter(|s| !s.is_empty());
    if let Some(n) = named.filter(|n| !recorded.is_empty() && recorded != *n) {
        bail!("recorded worker is {recorded}, not {n}; refusing to kill the wrong terminal");
    }
    let n = named.map(String::from).unwrap_or(recorded);
    if n.is_empty() {
        bail!("no worker is recorded for {b}: name its terminal, lf cleanup-worker {b} <terminal-name>");
    }
    let n = n.as_str();
    let wt = worktree_of(ctx, b);
    let wts = show(&wt);
    let base = base_of(ctx, b); // a slice is merged into its feature branch, not into BASE
    if !abandon {
        if branch_exists(&ctx.repo, b) && !git_ok(&ctx.repo, &["merge-base", "--is-ancestor", b, &base]) {
            bail!("{b} is not merged into {base} (abandon it only with the user's consent: --abandon)");
        }
        if wt.is_dir() {
            let d = dirty(&wt);
            if !d.is_empty() {
                bail!("{wts} has uncommitted changes:\n{d}");
            }
        }
    }
    if wt.is_dir() {
        for f in ctx.copy.iter().filter(|f| Path::new(f).file_name().is_some_and(|n| n.to_string_lossy().starts_with(".env"))) {
            if !wt.join(f).is_file() {
                continue;
            }
            let main = env_keys(&ctx.repo.join(f));
            let new: Vec<String> = env_keys(&wt.join(f)).into_iter().filter(|k| !main.contains(k)).collect();
            if new.is_empty() {
                continue;
            }
            if abandon {
                eprintln!("note: the worker's {f} had variables missing from the main one: {} (not moved)", new.join(" "));
            } else {
                bail!("the worker's {f} has variables missing from the main one: {} - move them over (without printing values) and run again", new.join(" "));
            }
        }
    }
    if !abandon {
        Reg::new(ctx)?.require_accepted(b)?;
    }

    // Everything below deletes. The worker's own servers first: listeners on its port whose cwd is inside the worktree.
    let port = sget(ctx, b, "port");
    if !port.is_empty() {
        if !quiet(&["sh", "-c", "command -v lsof"]) {
            if port.parse().is_ok_and(port_busy) {
                eprintln!("note: something still listens on the worker's port {port}; stop it if it is the worker's server");
            }
        } else {
            let pids = run(&["lsof", "-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-t"]).map(|o| o.out).unwrap_or_default();
            for pid in pids.split_whitespace() {
                let cwd = run(&["lsof", "-a", "-p", pid, "-d", "cwd", "-Fn"]).map(|o| o.out).unwrap_or_default();
                let inside = cwd.lines().filter_map(|l| l.strip_prefix('n')).any(|d| Path::new(d).starts_with(&wt));
                if inside && quiet(&["kill", pid]) {
                    println!("stopped pid {pid} on port {port}");
                }
            }
        }
    }
    let reviewer = sget(ctx, b, "reviewer");
    for x in [n, reviewer.as_str()].into_iter().filter(|x| !x.is_empty()) {
        // A babysit that still watches it ends with one line and exit code 0, not as a lost agent.
        let (key, watcher) = (term_key(x), watcher_file(ctx, x));
        let watched = watching(ctx, x);
        let _ = if watched.is_some() { std::fs::write(&watcher, CLEANED) } else { std::fs::remove_file(&watcher) };
        quiet(&["hc", "kill", x]);
        quiet(&["hc", "rm", x]);
        if let Some(pid) = watched {
            // It looks at the marker every 10 seconds: wait for it, so that its end comes with this
            // command and not minutes later as if something new had happened.
            for _ in 0..15 {
                if !quiet(&["kill", "-0", &pid]) {
                    break;
                }
                sleep(1);
            }
            println!("the `lf babysit` of {x} (pid {pid}) ends with this cleanup: one line, exit code 0, nothing to read or do");
        }
        let _ = std::fs::remove_file(ctx.sent_file(&key));
        let _ = std::fs::remove_file(ctx.state.join(format!("reported-{key}")));
    }
    let _ = layout::rm_folder(ctx, &wts);
    if wt.is_dir() {
        git(&ctx.repo, &["worktree", "remove", "--force", &wts])?;
    }
    prune_parents(ctx, &wt);
    git(&ctx.repo, &["worktree", "prune"])?;
    // -D: "merged" was checked against the base above; -d would check against whatever the main checkout has out
    if branch_exists(&ctx.repo, b) {
        git(&ctx.repo, &["branch", "-D", b])?;
    }
    // A branch that needed more than one review is where a lesson for the next worker usually is.
    let rounds = sget(ctx, b, "rounds").parse::<i64>().unwrap_or(0);
    let told = sget(ctx, b, "lesson_told") == "1";
    state::del(&ctx.state_file, b)?;
    println!("cleaned up {b} ({n})");
    if rounds > 1 && !abandon && !told {
        println!("{}", crate::lessons::reminder(ctx, &format!("{b} took {rounds} review rounds")));
    }
    Ok(0)
}

// ---- team ----

/// Start a standing terminal unless it is live. One it recreates takes the old one's place in the layout.
fn start(ctx: &Ctx, name: &str, command: &[&str], space: &str) -> Res<String> {
    if live(name) {
        return Ok(hc_get(name).map(|v| text(&v, "address")).unwrap_or_default());
    }
    let old = hc_get(name).map(|v| text(&v, "address")).unwrap_or_default();
    quiet(&["hc", "rm", name]);
    let repo = show(&ctx.repo);
    let mut argv = vec!["hc", "run", "--bg", "--no-parent", "--outlive-parent", "--keep", "--name", name, "--cwd", &repo];
    argv.extend_from_slice(command);
    let new = run(&argv).ok().and_then(|o| serde_json::from_str::<serde_json::Value>(&o.out).ok()).map(|v| text(&v, "address")).unwrap_or_default();
    if new.is_empty() {
        bail!("hc run did not start {name}");
    }
    if !old.is_empty() && !space.is_empty() {
        let _ = layout::swap(ctx, &old, &new);
    }
    Ok(new)
}
/// Start the project team: the merger (MERGE_TAB tab) and the dev server (DEV_TAB tab).
/// Reviewers are not part of the team: each worker starts a new one per review.
/// Leaves live terminals with the same names alone.
pub fn team_up(ctx: &Ctx, _: &[String]) -> Res<i32> {
    let space = ctx.space();
    if space.is_empty() {
        eprintln!("note: the Boss is not in the Herdr app (no HC_TERMINAL_ID or no herdr.space label). Terminals start without tabs and panes; everything else works the same (normal for a headless run).");
    }
    let rules = render(ctx, "merger.md", &[])?;
    let name = ctx.merger();
    let fresh = !live(&name);
    let envs = [format!("FB_PROJ={}", ctx.proj), format!("FB_REPO={}", ctx.repo.display()), format!("FB_TASK_HOME={}", ctx.task_home.display())];
    let mut command = vec!["env"];
    command.extend(envs.iter().map(|s| s.as_str()));
    let agent = crate::config::agent_argv(&ctx.merger_cmd, &[("prompt", &rules)], &[&rules]);
    command.extend(refs(&agent));
    let merger = start(ctx, &name, &command, &space)?;
    if fresh {
        accept_trust(&merger); // Claude Code may ask to trust the main checkout folder
    }
    let dev_fresh = !ctx.dev_cmd.is_empty() && !live(&ctx.dev_name);
    let dev = if ctx.dev_cmd.is_empty() { String::new() } else { start(ctx, &ctx.dev_name, &refs(&ctx.dev_cmd), &space)? };
    // A terminal that started is not yet a program that runs: a busy port or a wrong option ends it at once.
    let mut ended = vec![];
    if fresh || dev_fresh {
        sleep(2);
        if fresh {
            ended.extend(ended_at_start(&merger).map(|said| format!("the merger {name} ended right after it started (MERGER_CMD; `lf status` shows it).\n{said}")));
        }
        if dev_fresh {
            ended.extend(ended_at_start(&dev).map(|said| {
                format!("the dev server {} ended right after it started (DEV_CMD, port {}).\n{said}\nWhen the port was busy, see what holds it (ss -ltnp). A program that is not this project's stays: give this project's server another port in {} (DEV_PORT, DEV_URL and the port inside DEV_CMD, all three; then `lf trust`) and run `lf restart-dev`.", ctx.dev_name, ctx.dev_port, ctx.home_dir.join("local/config.env").display())
            }));
        }
    }
    if !space.is_empty() {
        let tab = layout::add_tab(ctx, &space, &ctx.merge_tab, &merger)?;
        label(&merger, &space, &tab, &format!("{} / {}", ctx.proj, ctx.merge_tab));
        if !dev.is_empty() {
            let tab = layout::add_tab(ctx, &space, &ctx.dev_tab, &dev)?;
            label(&dev, &space, &tab, &format!("{} / {}", ctx.proj, ctx.dev_tab));
        }
        // A terminal that was alive the whole time but is missing from an existing tab: report it
        let shown = layout::show_all().unwrap_or_default();
        for t in [&merger, &dev].into_iter().filter(|t| !t.is_empty()) {
            if !shown.split_whitespace().any(|x| x == t) {
                eprintln!("note: {t} is not in the layout");
            }
        }
    }
    println!("merger: {merger}  dev: {}", if dev.is_empty() { "-" } else { &dev });
    if !ended.is_empty() {
        bail!("{}", ended.join("\n"));
    }
    Ok(0)
}
/// Restart the BASE dev server in the same place in the layout.
pub fn restart_dev(ctx: &Ctx, _: &[String]) -> Res<i32> {
    if ctx.dev_cmd.is_empty() {
        bail!("DEV_CMD is not set in the project config");
    }
    let previous = hc_get(&ctx.dev_name);
    let old = previous.as_ref().map(|v| text(v, "address")).unwrap_or_default();
    quiet(&["hc", "kill", &ctx.dev_name]);
    quiet(&["hc", "rm", &ctx.dev_name]);
    let repo = show(&ctx.repo);
    let mut argv = vec!["hc", "run", "--bg", "--no-parent", "--outlive-parent", "--keep", "--name", &ctx.dev_name, "--cwd", &repo];
    argv.extend(refs(&ctx.dev_cmd));
    let new = text(&serde_json::from_str::<serde_json::Value>(&must(&argv)?)?, "address");
    if !old.is_empty() {
        let _ = layout::swap(ctx, &old, &new);
    }
    if let Some(v) = previous {
        let sp = label_of(&v, "herdr.space");
        if !sp.is_empty() {
            label(&new, &sp, &label_of(&v, "herdr.tab"), &label_of(&v, "where"));
        }
    }
    println!("{}: {} -> {new}", ctx.dev_name, if old.is_empty() { "-" } else { &old });
    sleep(2);
    if let Some(said) = ended_at_start(&new) {
        bail!("the dev server {} ended right after it started (DEV_CMD, port {}).\n{said}\nWhen the port was busy, see what holds it (ss -ltnp). A program that is not this project's stays: give this project's server another port in {} (DEV_PORT, DEV_URL and the port inside DEV_CMD, all three; then `lf trust`) and run `lf restart-dev` again.", ctx.dev_name, ctx.dev_port, ctx.home_dir.join("local/config.env").display());
    }
    Ok(0)
}

/// Whether a process's command line (`ps -o args=`) is this program, under either of its names, running `watch`.
fn is_watchdog(args: &str) -> bool {
    let name = |path: &str| path.rsplit('/').next().unwrap_or("").to_string();
    let mut words = args.split_whitespace();
    words.next().is_some_and(|program| ["lf", "lexa-flow"].contains(&name(program).as_str())) && words.any(|w| w == "watch")
}

// ---- OpenSpec ----

fn openspec(ctx: &Ctx, args: &[&str]) -> Res<String> {
    let argv = [&["openspec"][..], args].concat();
    let out = exec(&argv, Some(&ctx.repo), None).map_err(|e| fail(format!("cannot run `openspec`: {}; check `openspec --version`", e.msg)))?;
    if !out.ok() {
        let detail = if out.err.trim().is_empty() { out.out.trim() } else { out.err.trim() };
        bail!("`{}` failed (exit {}): {detail}", argv.join(" "), out.code);
    }
    Ok(out.out)
}

/// `openspec archive -y` skips the incomplete-task confirmation too.
pub fn archive_check(ctx: &Ctx, args: &[String]) -> Res<i32> {
    let [name] = args else { bail!("usage: lf archive-check <change>") };
    if !Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap().is_match(name) {
        bail!("use a kebab-case change id: lf archive-check <change>");
    }
    if git(&ctx.repo, &["branch", "--show-current"])? != ctx.base || !git(&ctx.repo, &["status", "--porcelain"])?.is_empty() {
        bail!("need a clean main checkout on {}; inspect `git status` there and leave user work alone", ctx.base);
    }
    if !ctx.repo.join("openspec/changes").join(name).is_dir() || name == "archive" {
        bail!("no active local change {name}; check `openspec list` on {}", ctx.base);
    }
    let list: serde_json::Value = serde_json::from_str(&openspec(ctx, &["list", "--json"])?)
        .map_err(|_| fail("invalid output from `openspec list --json`; check `openspec --version`"))?;
    let change = list["changes"].as_array().and_then(|items| items.iter().find(|c| c["name"] == name.as_str()))
        .ok_or_else(|| fail(format!("{name} missing from `openspec list --json`; check the active changes on {}", ctx.base)))?;
    let total = change["totalTasks"].as_u64().unwrap_or(0);
    if total == 0 || change["completedTasks"].as_u64() != Some(total) {
        bail!("{name}: missing or incomplete tasks; ask the Boss to check openspec/changes/{name}/tasks.md before retrying `lf archive-check {name}`");
    }
    openspec(ctx, &["validate", name, "--type", "change", "--strict"])?;
    println!("READY {name} — {total}/{total} tasks, strict validation passed");
    Ok(0)
}

/// Summary: config, team, workers, worktrees, unarchived changes, unpushed commits.
pub fn status_cmd(ctx: &Ctx, _: &[String]) -> Res<i32> {
    let conf = match (&ctx.conf, &ctx.local_conf) {
        (Some(c), Some(l)) => format!("{} + this machine's {}", c.display(), l.display()),
        (Some(c), None) | (None, Some(c)) => show(c),
        (None, None) => format!("none (`lf playbook config` prints the template for {})", ctx.home_dir.join("config.env").display()),
    };
    println!("Project: {} ({}), base {}, config: {conf}", ctx.proj, ctx.repo.display(), ctx.base);
    println!("Notes: {}", if ctx.notes_file.is_file() { show(&ctx.notes_file) } else { "none".into() });
    println!("Agents: worker {} ({}), reviewer {} ({}), merger {} ({})", ctx.worker_harness, ctx.worker_cmd.join(" "), ctx.reviewer_harness, ctx.reviewer_cmd.join(" "), ctx.merger_harness, ctx.merger_cmd.join(" "));
    config_warnings(ctx).iter().for_each(|w| println!("warning: {w}"));
    // Said at the start, not at the last step: the merger does not merge into a checkout with stray files.
    let stray = dirty(&ctx.repo);
    if !stray.is_empty() {
        println!("warning: the main checkout has uncommitted or untracked files ({}): no merge into {} happens until it is clean. Yours: commit, ignore or remove them. The user's own work: tell them now, it is their decision", stray.lines().map(|l| l.trim()).collect::<Vec<_>>().join("; "), ctx.base);
    }
    println!("Kind: {}", crate::hints::summary(ctx));
    crate::hints::warnings(ctx).iter().for_each(|w| println!("warning: {w}"));
    println!("Lessons: {}", crate::lessons::summary(ctx));
    crate::lessons::warnings(ctx).iter().for_each(|w| println!("warning: {w}"));
    println!("Slicing: {} (SLICE_DEPTH, MAX_SLICE_LINES in the config)", ctx.slicing());
    // config.env, notes.md, lessons.md and hints/ are the project's: a change that is not committed is not kept or shared.
    let changed = git(&ctx.repo, &["status", "--porcelain", "--", ".lexa-flow"]).unwrap_or_default();
    let changed: Vec<&str> = changed.lines().filter_map(|l| l.get(3..)).map(|l| l.trim_matches('"')).collect();
    if !changed.is_empty() {
        println!("Project files: not committed: {} — commit them on {} in the main checkout (`git add .lexa-flow`), they are part of the project", changed.join(", "), ctx.base);
    }
    println!("\n== Project terminals");
    let ls: serde_json::Value = run(&["hc", "ls"]).ok().and_then(|o| serde_json::from_str(&o.out).ok()).unwrap_or_default();
    let (place, wts, repo) = (format!("{} / ", ctx.proj), format!("{}/", ctx.wt_root.display()), show(&ctx.repo));
    for t in ls["terminals"].as_array().into_iter().flatten() {
        let (location, cwd) = (text(t, "where"), text(t, "cwd"));
        // A worker is in its worktree, not under the repository; without the app it has no place label either.
        let ours = cwd.starts_with(&wts) || label_of(t, "lexa.project") == ctx.proj || if location.is_empty() { cwd.starts_with(&repo) } else { location.starts_with(&place) };
        if ours {
            let state = t["status"]["state"].as_str().or(t["status"].as_str()).unwrap_or("-");
            let name = Some(text(t, "name")).filter(|s| !s.is_empty()).unwrap_or_else(|| "-".into());
            println!("{}\t{name}\t{state}\t{}", text(t, "address"), if location.is_empty() { &cwd } else { &location });
        }
    }
    println!("\n== Branches in work (state {})", ctx.state_file.display());
    for (b, e) in state::load(&ctx.state_file)? {
        let v = verdict(ctx, &b).map(|(_, line)| line.split(' ').next().unwrap_or("-").to_string()).unwrap_or_else(|_| "-".into());
        let f = |k: &str, d: &str| Some(text(&e, k)).filter(|s| !s.is_empty()).unwrap_or_else(|| d.to_string());
        println!("{b}\t-> {}\t{}\tworker {} port {}\treviewer {}@{} round {}\tverdict {v}\t{}", f("base", "-"), f("phase", "-"), f("worker", "-"), f("port", "-"), f("reviewer", "-"), f("review_sha", "-"), f("rounds", "0"), f("updated", ""));
    }
    let reg = Reg::new(ctx)?;
    reg.overview()?.iter().for_each(|l| println!("{l}"));
    println!("\n== Worktree\n{}", git(&ctx.repo, &["worktree", "list"]).unwrap_or_default());
    println!("\n== Not merged into {}\n{}", ctx.base, run(&["git", "-C", &repo, "branch", "--no-merged", &ctx.base]).map(|o| o.out.trim_end().to_string()).unwrap_or_default());
    if ctx.repo.join("openspec").is_dir() {
        match openspec(ctx, &["list"]) {
            Ok(list) => println!("\n== OpenSpec changes (to check / in progress)\n{}", list.trim_end()),
            Err(e) => println!("warning: cannot list OpenSpec changes: {}; retry `openspec list` in the main checkout", e.msg),
        }
    }
    if let Ok(up) = git(&ctx.repo, &["rev-list", "--count", &format!("{0}@{{u}}..{0}", ctx.base)]) {
        println!("\n== {} is {up} commits ahead of origin", ctx.base);
    }
    Ok(0)
}

/// A port from WORKER_PORTS that no other worker holds and nothing listens on.
pub fn free_port(ctx: &Ctx, reg: &Reg) -> Res<String> {
    let (lo, hi) = ctx.worker_ports.split_once('-').unwrap_or((&ctx.worker_ports, &ctx.worker_ports));
    let mut taken: Vec<String> = state::load(&ctx.state_file)?.values().map(|v| text(v, "port")).collect();
    taken.extend(reg.ports()?);
    let range = lo.parse::<u16>().unwrap_or(0)..=hi.parse::<u16>().unwrap_or(0);
    match range.into_iter().find(|p| !taken.contains(&p.to_string()) && !port_busy(*p)) {
        Some(p) => Ok(p.to_string()),
        None => bail!("no free port in WORKER_PORTS={}", ctx.worker_ports),
    }
}

// ---- babysit ----

/// Who watches an agent now: the token (`<pid>-<time>`) of the babysit that took it over last.
/// Kept under the terminal's name: one command may call the agent by its name and another by its address.
fn watcher_file(ctx: &Ctx, t: &str) -> PathBuf {
    ctx.state.join(format!("babysit-{}", term_key(t)))
}
/// What `cleanup-worker` leaves in the watcher file: the worker was removed on purpose.
const CLEANED: &str = "cleaned-up";
/// A newer `lf babysit` of the same agent takes it over: the older one ends with exit code 4.
fn take_over(ctx: &Ctx, t: &str) -> String {
    let token = format!("{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let _ = std::fs::create_dir_all(&ctx.state);
    let _ = std::fs::write(watcher_file(ctx, t), &token);
    token
}
/// The pid of the babysit that watches this agent, if that process is still there.
fn watching(ctx: &Ctx, t: &str) -> Option<String> {
    let token = std::fs::read_to_string(watcher_file(ctx, t)).ok()?;
    let pid = token.split('-').next().filter(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))?.to_string();
    if pid == std::process::id().to_string() {
        return None;
    }
    // The process must still be an `lf babysit`: a pid is reused after its process ends.
    let what = std::process::Command::new("ps").args(["-p", &pid, "-o", "args="]).output().ok()?;
    (what.status.success() && String::from_utf8_lossy(&what.stdout).split_whitespace().any(|w| w == "babysit" || w == "--babysit")).then_some(pid)
}
/// `review-ok --babysit` and `send --babysit`: one babysit per agent. When one already watches the
/// agent, a second would only repeat it.
fn babysit_once(ctx: &Ctx, t: &str) -> Res<i32> {
    if let Some(pid) = watching(ctx, t) {
        println!("{t} is already watched by a running `lf babysit` (pid {pid}): it ends only when the agent needs you. No second one was started.");
        return Ok(0);
    }
    babysit(ctx, &[t.to_string()])
}

/// Watches an agent in hc and ends when it needs the Boss, with the tail of its screen.
/// - A worker of a registered task is watched for the whole task: a turn that ended with a report
///   the Boss received is not news (the report is), so babysit goes on to the next turn. It ends when
///   a turn ends without such a report, when the agent is blocked or gone, or when the worker is
///   cleaned up.
/// - Any other agent (the merger, a reviewer, a worker without a task): ends when its turn ends.
/// - If a lexa-flow command just sent the agent something, waits for that newer turn
///   (no instant exit with the previous turn's screen).
/// - Asks the agent to continue when the API connection dropped (status "error", or an API
///   error on the very last lines of the screen); waits out usage limits.
/// - Exit codes: 0 a turn ended and nobody was told what it did (read the tail), or the worker was
///   cleaned up; 2 the agent is blocked (a permission or a question on screen: read it, decide or
///   ask the user); 1 it gave up (gone, too many retries); 4 a newer `lf babysit` took the agent
///   over (nothing to read or do).
pub fn babysit(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let t = arg(a, 0, "babysit <terminal> [lines]")?;
    let lines: usize = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(40);
    let (mut retries, mut limits) = (0, 0);
    // Reports this babysit has already passed over in silence: a later turn needs a newer one.
    let mut passed = 0usize;
    // The terminal's files are found once: the terminal may be gone when they are read again.
    let (sent, reported, watcher) = (ctx.sent_file(&term_key(t)), reported_file(ctx, t), watcher_file(ctx, t));
    // One watcher per agent: a babysit ends quietly once a newer one has taken the agent over.
    let mine = take_over(ctx, t);
    let replaced = || -> Option<i32> {
        match std::fs::read_to_string(&watcher) {
            Ok(now) if now.trim() == CLEANED => {
                println!("== {t}: its worker was cleaned up; this babysit is over, nothing to read or do");
                Some(0)
            }
            Ok(now) if now != mine => {
                println!("== {t}: replaced — a newer `lf babysit` took over this agent; nothing to read or do here");
                Some(4)
            }
            _ => None,
        }
    };
    let out = |code: i32, header: &str, retries: i32| -> Res<i32> {
        println!("== {t}: {header} (turn {}, {retries} resumes)", turn(t));
        let screen = hc_read(t, lines);
        let kept: Vec<&str> = screen.lines().filter(|l| !l.trim().is_empty() && !l.contains(['⣿', '⠿', '⠛'])).collect();
        for l in &kept[kept.len().saturating_sub(lines)..] {
            println!("{}", clip(l));
        }
        if code != 2 {
            let _ = std::fs::remove_file(&sent);
        }
        Ok(code)
    };
    // A message lf sent that the agent has not started on yet: its turn is the one to wait for,
    // up to 3 minutes. Some(code): the agent is gone or this babysit is over.
    let wait_for_sent = || -> Res<Option<i32>> {
        let Some(since) = std::fs::read_to_string(&sent).ok().and_then(|s| s.trim().parse::<i64>().ok()) else { return Ok(None) };
        for _ in 0..90 {
            if turn(t) > since || status(t) == "working" {
                break;
            }
            if let Some(code) = replaced() {
                return Ok(Some(code));
            }
            if !live(t) {
                return out(1, "not live", 0).map(Some);
            }
            sleep(2);
        }
        Ok(None)
    };
    if let Some(code) = wait_for_sent()? {
        return Ok(code);
    }
    let api = Regex::new(r"API Error|stream disconnected|ECONNREFUSED.*(api|anthropic|openai)").unwrap();
    loop {
        quiet(&["hc", "wait", t, "--timeout", "3600"]);
        if let Some(code) = replaced() {
            return Ok(code);
        }
        if !live(t) {
            return out(1, "not live", retries);
        }
        let st = status(t);
        match st.as_str() {
            "working" => continue,
            "blocked" => return out(2, "BLOCKED — waiting for a decision on screen", retries),
            _ => {}
        }
        let screen = hc_read(t, 0);
        let last = nonblank_tail(&screen, 4).join("\n");
        // A Claude agent that ended its turn while its own background task runs (e.g. a worker waiting
        // for its reviewer) is not finished: wait for the turn that task's notification starts.
        if has_shells(&screen) {
            // (A dev server left running would also show here: after 2 hours report anyway.)
            let (tn, mut waited) = (turn(t), 0);
            while turn(t) == tn && status(t) != "working" {
                if let Some(code) = replaced() {
                    return Ok(code);
                }
                if !live(t) {
                    return out(1, "not live", retries);
                }
                waited += 1;
                if waited > 720 {
                    return out(0, "done, background shells still running after 2 h", retries);
                }
                sleep(10);
            }
            continue;
        }
        if last.contains("Usage limit") {
            limits += 1;
            if limits > 24 {
                return out(1, "usage limit for 2 hours, giving up", retries);
            }
            sleep(300);
        } else if st == "error" || api.is_match(&last) {
            retries += 1;
            if retries > 15 {
                return out(1, "too many API retries", retries);
            }
            sleep(30);
        } else {
            // The turn is over. A message that lf sent in the meantime starts the next one: wait for it.
            let pending = std::fs::read_to_string(&sent).ok().and_then(|s| s.trim().parse::<i64>().ok()).is_some_and(|since| turn(t) <= since);
            if pending {
                if let Some(code) = wait_for_sent()? {
                    return Ok(code);
                }
                if status(t) == "working" || std::fs::read_to_string(&sent).ok().and_then(|s| s.trim().parse::<i64>().ok()).is_some_and(|since| turn(t) > since) {
                    continue;
                }
                return out(0, &format!("{st}; a message lf sent it 3 minutes ago did not start a turn"), retries);
            }
            let _ = std::fs::remove_file(&sent);
            // A worker of a task: did this turn tell the Boss what happened?
            let Some((id, made, state, delivered)) = reports_of(ctx, t) else { return out(0, &st, retries) };
            let before: usize = std::fs::read_to_string(&reported).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
            if made <= before.max(passed) || state == "progress" {
                return out(0, &format!("{st}; the turn ended without a report to you ({id}): read the screen below"), retries);
            }
            if !delivered {
                return out(0, &format!("{st}; its report `{state}` did not reach you ({id}): lf task show {id}, then lf task deliver"), retries);
            }
            // The Boss has the report, and that is the news. Go on with the worker's next turn.
            passed = made;
            let (tn, mut idle) = (turn(t), 0);
            loop {
                if let Some(code) = replaced() {
                    return Ok(code);
                }
                if !live(t) {
                    return out(1, "not live", retries);
                }
                if turn(t) != tn || ["working", "blocked", "error"].contains(&status(t).as_str()) {
                    break;
                }
                idle += 1;
                if idle > 2160 {
                    return out(0, &format!("idle for 6 hours since its report `{state}` ({id})"), retries);
                }
                sleep(10);
            }
            continue;
        }
        let _ = send_text(ctx, t, "Your answer was cut off by a dropped API connection. Continue from where you stopped, following the original task. The original task's constraints still apply. Give a brief report at the end.");
        sleep(20);
    }
}

// ---- watch ----

fn idle_min(t: &str) -> i64 {
    let Some(v) = hc_get(t) else { return 0 };
    let Some(ms) = v["status_ms"].as_i64().or(v["created_ms"].as_i64()) else { return 0 };
    (epoch() as i64 * 1000 - ms) / 60000
}
/// A line of an agent's reply with the lines the screen wrapped it into: they follow it directly and
/// start with text, not with a mark of the program's own interface (a tip, a prompt, a frame).
fn wrapped(lines: &[&str]) -> String {
    let mut whole = vec![lines[0].trim()];
    for l in lines[1..].iter().take(3) {
        let t = l.trim();
        if !t.chars().next().is_some_and(|c| c.is_alphanumeric() || "`'\"(".contains(c)) {
            break;
        }
        whole.push(t);
    }
    whole.join(" ").trim_start_matches(|c: char| !c.is_ascii_uppercase()).chars().take(400).collect()
}
/// Last line that matters on an agent's screen (a marker from our roles), for the report.
fn last_mark(t: &str) -> String {
    let re = Regex::new(r"READY FOR REVIEW|REVIEW APPROVED|QUESTION:|NOT MERGED|MERGED [0-9a-f]").unwrap();
    let screen = hc_read(t, 80);
    // A long line is wrapped on the screen: its continuation lines belong to it, up to the next empty one.
    let lines: Vec<&str> = screen.lines().collect();
    let Some(at) = lines.iter().rposition(|l| re.is_match(l)) else { return String::new() };
    wrapped(&lines[at..])
}
/// Same screen as at the previous check while "working"? True after 3 identical screens in a row.
fn stalled(ctx: &Ctx, t: &str) -> bool {
    use sha2::{Digest, Sha256};
    let noise = Regex::new(r"Working \(|esc to interrupt|[0-9]+s •|⏵⏵").unwrap();
    let screen: String = hc_read(t, 25).lines().filter(|l| !noise.is_match(l)).collect::<Vec<_>>().join("\n");
    let hash: String = Sha256::digest(screen.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect();
    let file = ctx.state.join(format!("watch-screen-{t}"));
    let previous = std::fs::read_to_string(&file).unwrap_or_default();
    let mut it = previous.split_whitespace();
    let n = if it.next() == Some(hash.as_str()) { it.next().and_then(|x| x.parse::<i32>().ok()).unwrap_or(0) + 1 } else { 0 };
    let _ = std::fs::write(&file, format!("{hash} {n}\n"));
    n >= 3
}
/// Every current problem as (key, message).
fn problems(ctx: &Ctx, mins: u64) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let mut add = |k: String, m: String| out.push((k, m));
    let m = ctx.merger();
    for (b, e) in state::load(&ctx.state_file).unwrap_or_default() {
        let (w, ph) = (text(&e, "worker"), text(&e, "phase"));
        if w.is_empty() {
            continue;
        }
        if !live(&w) {
            add(format!("{b}:worker-gone"), format!("{b}: worker {w} is gone (phase {ph})"));
            continue;
        }
        let st = status(&w);
        let mut told = false;
        match st.as_str() {
            "blocked" => add(format!("{b}:worker-blocked"), format!("{b}: worker {w} is BLOCKED, waiting for a decision on its screen")),
            "error" => add(format!("{b}:worker-error"), format!("{b}: worker {w} is in error (API?); `lf babysit {w}` resumes it")),
            "working" if stalled(ctx, &w) => add(format!("{b}:worker-stalled"), format!("{b}: worker {w} is \"working\" but its screen has not changed for {} min", 3 * mins)),
            _ => {}
        }
        if ph == "review" {
            let (r, sha) = (text(&e, "reviewer"), text(&e, "review_sha"));
            if let Some((v, _)) = report_verdict(ctx, &b).filter(|(_, rsha)| same_commit(&ctx.repo, rsha, &sha)) {
                if st != "working" && idle_min(&w) >= 5 {
                    told = true;
                    add(format!("{b}:verdict-unread:{sha}"), format!("{b}: review of {sha} is done ({v}) but worker {w} has not picked it up for {} min; tell it with `lf send`", idle_min(&w)));
                }
            } else if !r.is_empty() {
                if !live(&r) {
                    add(format!("{b}:reviewer-gone:{sha}"), format!("{b}: reviewer {r} is gone without a verdict for {sha}"));
                } else {
                    let rst = status(&r);
                    if rst == "blocked" {
                        add(format!("{b}:reviewer-blocked"), format!("{b}: reviewer {r} is BLOCKED (hc read {r})"));
                    }
                    if rst == "working" && stalled(ctx, &r) {
                        add(format!("{b}:reviewer-stalled:{sha}"), format!("{b}: reviewer {r} is \"working\" but its screen has not changed for {} min, no verdict yet", 3 * mins));
                    }
                    if rst != "working" && idle_min(&r) >= 5 {
                        add(format!("{b}:reviewer-noverdict:{sha}"), format!("{b}: reviewer {r} stopped {} min ago without a verdict for {sha}", idle_min(&r)));
                    }
                }
            }
        }
        if ph == "merging" && !git_ok(&ctx.repo, &["merge-base", "--is-ancestor", &b, &base_of(ctx, &b)]) && status(&m) != "working" && idle_min(&m) >= 5 {
            add(format!("{b}:merge-stuck"), format!("{b}: merge not done; merger says: {}", last_mark(&m)));
        }
        if !told && st != "working" && st != "blocked" && !has_shells(&hc_read(&w, 0)) {
            let im = idle_min(&w);
            if im >= 10 {
                add(format!("{b}:worker-idle:{}", turn(&w)), format!("{b}: worker {w} idle for {im} min (phase {ph}). Last: {}", last_mark(&w)));
            }
        }
    }
    if hc_get(&m).is_some() && !live(&m) {
        add("team:merger-gone".into(), format!("merger {m} is gone (`lf team-up` restarts it)"));
    }
    if status(&m) == "blocked" {
        add("team:merger-blocked".into(), format!("merger {m} is BLOCKED (hc read {m})"));
    }
    if !ctx.dev_cmd.is_empty() && !live(&ctx.dev_name) {
        add("team:dev-gone".into(), format!("dev server {} is down (`lf restart-dev`)", ctx.dev_name));
    }
    out
}
/// The Boss's watchdog: run it in the background and restart it after every notification.
///   watch [minutes]   checks the whole project every N minutes (10) and exits only when it finds
///                     a problem it has not reported yet.
///   watch --once      check now and print every current problem (also old ones).
/// A problem: a worker, reviewer, merger or dev server that is gone, blocked or in error; a review
/// verdict the worker has not picked up; a worker idle for 10+ minutes; a merge that did not finish;
/// an agent "working" with a screen that has not changed for 3 checks in a row.
pub fn watch(ctx: &Ctx, a: &[String]) -> Res<i32> {
    let once = a.first().is_some_and(|x| x == "--once");
    let pid_file = ctx.state.join("watch.pid");
    if a.first().is_some_and(|x| x == "--stop") {
        let pid = std::fs::read_to_string(&pid_file).unwrap_or_default().trim().to_string();
        // Only a process that is really this watchdog is stopped: the pid may have been reused.
        let running = || !pid.is_empty() && exec(&["ps", "-p", &pid, "-o", "args="], None, None).map(|o| is_watchdog(&o.out)).unwrap_or(false);
        if running() {
            // Ask first, so the watchdog ends with exit 0 and not as a killed (failed) background command.
            let _ = std::fs::write(ctx.state.join("watch.stop"), "");
            for _ in 0..10 {
                if !running() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            if running() {
                quiet(&["kill", &pid]);
            }
            println!("watchdog stopped (pid {pid})");
        } else {
            println!("no watchdog is running for {}", ctx.proj);
        }
        let _ = std::fs::remove_file(&pid_file);
        let _ = std::fs::remove_file(ctx.state.join("watch.stop"));
        return Ok(0);
    }
    if !once {
        let _ = std::fs::remove_file(ctx.state.join("watch.stop"));
        std::fs::create_dir_all(&ctx.state)?;
        std::fs::write(&pid_file, format!("{}\n", std::process::id()))?;
    }
    let mins: u64 = a.first().and_then(|x| x.parse().ok()).unwrap_or(10);
    if once {
        let found = problems(ctx, mins);
        if found.is_empty() {
            println!("all fine");
        }
        found.iter().for_each(|(_, m)| println!("{m}"));
        return Ok(0);
    }
    let seen_file = ctx.state.join("watch-reported");
    loop {
        let found = problems(ctx, mins);
        let seen: Vec<String> = std::fs::read_to_string(&seen_file).unwrap_or_default().lines().map(String::from).collect();
        // Remember only problems that still exist, so a solved one is reported again if it comes back
        let _ = std::fs::write(&seen_file, found.iter().map(|(k, _)| format!("{k}\n")).collect::<String>());
        if found.iter().any(|(k, _)| !seen.contains(k)) {
            println!("== watch: {} problems in {} (new ones marked *):", date("+%H:%M"), ctx.proj);
            for (k, m) in &found {
                println!("{} {m}", if seen.contains(k) { " " } else { "*" });
            }
            println!("Handle them, then start `lf watch` again in the background.");
            return Ok(0);
        }
        for _ in 0..mins * 20 {
            if ctx.state.join("watch.stop").exists() {
                println!("watchdog stopped on request (lf watch --stop)");
                return Ok(0);
            }
            sleep(3);
        }
    }
}

//! Role templates: `{{VAR}}` placeholders, `{{NOTES}}` for the project notes, `{{LESSONS}}` for what earlier
//! tasks taught, `{{HINTS}}` for the hints
//! of the project's kind (worker and reviewer only; see hints.rs).
//! The built-in texts are compiled in; a file with the same name in `$LEXA_FLOW_ROLES` or
//! `~/.config/lexa-flow/roles/` replaces one for every project.
use crate::bail;
use crate::config::Ctx;
use crate::util::*;
use regex::Regex;

const BUILT_IN: &[(&str, &str)] = &[
    ("worker.md", include_str!("../roles/worker.md")),
    ("reviewer.md", include_str!("../roles/reviewer.md")),
    ("review-task.md", include_str!("../roles/review-task.md")),
    ("merger.md", include_str!("../roles/merger.md")),
    ("slice-worker.md", include_str!("../roles/slice-worker.md")),
    ("slice-review.md", include_str!("../roles/slice-review.md")),
    ("boss.md", include_str!("../roles/boss.md")),
];
/// The Boss's playbook is a role like the others, but printed as it is: no `{{VAR}}` in it is filled in.
const TASKS: &str = include_str!("../TASKS.md");
const CONFIG: &str = include_str!("../config.example.env");
/// What an agent's skill folder gets: a pointer to the playbook, never the playbook itself.
const SKILL: &str = include_str!("../SKILL.md");

/// `lf playbook [boss|tasks|config]`
pub fn playbook(part: Option<&str>) -> Res<String> {
    match part.unwrap_or("boss") {
        "boss" => template("boss.md"),
        "tasks" => Ok(TASKS.to_string()),
        "config" => Ok(CONFIG.to_string()),
        other => Err(fail(format!("no playbook part {other}; use: lf playbook [boss|tasks|config]"))),
    }
}

/// `lf install-skill [--force] [--remove] [--link-claude] [project|agents|DIR]`
/// The program is machine-wide and does nothing until it is called; the skill decides where an agent
/// offers the boss role. By default that is one project only.
pub fn install_skill(args: &[String]) -> Res<String> {
    let force = args.iter().any(|a| a == "--force");
    let remove = args.iter().any(|a| a == "--remove");
    let link = args.iter().any(|a| a == "--link-claude");
    if args.iter().filter(|a| !a.starts_with("--")).count() > 1 || args.iter().any(|a| a.starts_with("--") && !matches!(a.as_str(), "--force" | "--remove" | "--link-claude")) {
        bail!("usage: lf install-skill [--force] [--remove] [--link-claude] [project|agents|DIR]");
    }
    let target = args.iter().find(|a| !a.starts_with("--")).map(|s| s.as_str()).unwrap_or("project");
    let mut repo = None;
    let dir = match target {
        "project" => {
            let Ok(top) = must(&["git", "rev-parse", "--show-toplevel"]) else {
                bail!("not in a git repository: run it in the project that should get the feature boss, or name a target (claude: every project of this user, agents, or a directory)")
            };
            repo = Some(std::path::PathBuf::from(top));
            repo.as_ref().unwrap().join(".agents/skills/lexa-flow")
        }
        "claude" => home().join(".claude/skills/lexa-flow"),
        "agents" => home().join(".agents/skills/lexa-flow"),
        dir => std::path::PathBuf::from(dir),
    };
    let root = match target {
        "project" => repo.clone(),
        "agents" => Some(home()),
        _ if link => bail!("--link-claude needs the project or agents target; use `lf install-skill --link-claude`"),
        _ => None,
    };
    let alias = root.map(|base| base.join(".claude/skills/lexa-flow"));
    let destination = std::path::Path::new("../../.agents/skills/lexa-flow");
    let linked = alias.as_ref().is_some_and(|p| std::fs::read_link(p).as_deref().ok() == Some(destination));
    if link && !remove && !linked && let Some(p) = &alias && p.symlink_metadata().is_ok() {
        bail!("{} already exists; inspect it first or use `lf install-skill` without --link-claude", p.display());
    }
    if dir.is_symlink() {
        bail!("{} is a symlink; use `lf install-skill` on the actual skill directory", dir.display());
    }
    let file = dir.join("SKILL.md");
    let old = std::fs::read_to_string(&file).ok();
    if old.as_ref().is_some_and(|o| !o.contains("name: lexa-flow")) && !force {
        bail!("{} exists and is not a lexa-flow skill; name another directory, or pass --force", file.display());
    }
    if remove {
        if linked && let Some(p) = &alias { std::fs::remove_file(p)?; }
        if old.is_none() {
            return Ok(format!("no lexa-flow skill in {}", dir.display()));
        }
        std::fs::remove_file(&file)?;
        let _ = std::fs::remove_dir(&dir); // only if nothing else is left in it
        return Ok(format!("removed {}: agents no longer offer the feature boss role from there", file.display()));
    }
    let mut note = if old.as_deref() == Some(SKILL) {
        format!("{} is already up to date", file.display())
    } else {
        atomic_write(&file, SKILL.as_bytes())?;
        format!("wrote {}", file.display())
    };
    if link && !linked && let Some(p) = &alias {
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::os::unix::fs::symlink(destination, p)?;
        note += &format!("\nlinked {}", p.display());
    }
    if let Some(repo) = repo {
        // Keep it out of the project's history and out of workers' worktrees: a local ignore, not .gitignore.
        let exclude = repo.join(git(&repo, &["rev-parse", "--git-path", "info/exclude"])?);
        std::fs::create_dir_all(exclude.parent().unwrap())?;
        let current = std::fs::read_to_string(&exclude).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(String::new()) } else { Err(e) })?;
        let mut lines = vec!["/.agents/skills/lexa-flow/"];
        if link || linked { lines.push("/.claude/skills/lexa-flow"); }
        let mut extra = String::new();
        for line in lines {
            if !current.lines().any(|l| l.trim() == line) { extra += &format!("{line}\n"); }
        }
        if !extra.is_empty() {
            use std::io::Write;
            let sep = if current.is_empty() || current.ends_with('\n') { "" } else { "\n" };
            std::fs::OpenOptions::new().create(true).append(true).open(exclude)?.write_all(format!("{sep}{extra}").as_bytes())?;
        }
        note += &format!("\nThe feature boss role is now offered in {} only; other projects are not affected. It is ignored by git locally (.git/info/exclude), so it is not committed and workers' worktrees do not get it.\nUndo: lf install-skill --remove", repo.display());
    } else {
        note += ": every agent that loads skills from there can take the feature boss role";
    }
    if dir.join("scripts").is_dir() {
        note += &format!("\nnote: {} holds the old script version; nothing uses it once workers started from it are done", dir.join("scripts").display());
    }
    Ok(note)
}

fn template(name: &str) -> Res<String> {
    let dirs = [env("LEXA_FLOW_ROLES").map(std::path::PathBuf::from), Some(home().join(".config/lexa-flow/roles"))];
    for dir in dirs.into_iter().flatten() {
        if let Ok(t) = std::fs::read_to_string(dir.join(name)) {
            return Ok(t);
        }
    }
    BUILT_IN.iter().find(|(n, _)| *n == name).map(|(_, t)| t.to_string()).ok_or_else(|| fail(format!("no role template {name}")))
}

/// An unknown `{{VAR}}` is an error, so a typo in a template does not silently become an empty string.
pub fn render(ctx: &Ctx, name: &str, vars: &[(&str, &str)]) -> Res<String> {
    let notes = std::fs::read_to_string(&ctx.notes_file).unwrap_or_default();
    let (repo, cli) = (show(&ctx.repo), ctx.exe.clone());
    let hints = match name {
        "worker.md" => crate::hints::for_role(ctx, "worker"),
        "reviewer.md" => crate::hints::for_role(ctx, "reviewer"),
        _ => String::new(),
    };
    let lessons = match name {
        "worker.md" => crate::lessons::for_role(ctx, "worker"),
        "reviewer.md" => crate::lessons::for_role(ctx, "reviewer"),
        _ => String::new(),
    };
    let mut all: Vec<(&str, &str)> = vec![
        ("PROJ", &ctx.proj), ("REPO", &repo), ("BASE", &ctx.base), ("TARGET_WT", &repo),
        ("DEV_PORT", &ctx.dev_port), ("CLI", &cli), ("NOTES", notes.trim_end()), ("HINTS", &hints), ("LESSONS", &lessons),
    ];
    all.extend_from_slice(vars); // later entries win
    let value = |k: &str| all.iter().rev().find(|(n, _)| *n == k).map(|(_, v)| *v);
    let t = template(name)?;
    let re = Regex::new(r"\{\{(\w+)\}\}").unwrap();
    let mut missing: Vec<&str> = re.captures_iter(&t).map(|c| c.get(1).unwrap().as_str()).filter(|k| value(k).is_none()).collect();
    missing.sort();
    missing.dedup();
    if !missing.is_empty() {
        bail!("{name}: unknown template variables: {}", missing.join(", "));
    }
    Ok(re.replace_all(&t, |c: &regex::Captures| value(&c[1]).unwrap_or("").to_string()).trim_end().to_string())
}

pub fn names() -> Vec<&'static str> {
    BUILT_IN.iter().map(|(n, _)| *n).collect()
}
pub fn built_in(name: &str) -> Option<&'static str> {
    BUILT_IN.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

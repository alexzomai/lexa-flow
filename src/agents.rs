//! Role-independent command templates and optional CLI conventions.
use crate::bail;
use crate::util::*;
use regex::Regex;
use sha2::{Digest, Sha256};

#[derive(Clone)]
pub struct Agent {
    pub role: &'static str,
    pub cmd: Vec<String>,
    pub harness: String,
    pub model: String,
}

impl Agent {
    pub fn new(role: &'static str, mut cmd: Vec<String>, harness: Option<String>, model: String) -> Self {
        let harness = harness.unwrap_or_else(|| {
            if role == "reviewer" && model == "none" { return "other".into(); }
            cmd.iter().find(|a| a.as_str() != "env" && !a.contains('=') && !a.starts_with('-'))
                .and_then(|a| a.rsplit('/').next()).unwrap_or_default().into()
        });
        if cmd.is_empty() && !harness.is_empty() && harness != "other" {
            cmd.push(harness.clone());
            if harness == "opencode" {
                cmd.extend(["mini".into(), "--standalone".into()]);
            }
        }
        Self { role, cmd, harness, model }
    }

    pub fn resolve(mut self) -> Res<Self> {
        let key = self.role.to_uppercase();
        if self.cmd.first().is_none_or(|s| s.is_empty()) {
            bail!("no {} configured: set {key}_HARNESS or {key}_CMD in .lexa-flow/config.env, then run `lf trust`", self.role);
        }
        if self.model == "none" {
            self.model.clear();
        } else if let Some(family) = latest_family(&self.harness, &self.model) {
            self.model = latest_gpt(&self.harness, family, &self.model, &key)?;
        }
        if self.has("{model}") && self.model.is_empty() {
            bail!("{key}_CMD needs {{model}}: set {key}_MODEL or remove the placeholder, then run `lf trust`");
        }
        Ok(self)
    }

    fn has(&self, token: &str) -> bool {
        self.cmd.iter().any(|s| s.contains(token))
    }

    pub fn summary(&self) -> String {
        if self.cmd.is_empty() { return "not configured".into(); }
        let mut line = format!("{} ({})", self.harness, self.cmd.join(" "));
        if !self.model.is_empty() { line += &format!(" model={}", self.model); }
        line
    }

    pub fn fingerprint(&self) -> String {
        let mut hash = Sha256::new();
        for arg in [&self.harness, &self.model].into_iter().chain(&self.cmd) {
            hash.update(arg);
            hash.update([0]);
        }
        format!("{:x}", hash.finalize())
    }

    pub fn argv(&self, prompt: &str, reviews: &str) -> Vec<String> {
        let mut args = self.cmd.clone();
        let explicit = self.has("{prompt}");
        if !self.model.is_empty() && !self.has("{model}") {
            let flag = if matches!(self.harness.as_str(), "opencode" | "codex") { "-m" } else { "--model" };
            if let Some(i) = args.iter().position(|a| matches!(a.as_str(), "-m" | "--model")) {
                if i + 1 < args.len() { args[i+1] = self.model.clone(); }
            } else if let Some(i) = args.iter().position(|a| a.starts_with("--model=")) {
                args[i] = format!("--model={}", self.model);
            } else {
                let i = args.iter().position(|a| a.contains("{prompt}")).unwrap_or(args.len());
                let i = if explicit && i > 0 && args[i-1].starts_with('-') && !args[i-1].contains('=') { i-1 } else { i };
                args.splice(i..i, [flag.into(), self.model.clone()]);
            }
        }
        // Never reinterpret placeholders inside a user's prompt or pass it through a shell.
        let tokens = Regex::new(r"\{(model|prompt|reviews|role)\}").unwrap();
        for arg in &mut args {
            *arg = tokens.replace_all(arg, |c: &regex::Captures| match &c[1] {
                "model" => self.model.as_str(), "prompt" => prompt, "reviews" => reviews, _ => self.role,
            }).into_owned();
        }
        if !explicit {
            let add_dir = self.role == "reviewer" && !self.has("{reviews}") && !self.has("--add-dir");
            if add_dir && self.harness == "codex" { args.extend(["--add-dir".into(), reviews.into()]); }
            if self.harness == "opencode" && !args.iter().any(|a| a == "run") { args.push("--prompt".into()); }
            args.push(prompt.into());
            if add_dir && self.harness == "claude" { args.extend(["--add-dir".into(), reviews.into()]); }
        }
        args
    }
}

pub fn default_reset(harness: &str) -> &'static str {
    match harness {
        "claude" => "/clear",
        "codex" => "/new",
        _ => "",
    }
}

fn latest_family<'a>(harness: &str, model: &'a str) -> Option<&'a str> {
    let id = match harness {
        "codex" if model == "latest-sol" => return Some("sol"),
        "codex" => model,
        "opencode" => model.strip_prefix("openai/").unwrap_or(model),
        _ => return None,
    };
    let family = id.strip_prefix("gpt-")?.strip_suffix("-latest")?;
    matches!(family, "astra" | "sol" | "terra" | "luna").then_some(family)
}

// Resolve before fingerprinting so a new version cannot reuse an old reviewer.
fn latest_gpt(harness: &str, family: &str, alias: &str, key: &str) -> Res<String> {
    let hint = format!("set an exact {key}_MODEL in .lexa-flow/config.env and run `lf trust`");
    let (prefix, ids, source): (&str, Vec<String>, &str) = if harness == "opencode" {
        let Some(list) = run(&["opencode", "models", "--standalone"]).ok().filter(|o| o.ok()) else {
            bail!("{alias}: cannot list models; check `opencode models --standalone` or {hint}");
        };
        ("openai/", list.out.lines().map(|s| s.trim().to_owned()).collect(), "`opencode models --standalone`")
    } else {
        let dir = env("CODEX_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| home().join(".codex"));
        let cache: serde_json::Value = std::fs::read(dir.join("models_cache.json")).ok()
            .and_then(|s| serde_json::from_slice(&s).ok()).unwrap_or_default();
        let ids = cache["models"].as_array().into_iter().flatten()
            .filter(|m| m["visibility"] != "hide")
            .filter_map(|m| m["slug"].as_str().or(m["id"].as_str()).map(String::from)).collect();
        ("", ids, "Codex models_cache.json")
    };
    let re = Regex::new(&format!(r"^{prefix}gpt-([0-9]+(?:\.[0-9]+)*)-{family}$")).unwrap();
    ids.into_iter().filter_map(|id| {
        let version = re.captures(&id)?[1].split('.').map(str::parse::<u64>).collect::<Result<Vec<_>, _>>().ok()?;
        Some((version, id))
    }).max().map(|(_, id)| id)
        .ok_or_else(|| fail(format!("{alias}: no matching cached model in {source}; {hint}")))
}

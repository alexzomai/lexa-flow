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
        } else if self.model == "latest-sol" && self.harness == "codex" {
            self.model = latest_sol()?;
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

// Compatibility for projects explicitly opting into this model selector.
fn latest_sol() -> Res<String> {
    let re = Regex::new(r"^gpt-([0-9]+(?:\.[0-9]+)*)-sol$").unwrap();
    let cache: serde_json::Value = std::fs::read_to_string(home().join(".codex/models_cache.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    cache["models"].as_array().into_iter().flatten()
        .filter_map(|m| m["slug"].as_str().or(m["id"].as_str()))
        .filter_map(|id| re.captures(id).map(|c| (c[1].split('.').filter_map(|n| n.parse::<u64>().ok()).collect::<Vec<_>>(), id)))
        .max().map(|(_, id)| id.to_string())
        .ok_or_else(|| fail("latest-sol: no matching cached model; set an explicit role model in .lexa-flow/config.env and run `lf trust`"))
}

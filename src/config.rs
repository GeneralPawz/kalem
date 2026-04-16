//! Project configuration read from `veri-kalem.toml` (ADR-007).
//!
//! @problem Different projects have different mixes of research and
//! presentation code. A one-size-fits-all lint rule either harasses
//! UI-heavy projects or waives discipline for tool-only ones.
//!
//! @contribution `Config`: a small TOML-backed struct that resolves
//! `LintMode` per file path via ordered glob rules. Absence of a
//! config file produces a sensible default (`optin` everywhere).
//!
//! @invariant The resolution order is: first matching glob in
//! declaration order → `default` → `Optin`. This makes config files
//! reviewable top-to-bottom without hidden precedence rules.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use globset::{Glob, GlobMatcher};
use serde::Deserialize;

/// Per-file lint scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LintMode {
    /// File must carry `@problem` and one of `@contribution` / `@research`.
    Strict,
    /// If any `@`-tag is present, strict rules apply; otherwise skip.
    #[default]
    Optin,
    /// File is neither extracted nor linted.
    Ignore,
}

#[derive(Debug, Deserialize, Default)]
struct RawConfig {
    #[serde(default)]
    lint: RawLint,
}

#[derive(Debug, Deserialize, Default)]
struct RawLint {
    #[serde(default)]
    default: Option<LintMode>,
    #[serde(default)]
    paths: Vec<RawPathRule>,
}

#[derive(Debug, Deserialize)]
struct RawPathRule {
    glob: String,
    mode: LintMode,
}

/// Compiled glob rule.
#[derive(Debug)]
struct PathRule {
    matcher: GlobMatcher,
    mode: LintMode,
}

/// Resolved project configuration.
#[derive(Debug, Default)]
pub struct Config {
    default_mode: LintMode,
    path_rules: Vec<PathRule>,
}

impl Config {
    /// Load configuration from `veri-kalem.toml` in `root`, or return
    /// default if the file is absent. Errors only on malformed TOML.
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("veri-kalem.toml");
        if !path.exists() {
            return Ok(Self::default());
        }
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        let raw: RawConfig =
            toml::from_str(&text).with_context(|| format!("parse {}", path.display()))?;

        let default_mode = raw.lint.default.unwrap_or_default();
        let mut path_rules = Vec::with_capacity(raw.lint.paths.len());
        for rule in raw.lint.paths {
            let matcher = Glob::new(&rule.glob)
                .with_context(|| format!("invalid glob: {}", rule.glob))?
                .compile_matcher();
            path_rules.push(PathRule {
                matcher,
                mode: rule.mode,
            });
        }
        Ok(Self {
            default_mode,
            path_rules,
        })
    }

    /// Resolve the lint mode for a given relative path.
    ///
    /// @invariant First matching rule wins. Rules are tried in
    /// declaration order; a file not matching any rule falls through
    /// to `default_mode`.
    pub fn mode_for(&self, path: &Path) -> LintMode {
        for rule in &self.path_rules {
            if rule.matcher.is_match(path) {
                return rule.mode;
            }
        }
        self.default_mode
    }

    /// Construct a config with an explicit default and no rules —
    /// useful for tests and for overriding via CLI flags in the
    /// future.
    pub fn with_default(mode: LintMode) -> Self {
        Self {
            default_mode: mode,
            path_rules: Vec::new(),
        }
    }
}

/// Convenience: locate the nearest `veri-kalem.toml` upward from
/// `start`. Returns the directory containing the file, or `start`
/// itself if none found.
pub fn find_project_root(start: &Path) -> PathBuf {
    let mut cur = start.to_path_buf();
    loop {
        if cur.join("veri-kalem.toml").exists() {
            return cur;
        }
        if !cur.pop() {
            return start.to_path_buf();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_mode_is_optin() {
        let c = Config::default();
        assert_eq!(c.mode_for(Path::new("any.rs")), LintMode::Optin);
    }

    #[test]
    fn first_rule_wins() {
        let tmp = std::env::temp_dir().join(format!("vk-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(
            tmp.join("veri-kalem.toml"),
            r#"
[lint]
default = "optin"

[[lint.paths]]
glob = "src/**/*.rs"
mode = "strict"

[[lint.paths]]
glob = "ui/**/*"
mode = "ignore"
"#,
        )
        .unwrap();
        let c = Config::load(&tmp).unwrap();
        assert_eq!(c.mode_for(Path::new("src/lib.rs")), LintMode::Strict);
        assert_eq!(c.mode_for(Path::new("ui/Button.svelte")), LintMode::Ignore);
        assert_eq!(c.mode_for(Path::new("misc/notes.md")), LintMode::Optin);
    }
}

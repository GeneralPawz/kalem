//! Concrete implementations of the three CLI verbs.
//!
//! @problem Without a single orchestration point, every CLI command
//! would re-implement the wiring of parsers, config, and writers.
//! That duplication is the most common source of drift between
//! `extract` and `lint` behaviour.
//!
//! @contribution `runner`: one async function per verb, sharing the
//! `Corpus` type, the same parser modules, and the same
//! `veri-kalem.toml` resolution (ADR-007).
//!
//! @invariant `run_extract` is idempotent: invoking it twice on an
//! unchanged source tree with the same config produces byte-identical
//! YAML output. This property is what makes the GitHub Action's
//! release step reproducible.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{bail, Context, Result};

use crate::config::{self as cfg, Config, LintMode};
use crate::extraction::{self, adr_parser, commit_parser, yaml_parser};
use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;
use crate::projection::target_by_name;

pub struct ExtractInputs {
    pub source: Option<PathBuf>,
    pub adrs: Option<PathBuf>,
    pub commits: Option<PathBuf>,
    pub hypotheses: Option<PathBuf>,
    pub refs: Option<PathBuf>,
    pub output: PathBuf,
}

pub async fn run_extract(inputs: ExtractInputs) -> Result<()> {
    let mut corpus = Corpus::new();
    let seed = inputs
        .commits
        .clone()
        .or_else(|| inputs.source.clone())
        .unwrap_or_else(|| PathBuf::from("."));
    let project_root =
        cfg::find_project_root(&seed.canonicalize().unwrap_or_else(|_| seed.clone()));
    let config = Config::load(&project_root).unwrap_or_default();

    if let Some(src) = inputs.source.as_ref() {
        let anns = extraction::parse_source_tree(src, &config, &project_root)
            .with_context(|| format!("source parser failed on {}", src.display()))?;
        corpus.annotations.extend(anns);
    }
    if let Some(adrs) = inputs.adrs.as_ref() {
        let anns = adr_parser::parse_tree(adrs)
            .with_context(|| format!("adr parser failed on {}", adrs.display()))?;
        corpus.annotations.extend(anns);
    }
    if let Some(repo) = inputs.commits.as_ref() {
        let result =
            commit_parser::parse_repo(repo).unwrap_or_else(|_| commit_parser::CommitParseResult {
                annotations: Vec::new(),
                commits: Vec::new(),
            });
        corpus.annotations.extend(result.annotations);
        corpus.commits.extend(result.commits);
    }
    if let Some(h) = inputs.hypotheses.as_ref() {
        let (hyps, anns) = yaml_parser::parse_file(h)
            .with_context(|| format!("hypotheses parser failed on {}", h.display()))?;
        corpus.hypotheses.extend(hyps);
        corpus.annotations.extend(anns);
    }
    if let Some(_refs) = inputs.refs.as_ref() {
        // BibTeX parsing is intentionally minimal at this stage; refs
        // are referenced by key only and resolved by Quarto/Pandoc at
        // render time.
    }

    let yaml = serde_yaml::to_string(&corpus).context("serialise corpus")?;
    std::fs::write(&inputs.output, yaml)
        .with_context(|| format!("write {}", inputs.output.display()))?;
    println!(
        "veri-kalem: wrote {} annotations to {}",
        corpus.len(),
        inputs.output.display()
    );
    Ok(())
}

pub async fn run_lint(strict_cli: bool, source: PathBuf, adrs: Option<PathBuf>) -> Result<()> {
    let project_root =
        cfg::find_project_root(&source.canonicalize().unwrap_or_else(|_| source.clone()));
    let config = Config::load(&project_root).unwrap_or_default();

    // We need per-file groupings with original paths so that the
    // config's glob matcher can decide each file's mode.
    let mut per_file: BTreeMap<PathBuf, Vec<AnnotationKind>> = BTreeMap::new();
    let mut seen_files: BTreeMap<PathBuf, ()> = BTreeMap::new();

    // Walk the source tree once; record every file seen (even if it
    // carries zero annotations) so that strict-mode files without any
    // tags are caught as violations.
    for entry in walkdir::WalkDir::new(&source)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if extraction::language::language_for(path).is_none() {
            continue;
        }
        // Glob rules in veri-kalem.toml are written relative to the
        // project root (e.g. `src/**/*.rs`), so we resolve the file
        // path against `project_root` rather than `source`.
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let rel = extraction::relative_to(&canonical, &project_root);
        if config.mode_for(&rel) == LintMode::Ignore {
            continue;
        }
        seen_files.insert(rel.clone(), ());
        let anns = extraction::parse_source_file(path).unwrap_or_default();
        per_file
            .entry(rel)
            .or_default()
            .extend(anns.into_iter().map(|a| a.kind));
    }

    // ADRs: only counted for lint reporting, not required to be
    // annotated.
    let mut adr_count = 0;
    if let Some(a) = adrs.as_ref() {
        adr_count = adr_parser::parse_tree(a)?.len();
    }

    let mut violations: Vec<String> = Vec::new();
    for path in seen_files.keys() {
        let mode = config.mode_for(path);
        let kinds = per_file.get(path).cloned().unwrap_or_default();
        let has_any = !kinds.is_empty();
        let has_problem = kinds.iter().any(|k| matches!(k, AnnotationKind::Problem));
        let has_claim = kinds
            .iter()
            .any(|k| matches!(k, AnnotationKind::Research | AnnotationKind::Contribution));

        let complete = has_problem && has_claim;
        let violates = match mode {
            LintMode::Ignore => false,
            LintMode::Strict => !complete,
            LintMode::Optin => has_any && !complete,
        };
        if violates {
            violations.push(format!(
                "{}: [{mode:?}] missing @problem and one of (@contribution|@research)",
                path.display()
            ));
        }
    }

    if !violations.is_empty() {
        for v in &violations {
            eprintln!("lint: {v}");
        }
        if strict_cli {
            bail!("lint failed: {} violation(s)", violations.len());
        }
    }
    let total: usize = per_file.values().map(|v| v.len()).sum();
    println!(
        "veri-kalem lint: {total} annotations checked ({} files, {} ADR annotations)",
        seen_files.len(),
        adr_count
    );
    Ok(())
}

pub async fn run_render(corpus: PathBuf, target: String, output: PathBuf) -> Result<()> {
    let yaml =
        std::fs::read_to_string(&corpus).with_context(|| format!("read {}", corpus.display()))?;
    let corpus: Corpus = serde_yaml::from_str(&yaml).context("parse corpus yaml")?;
    let Some(t) = target_by_name(&target) else {
        bail!("unknown target: {target}");
    };
    let body = t.render(&corpus)?;
    std::fs::write(&output, body).with_context(|| format!("write {}", output.display()))?;
    println!("veri-kalem: rendered {} to {}", t.name(), output.display());
    Ok(())
}

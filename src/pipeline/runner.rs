//! Concrete implementations of the three CLI verbs.
//!
//! @problem Without a single orchestration point, every CLI command
//! would re-implement the wiring of parsers and writers. That
//! duplication is the most common source of drift between `extract`
//! and `lint` behaviour.
//!
//! @contribution `runner`: one async function per verb, sharing the
//! `Corpus` type and the same parser modules.
//!
//! @invariant `run_extract` is idempotent: invoking it twice on an
//! unchanged source tree produces byte-identical YAML output. This
//! property is what makes the GitHub Action's release step
//! reproducible.

use std::path::PathBuf;

use anyhow::{bail, Context, Result};

use crate::extraction::{adr_parser, commit_parser, rust_parser, yaml_parser};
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

    if let Some(src) = inputs.source.as_ref() {
        let anns = rust_parser::parse_tree(src)
            .with_context(|| format!("rust parser failed on {}", src.display()))?;
        corpus.annotations.extend(anns);
    }
    if let Some(adrs) = inputs.adrs.as_ref() {
        let anns = adr_parser::parse_tree(adrs)
            .with_context(|| format!("adr parser failed on {}", adrs.display()))?;
        corpus.annotations.extend(anns);
    }
    if let Some(repo) = inputs.commits.as_ref() {
        let result = commit_parser::parse_repo(repo).unwrap_or_else(|_| {
            commit_parser::CommitParseResult {
                annotations: Vec::new(),
                commits: Vec::new(),
            }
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

pub async fn run_lint(strict: bool, source: PathBuf, adrs: Option<PathBuf>) -> Result<()> {
    let mut anns = rust_parser::parse_tree(&source)?;
    if let Some(a) = adrs.as_ref() {
        anns.extend(adr_parser::parse_tree(a)?);
    }

    // Group annotations by file and require at least one @problem and
    // one of @research|@contribution per public Rust module file.
    let mut by_file: std::collections::BTreeMap<String, Vec<AnnotationKind>> =
        Default::default();
    for a in &anns {
        by_file
            .entry(a.source.path.clone())
            .or_default()
            .push(a.kind);
    }

    let mut violations: Vec<String> = Vec::new();
    for (file, kinds) in &by_file {
        if !file.ends_with(".rs") {
            continue;
        }
        let has_problem = kinds.iter().any(|k| matches!(k, AnnotationKind::Problem));
        let has_claim = kinds.iter().any(|k| {
            matches!(
                k,
                AnnotationKind::Research | AnnotationKind::Contribution
            )
        });
        if !(has_problem && has_claim) {
            violations.push(format!(
                "{file}: missing @problem and one of (@contribution|@research)"
            ));
        }
    }

    if !violations.is_empty() {
        for v in &violations {
            eprintln!("lint: {v}");
        }
        if strict {
            bail!("lint failed: {} violation(s)", violations.len());
        }
    }
    println!("veri-kalem lint: {} annotations checked", anns.len());
    Ok(())
}

pub async fn run_render(corpus: PathBuf, target: String, output: PathBuf) -> Result<()> {
    let yaml = std::fs::read_to_string(&corpus)
        .with_context(|| format!("read {}", corpus.display()))?;
    let corpus: Corpus = serde_yaml::from_str(&yaml).context("parse corpus yaml")?;
    let Some(t) = target_by_name(&target) else {
        bail!("unknown target: {target}");
    };
    let body = t.render(&corpus)?;
    std::fs::write(&output, body)
        .with_context(|| format!("write {}", output.display()))?;
    println!("veri-kalem: rendered {} to {}", t.name(), output.display());
    Ok(())
}

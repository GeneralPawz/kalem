//! Extraction: read annotations from source artifacts into a Corpus.
//!
//! @problem Scientific provenance lives in many file formats — Rust
//! source, Python docstrings, JSDoc, Go comments, Markdown ADRs, YAML
//! hypothesis logs, Git commit trailers. A single extractor must walk
//! all of them and yield one uniform `Annotation` stream.
//!
//! @contribution A modular extraction layer: one `Language` impl per
//! source language (ADR-006), one parser per auxiliary artifact
//! (ADRs, commits, hypotheses). All share the same `Annotation`
//! output.
//!
//! @tradeoff Each language stripper is regex / line-prefix driven,
//! not AST-based. This loses some precision (e.g. annotations inside
//! string literals are matched) in exchange for not depending on a
//! frontend for every supported language. The linter catches false
//! matches before they enter the corpus.
//!
//! @cite{nygard2011adr}

pub mod adr_parser;
pub mod commit_parser;
pub mod language;
pub mod yaml_parser;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use regex::Regex;
use walkdir::WalkDir;

use crate::config::{Config, LintMode};
use crate::model::annotation::{Annotation, AnnotationKind, SourceLocation};

/// Extract every `@keyword` annotation from a generic block of text.
///
/// @invariant The same regex is shared by every language stripper so
/// that adding a new annotation kind in `AnnotationKind::from_token`
/// immediately propagates everywhere.
pub(crate) fn parse_annotations_from_text(
    text: &str,
    path: &Path,
    line_offset: usize,
) -> Vec<Annotation> {
    // @tradeoff Capturing trailing content as "until end of line" is
    // a deliberate simplification: multi-line annotations are
    // re-joined by strippers that remove comment prefixes before
    // calling this function.
    let kw = Regex::new(r"@(\w+)([^\n@]*)").expect("static regex");
    let cite = Regex::new(r"@cite\{([^}]+)\}").expect("static regex");

    let mut out = Vec::new();
    for (line_idx, line) in text.lines().enumerate() {
        for cap in kw.captures_iter(line) {
            let token = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            if token == "cite" {
                continue;
            }
            let Some(kind) = AnnotationKind::from_token(token) else {
                continue;
            };
            let content = cap
                .get(2)
                .map(|m| m.as_str().trim().to_string())
                .unwrap_or_default();
            let citations = cite
                .captures_iter(line)
                .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
                .collect();
            out.push(Annotation {
                kind,
                content,
                source: SourceLocation {
                    path: path.to_string_lossy().into_owned(),
                    line_start: line_offset + line_idx + 1,
                    line_end: line_offset + line_idx + 1,
                },
                citations,
            });
        }
    }
    out
}

/// Parse a single source file using the appropriate language stripper.
///
/// Returns `Ok(Vec::new())` if the file extension is not recognised,
/// or if the file cannot be read.
pub fn parse_source_file(path: &Path) -> Result<Vec<Annotation>> {
    let Some(lang) = language::language_for(path) else {
        return Ok(Vec::new());
    };
    let text = fs::read_to_string(path)?;
    let mut annotations = Vec::new();
    for (block, offset) in lang.extract_doc_blocks(&text) {
        annotations.extend(parse_annotations_from_text(&block, path, offset));
    }
    Ok(annotations)
}

/// Walk a source tree, dispatching each file to its language-specific
/// stripper. Files under `Ignore`-mode globs are skipped.
///
/// `project_root` is the directory containing `veri-kalem.toml`. Glob
/// rules are matched against paths relative to that root.
pub fn parse_source_tree(
    root: &Path,
    config: &Config,
    project_root: &Path,
) -> Result<Vec<Annotation>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let rel = relative_to(&canonical, project_root);
        if config.mode_for(&rel) == LintMode::Ignore {
            continue;
        }
        out.extend(parse_source_file(path)?);
    }
    Ok(out)
}

/// Return `path` expressed relative to `base`, or `path` itself if
/// it is not a descendant of `base`.
pub(crate) fn relative_to(path: &Path, base: &Path) -> PathBuf {
    path.strip_prefix(base)
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|_| path.to_path_buf())
}

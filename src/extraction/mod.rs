//! Extraction: read annotations from source artifacts into a Corpus.
//!
//! @problem Scientific provenance lives in many file formats — Rust
//! source, Markdown ADRs, YAML hypothesis logs, Git commit trailers.
//! A single extractor must walk all of them and yield one uniform
//! `Annotation` stream.
//!
//! @contribution A modular extraction layer: one parser per artifact
//! type, a shared `Annotation` output. New artifact types (e.g. Python
//! docstrings) can be added without touching the model or projection.
//!
//! @tradeoff Each parser is regex-based, not AST-based. This loses
//! some precision (e.g. annotations inside string literals are matched)
//! in exchange for not depending on a Rust frontend like `syn`. The
//! linter (`veri-kalem lint`) is responsible for catching false matches
//! before they enter the corpus.
//!
//! @cite{nygard2011adr}

pub mod adr_parser;
pub mod commit_parser;
pub mod rust_parser;
pub mod yaml_parser;

use std::path::Path;

use anyhow::Result;
use regex::Regex;

use crate::model::annotation::{Annotation, AnnotationKind, SourceLocation};

/// Extract every `@keyword` annotation from a generic block of text.
///
/// @invariant The same regex is shared by all parsers so that adding a
/// new annotation kind in `AnnotationKind::from_token` immediately
/// propagates everywhere.
pub(crate) fn parse_annotations_from_text(
    text: &str,
    path: &Path,
    line_offset: usize,
) -> Vec<Annotation> {
    // @tradeoff Capturing the trailing content as "until end of line"
    // is a deliberate simplification: multi-line annotations are
    // re-joined by parsers that strip comment prefixes before calling
    // this function.
    let kw = Regex::new(r"@(\w+)([^\n@]*)").expect("static regex");
    let cite = Regex::new(r"@cite\{([^}]+)\}").expect("static regex");

    let mut out = Vec::new();
    for (line_idx, line) in text.lines().enumerate() {
        for cap in kw.captures_iter(line) {
            let token = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            // `@cite{...}` is captured as a kind only when it appears
            // alone; inside another annotation it's harvested as a
            // citation list.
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

/// Walk a directory tree and apply a per-file parser, collecting all
/// resulting annotations.
pub fn walk_and_parse<F>(root: &Path, mut parser: F) -> Result<Vec<Annotation>>
where
    F: FnMut(&Path) -> Result<Vec<Annotation>>,
{
    let mut all = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
    {
        if entry.file_type().is_file() {
            all.extend(parser(entry.path())?);
        }
    }
    Ok(all)
}

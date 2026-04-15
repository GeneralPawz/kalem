//! Extract annotations from Markdown ADR files.
//!
//! @problem ADRs (Architecture Decision Records, @cite{nygard2011adr})
//! are the natural home for `@research`, `@tradeoff`, and
//! `@contribution` annotations because they already record the
//! rationale for a design choice. They are not, however, a programming
//! language artefact, so the Rust parser cannot read them.
//!
//! @contribution A Markdown-aware extractor that treats every line of
//! every `ADR-*.md` file as candidate annotation text.
//!
//! @invariant ADR files in `docs/decisions/` follow the Nygard format
//! (Status, Context, Decision, Consequences). The extractor does not
//! enforce this; the linter does.

use std::fs;
use std::path::Path;

use anyhow::Result;
use walkdir::WalkDir;

use crate::extraction::parse_annotations_from_text;
use crate::model::annotation::Annotation;

pub fn parse_tree(root: &Path) -> Result<Vec<Annotation>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        let p = entry.path();
        let is_md = p.extension().and_then(|e| e.to_str()) == Some("md");
        let is_adr = p
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("ADR-"))
            .unwrap_or(false);
        if is_md && is_adr {
            out.extend(parse_file(p)?);
        }
    }
    Ok(out)
}

pub fn parse_file(path: &Path) -> Result<Vec<Annotation>> {
    let text = fs::read_to_string(path)?;
    Ok(parse_annotations_from_text(&text, path, 0))
}

//! Extract annotations from Rust `///` doc comments.
//!
//! @problem Rust documentation lives in `///` and `//!` comments. They
//! are read by `rustdoc` for API reference, but their scientific
//! content (claims, citations, tradeoffs) is invisible to any pipeline
//! that does not parse them with the annotation convention in mind.
//!
//! @contribution A streaming parser that walks `*.rs` files, isolates
//! comment lines, strips the `///` or `//!` prefix, and feeds the
//! cleaned text to the shared `parse_annotations_from_text` routine.
//!
//! @tradeoff We do not invoke `syn` to associate annotations with the
//! item they document. The source location alone (file + line) is
//! sufficient for paper provenance; structural attribution can be added
//! later without breaking the corpus format.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use walkdir::WalkDir;

use crate::extraction::parse_annotations_from_text;
use crate::model::annotation::Annotation;

/// Parse all `*.rs` files under `root` and return the union of their
/// extracted annotations.
pub fn parse_tree(root: &Path) -> Result<Vec<Annotation>> {
    let mut out = Vec::new();
    for entry in WalkDir::new(root).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.extend(parse_file(path)?);
        }
    }
    Ok(out)
}

/// Parse a single Rust source file.
pub fn parse_file(path: &Path) -> Result<Vec<Annotation>> {
    let text = fs::read_to_string(path)?;
    let mut block = String::new();
    let mut block_start: Option<usize> = None;
    let mut annotations = Vec::new();
    let display_path: PathBuf = path.to_path_buf();

    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed
            .strip_prefix("///")
            .or_else(|| trimmed.strip_prefix("//!"))
        {
            if block_start.is_none() {
                block_start = Some(idx);
            }
            block.push_str(rest.trim_start());
            block.push('\n');
        } else if !block.is_empty() {
            let start = block_start.unwrap_or(0);
            annotations.extend(parse_annotations_from_text(&block, &display_path, start));
            block.clear();
            block_start = None;
        }
    }
    if !block.is_empty() {
        let start = block_start.unwrap_or(0);
        annotations.extend(parse_annotations_from_text(&block, &display_path, start));
    }
    Ok(annotations)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn extracts_research_and_problem_from_doc_comment() {
        let dir = tempdir();
        let p = dir.join("a.rs");
        let mut f = std::fs::File::create(&p).unwrap();
        writeln!(
            f,
            "/// @research a claim @cite{{x}}\n/// @problem something\nfn x() {{}}"
        )
        .unwrap();
        let got = parse_file(&p).unwrap();
        assert_eq!(got.len(), 2);
    }

    fn tempdir() -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("vk-rust-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&p);
        p
    }
}

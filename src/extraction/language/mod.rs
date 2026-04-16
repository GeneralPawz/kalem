//! Language-agnostic comment stripping (ADR-006).
//!
//! @problem veri-kalem's `@keyword` vocabulary is the same in every
//! language, but doc-comment syntax is not. A single implementation
//! that walks `///` blocks would lock the tool to Rust-only codebases,
//! which breaks the cross-language promise of ADR-006.
//!
//! @contribution A `Language` trait with one implementation per
//! supported language. Each implementation's only job is to strip
//! comment syntax and hand back clean text; the shared
//! `parse_annotations_from_text` does the rest.
//!
//! @invariant The set of languages is enumerated here and in
//! `language_for`, mirroring the closed-vocabulary discipline of
//! ADR-001. Adding a language requires editing this file plus an
//! ADR — no runtime plugin loading.

use std::path::Path;

pub mod go;
pub mod javascript;
pub mod python;
pub mod rust;

/// A supported source language.
///
/// Implementations strip language-specific comment syntax and return
/// `(cleaned_text, line_offset)` pairs: one per contiguous doc block.
/// The line offset is the zero-based line index where the block began
/// in the original source; it is used to report accurate source
/// locations back to the annotation.
pub trait Language: Send + Sync {
    fn name(&self) -> &'static str;
    fn file_extensions(&self) -> &'static [&'static str];
    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)>;
}

/// Resolve a file path to a supported language, or `None`.
pub fn language_for(path: &Path) -> Option<Box<dyn Language>> {
    let ext = path.extension()?.to_str()?;
    match ext {
        "rs" => Some(Box::new(rust::Rust)),
        "py" => Some(Box::new(python::Python)),
        "js" | "ts" | "mjs" | "cjs" | "jsx" | "tsx" => Some(Box::new(javascript::Javascript)),
        "go" => Some(Box::new(go::Go)),
        _ => None,
    }
}

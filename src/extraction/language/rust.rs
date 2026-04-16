//! Rust `///` and `//!` doc-comment stripper.
//!
//! @problem Rust documentation lives in `///` (outer) and `//!`
//! (inner) comments. Their scientific content is invisible to any
//! pipeline that does not parse them with the annotation convention
//! in mind.
//!
//! @contribution A stripper that collapses contiguous `///`/`//!`
//! runs into a single cleaned text block and records the line offset
//! of the block's first line.

use super::Language;

pub struct Rust;

impl Language for Rust {
    fn name(&self) -> &'static str {
        "rust"
    }

    fn file_extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        let mut block = String::new();
        let mut block_start: Option<usize> = None;
        for (idx, line) in source.lines().enumerate() {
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
                out.push((std::mem::take(&mut block), block_start.take().unwrap_or(0)));
            }
        }
        if !block.is_empty() {
            out.push((block, block_start.unwrap_or(0)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapses_contiguous_triple_slashes() {
        let src = "/// line one\n/// line two\nfn foo() {}\n/// another\n";
        let blocks = Rust.extract_doc_blocks(src);
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].1, 0);
        assert!(blocks[0].0.contains("line one"));
        assert!(blocks[0].0.contains("line two"));
    }

    #[test]
    fn handles_inner_doc_comments() {
        let src = "//! module-level\n//! doc\n";
        let blocks = Rust.extract_doc_blocks(src);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].0.contains("module-level"));
    }
}

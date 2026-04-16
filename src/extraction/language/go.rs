//! Go line-comment stripper.
//!
//! @problem Go's documentation convention is contiguous `//`-line
//! comments placed immediately above a package, function, type, or
//! variable declaration. `godoc` renders these; veri-kalem must read
//! them for the research layer.
//!
//! @contribution A stripper that collapses every contiguous run of
//! `//`-lines into one doc block with the starting line offset.
//!
//! @tradeoff Go uses `//` for both doc comments and inline comments.
//! We extract all contiguous `//` runs, not just those above
//! declarations. Precision-loss is the same trade made for Rust's
//! `///` when `syn` was rejected in ADR-006.

use super::Language;

pub struct Go;

impl Language for Go {
    fn name(&self) -> &'static str {
        "go"
    }

    fn file_extensions(&self) -> &'static [&'static str] {
        &["go"]
    }

    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        let mut block = String::new();
        let mut block_start: Option<usize> = None;
        for (idx, line) in source.lines().enumerate() {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("//") {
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
    fn collapses_contiguous_slashes() {
        let src = "// @problem first\n// @contribution second\nfunc f() {}\n";
        let blocks = Go.extract_doc_blocks(src);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].0.contains("@problem"));
        assert!(blocks[0].0.contains("@contribution"));
    }
}

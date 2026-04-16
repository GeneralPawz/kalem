//! Python docstring stripper.
//!
//! @problem Python's documentation convention is triple-quoted
//! strings (`"""..."""` or `'''...'''`) placed as the first statement
//! of a module, class, or function. Line comments (`#`) are used
//! inline. Neither is extractable by a Rust-specific parser.
//!
//! @contribution A stripper that extracts:
//! (a) triple-quoted docstring blocks and returns their content, and
//! (b) contiguous `#`-line-comment blocks as a fallback.
//!
//! @tradeoff We do not distinguish module/class/function docstrings
//! from incidental triple-quoted strings used as multi-line data.
//! The extractor is precision-lossy; the linter catches malformed
//! annotations.
//!
//! @limitation Raw strings (`r"""..."""`), f-strings (`f"""..."""`),
//! and byte strings are treated identically. Annotations inside
//! f-string interpolations will be extracted verbatim.

use super::Language;

pub struct Python;

impl Language for Python {
    fn name(&self) -> &'static str {
        "python"
    }

    fn file_extensions(&self) -> &'static [&'static str] {
        &["py", "pyi"]
    }

    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut out = Vec::new();
        let mut i = 0;

        // Pass 1: triple-quoted docstrings.
        while i < lines.len() {
            let line = lines[i];
            if let Some((quote, after_open)) = open_triple(line) {
                let start = i;
                let mut block = String::new();

                // Single-line triple-quoted string?
                if let Some(end_pos) = after_open.find(quote) {
                    block.push_str(&after_open[..end_pos]);
                    out.push((block, start));
                    i += 1;
                    continue;
                }

                // Multi-line docstring.
                block.push_str(after_open);
                block.push('\n');
                i += 1;
                while i < lines.len() {
                    if let Some(end_pos) = lines[i].find(quote) {
                        block.push_str(&lines[i][..end_pos]);
                        break;
                    }
                    block.push_str(lines[i]);
                    block.push('\n');
                    i += 1;
                }
                out.push((block, start));
            }
            i += 1;
        }

        // Pass 2: collapse contiguous `#`-line-comment blocks.
        let mut block = String::new();
        let mut block_start: Option<usize> = None;
        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix('#') {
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

/// If `line` opens a triple-quoted string, return `(quote, content_after_open)`.
fn open_triple(line: &str) -> Option<(&'static str, &str)> {
    // Strip optional string prefix (r, b, u, f, rb, br, ...).
    let trimmed = line.trim_start();
    let rest = trimmed
        .strip_prefix("rb")
        .or_else(|| trimmed.strip_prefix("br"))
        .or_else(|| trimmed.strip_prefix('r'))
        .or_else(|| trimmed.strip_prefix('b'))
        .or_else(|| trimmed.strip_prefix('u'))
        .or_else(|| trimmed.strip_prefix('f'))
        .unwrap_or(trimmed);

    if let Some(after) = rest.strip_prefix(r#"""""#) {
        Some((r#"""""#, after))
    } else {
        rest.strip_prefix("'''").map(|after| ("'''", after))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_multiline_docstring() {
        let src = "def f():\n    \"\"\"first line.\n\n    @problem test\n    \"\"\"\n    pass\n";
        let blocks = Python.extract_doc_blocks(src);
        assert!(blocks.iter().any(|(b, _)| b.contains("@problem test")));
    }

    #[test]
    fn extracts_hash_comments() {
        let src = "# @research something\n# @cite{a}\nx = 1\n";
        let blocks = Python.extract_doc_blocks(src);
        assert!(blocks.iter().any(|(b, _)| b.contains("@research")));
    }

    #[test]
    fn extracts_single_line_docstring() {
        let src = "\"\"\"@contribution one-liner\"\"\"\n";
        let blocks = Python.extract_doc_blocks(src);
        assert!(blocks
            .iter()
            .any(|(b, _)| b.contains("@contribution one-liner")));
    }
}

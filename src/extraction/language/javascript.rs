//! JavaScript / TypeScript JSDoc stripper.
//!
//! @problem JSDoc blocks (`/** ... */`) carry the same role in the
//! JS/TS ecosystem that `///` carries in Rust. They are rendered by
//! `typedoc`, `jsdoc`, and modern IDE tooltips. veri-kalem must
//! extract annotations from them without duplicating that toolchain.
//!
//! @contribution A stripper that extracts every `/** ... */` block,
//! strips the leading `*` on each interior line, and preserves line
//! offsets. Covers `.js`, `.ts`, `.mjs`, `.cjs`, `.jsx`, and `.tsx`.
//!
//! @tradeoff Plain `//` single-line comments are intentionally
//! ignored — they are typically inline notes, not doc comments in
//! the JSDoc sense. Single-line `///`-style comments (TSDoc triple
//! slash) are also skipped; if you want them, use a JSDoc block.

use super::Language;

pub struct Javascript;

impl Language for Javascript {
    fn name(&self) -> &'static str {
        "javascript"
    }

    fn file_extensions(&self) -> &'static [&'static str] {
        &["js", "ts", "mjs", "cjs", "jsx", "tsx"]
    }

    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            if let Some(after_open) = lines[i].trim_start().strip_prefix("/**") {
                let start = i;
                let mut block = String::new();

                // Single-line JSDoc: /** ... */
                if let Some(end_pos) = after_open.find("*/") {
                    block.push_str(after_open[..end_pos].trim_start_matches('*').trim());
                    block.push('\n');
                    out.push((block, start));
                    i += 1;
                    continue;
                }

                // Multi-line JSDoc.
                let rest = after_open.trim_start_matches('*');
                if !rest.trim().is_empty() {
                    block.push_str(rest.trim_start());
                    block.push('\n');
                }
                i += 1;
                while i < lines.len() {
                    let line = lines[i];
                    if let Some(end_pos) = line.find("*/") {
                        let prefix = strip_jsdoc_prefix(&line[..end_pos]);
                        if !prefix.is_empty() {
                            block.push_str(prefix);
                            block.push('\n');
                        }
                        break;
                    }
                    let stripped = strip_jsdoc_prefix(line);
                    block.push_str(stripped);
                    block.push('\n');
                    i += 1;
                }
                out.push((block, start));
            }
            i += 1;
        }
        out
    }
}

/// Strip the leading whitespace + `* ` that JSDoc lines conventionally carry.
fn strip_jsdoc_prefix(line: &str) -> &str {
    let t = line.trim_start();
    t.strip_prefix("* ")
        .or_else(|| t.strip_prefix('*'))
        .unwrap_or(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_multiline_jsdoc() {
        let src = "/**\n * @problem extract annotations from JSDoc.\n * @contribution this stripper.\n */\nfunction f() {}\n";
        let blocks = Javascript.extract_doc_blocks(src);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].0.contains("@problem"));
        assert!(blocks[0].0.contains("@contribution"));
    }

    #[test]
    fn extracts_single_line_jsdoc() {
        let src = "/** @research one-liner */\nconst x = 1;\n";
        let blocks = Javascript.extract_doc_blocks(src);
        assert_eq!(blocks.len(), 1);
        assert!(blocks[0].0.contains("@research one-liner"));
    }

    #[test]
    fn ignores_line_comments() {
        let src = "// @problem ignored\nconst x = 1;\n";
        let blocks = Javascript.extract_doc_blocks(src);
        assert!(blocks.is_empty());
    }
}

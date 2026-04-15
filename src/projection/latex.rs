//! LaTeX escaping and small helpers for projection targets that emit
//! raw `.tex` (e.g. ECPPM, IEEE Access).
//!
//! @problem Several conference templates require LaTeX, not Markdown,
//! to satisfy their submission systems. Quarto can render to LaTeX,
//! but author-provided strings must be escaped to avoid breaking
//! commands.
//!
//! @contribution A minimal `escape` function covering the high-impact
//! LaTeX special characters. Intentionally small: targets that need
//! more elaborate rewriting should compose on top of this.

/// Escape characters that have a special meaning in LaTeX source.
pub fn escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for c in input.chars() {
        match c {
            '\\' => out.push_str(r"\textbackslash{}"),
            '&' | '%' | '$' | '#' | '_' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '~' => out.push_str(r"\textasciitilde{}"),
            '^' => out.push_str(r"\textasciicircum{}"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_underscore_and_ampersand() {
        assert_eq!(escape("a_b & c"), r"a\_b \& c");
    }
}

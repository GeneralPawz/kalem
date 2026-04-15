//! Render a corpus into Quarto-compatible Markdown.
//!
//! @problem Pandoc/Quarto is the de-facto standard for cross-format
//! scholarly publishing (PDF via LaTeX, HTML, EPUB) but it expects a
//! single Markdown source. We need a deterministic mapping from a
//! Corpus into that source.
//!
//! @contribution `render_quarto`: a pure function that emits a Quarto
//! `.qmd` body section for every annotation kind accepted by the
//! caller-supplied filter.
//!
//! @cite{knuth1984}

use std::collections::BTreeMap;

use crate::model::annotation::{Annotation, AnnotationKind};
use crate::model::corpus::Corpus;

/// Render a corpus subset into a Quarto Markdown body.
pub fn render_quarto<F>(corpus: &Corpus, accepts: F) -> String
where
    F: Fn(AnnotationKind) -> bool,
{
    let mut by_kind: BTreeMap<&'static str, Vec<&Annotation>> = BTreeMap::new();
    for a in &corpus.annotations {
        if !accepts(a.kind) {
            continue;
        }
        by_kind.entry(kind_label(a.kind)).or_default().push(a);
    }

    let mut out = String::new();
    for (label, items) in &by_kind {
        out.push_str(&format!("## {label}\n\n"));
        for a in items {
            out.push_str(&format!(
                "- *{}:{}*: {}\n",
                a.source.path, a.source.line_start, a.content
            ));
            if !a.citations.is_empty() {
                let cites: Vec<String> =
                    a.citations.iter().map(|k| format!("@{k}")).collect();
                out.push_str(&format!("  [{}]\n", cites.join("; ")));
            }
        }
        out.push('\n');
    }
    out
}

fn kind_label(k: AnnotationKind) -> &'static str {
    match k {
        AnnotationKind::Research => "Research Claims",
        AnnotationKind::Problem => "Problems Addressed",
        AnnotationKind::Contribution => "Contributions",
        AnnotationKind::Tradeoff => "Tradeoffs",
        AnnotationKind::Invariant => "Invariants",
        AnnotationKind::Limitation => "Limitations",
        AnnotationKind::Epistemic => "Epistemic Notes",
        AnnotationKind::Benchmark => "Benchmarks",
        AnnotationKind::Market => "Market Observations",
        AnnotationKind::Cite => "Citations",
    }
}

//! The atomic data type of the corpus.
//!
//! @problem Scientific provenance in research software is currently
//! either absent (rustdoc, godoc) or trapped inside prose documents
//! that drift from the code (papers, theses). A common, lightweight
//! data type is needed that can carry both the claim and a pointer
//! back to the artifact that produced it.
//! @cite{schlauch2022documentation}
//!
//! @contribution The `Annotation` struct: a normalised representation
//! of a single `@keyword` extracted from any supported source artifact.

use serde::{Deserialize, Serialize};

/// Represents a single extracted annotation from a source artifact.
///
/// @research Annotations are the atomic unit of scientific provenance
/// in the result-first publishing model. Each annotation maps a location
/// in the codebase to a claim, citation, or measurement.
/// @cite{nygard2011adr} @cite{smith2018joss}
///
/// @invariant An annotation always carries its source location (file +
/// line range) so that generated papers can link back to the exact code
/// that produced each claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotation {
    pub kind: AnnotationKind,
    pub content: String,
    pub source: SourceLocation,
    /// BibTeX keys extracted from `@cite{...}` tokens in the content.
    pub citations: Vec<String>,
}

/// The kind of scientific claim an annotation makes.
///
/// @research The taxonomy of annotation kinds corresponds to the
/// structural sections of a scientific paper: problem → introduction,
/// contribution → abstract + conclusion, tradeoff → discussion,
/// invariant → evaluation, limitation → future work.
/// @cite{swanson1990paperstructure}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnnotationKind {
    Research,
    Problem,
    Contribution,
    Tradeoff,
    Invariant,
    Limitation,
    Epistemic,
    Benchmark,
    Market,
    /// Standalone citation without an additional claim.
    Cite,
}

impl AnnotationKind {
    /// Map the canonical `@keyword` token to its enum variant.
    ///
    /// @invariant The set of accepted tokens here is the spec defined
    /// in `docs/research/ANNOTATION_SPEC.md`; the two must stay in sync.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "research" => Some(Self::Research),
            "problem" => Some(Self::Problem),
            "contribution" => Some(Self::Contribution),
            "tradeoff" => Some(Self::Tradeoff),
            "invariant" => Some(Self::Invariant),
            "limitation" => Some(Self::Limitation),
            "epistemic" => Some(Self::Epistemic),
            "benchmark" => Some(Self::Benchmark),
            "market" => Some(Self::Market),
            "cite" => Some(Self::Cite),
            _ => None,
        }
    }
}

/// File location of an extracted annotation.
///
/// @invariant `line_start <= line_end`. A point annotation has
/// `line_start == line_end`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLocation {
    pub path: String,
    pub line_start: usize,
    pub line_end: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_roundtrip() {
        assert_eq!(
            AnnotationKind::from_token("research"),
            Some(AnnotationKind::Research)
        );
        assert_eq!(AnnotationKind::from_token("nope"), None);
    }

    #[test]
    fn source_location_invariant() {
        let loc = SourceLocation {
            path: "src/lib.rs".into(),
            line_start: 10,
            line_end: 12,
        };
        assert!(loc.line_start <= loc.line_end);
    }
}

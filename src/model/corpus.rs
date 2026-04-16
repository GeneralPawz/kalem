//! The Corpus aggregates all annotations extracted from a project plus
//! the bibliographic and hypothesis context required to render papers.
//!
//! @problem A paper renderer cannot be parameterised by raw file paths;
//! it needs a single, queryable object that already collates every
//! claim, citation, and hypothesis state. Without such an object every
//! target template would have to re-implement extraction.
//!
//! @contribution `Corpus`: the single in-memory object passed to every
//! `Target` implementation. It is the contract between extraction and
//! projection.
//!
//! @invariant A serialised Corpus YAML file is sufficient to render any
//! paper target without re-reading the source tree. This enables the
//! GitHub Action to extract once and render N times.

use serde::{Deserialize, Serialize};

use super::annotation::Annotation;

/// A single hypothesis as recorded in `docs/research/hypotheses.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hypothesis {
    pub id: String,
    pub stated: String,
    pub text: String,
    pub status: String,
    #[serde(default)]
    pub test_artifact: Option<String>,
}

/// A single bibliographic reference parsed from `refs.bib`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    pub key: String,
    pub entry_type: String,
    pub fields: std::collections::BTreeMap<String, String>,
}

/// A single Git commit with its metadata and any research trailers.
///
/// @research Commits are the changelog's raw material. A changelog
/// generated from structured commit data is a projection — not a
/// manually maintained file. @cite{nygard2011adr}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommitEntry {
    pub sha: String,
    pub date: String,
    pub subject: String,
    /// Research trailers extracted from the commit body, e.g.
    /// `Research-Contribution: ...`.
    #[serde(default)]
    pub trailers: Vec<String>,
}

/// The whole research corpus extracted from a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Corpus {
    pub annotations: Vec<Annotation>,
    pub hypotheses: Vec<Hypothesis>,
    pub references: Vec<Reference>,
    #[serde(default)]
    pub commits: Vec<CommitEntry>,
}

impl Corpus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Total number of extracted annotations.
    ///
    /// @invariant `len()` equals `annotations.len()` and is stable
    /// across serialisation roundtrips.
    pub fn len(&self) -> usize {
        self.annotations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.annotations.is_empty()
    }

    /// Merge another corpus into this one.
    pub fn extend(&mut self, other: Corpus) {
        self.annotations.extend(other.annotations);
        self.hypotheses.extend(other.hypotheses);
        self.references.extend(other.references);
        self.commits.extend(other.commits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_corpus_is_empty() {
        let c = Corpus::new();
        assert!(c.is_empty());
        assert_eq!(c.len(), 0);
    }
}

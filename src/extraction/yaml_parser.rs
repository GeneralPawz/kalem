//! Extract hypotheses and embedded annotations from
//! `docs/research/hypotheses.yaml`.
//!
//! @problem Hypotheses are first-class research artefacts: they carry
//! a date, a status, and the test artifact that confirms or refutes
//! them. They cannot live in code comments because their lifecycle is
//! independent of any single source file.
//!
//! @contribution A YAML loader that yields `Hypothesis` records and
//! also sweeps the raw text for any `@keyword` annotations attached to
//! a hypothesis's narrative fields.

use std::fs;
use std::path::Path;

use anyhow::Result;
use serde::Deserialize;

use crate::extraction::parse_annotations_from_text;
use crate::model::annotation::Annotation;
use crate::model::corpus::Hypothesis;

#[derive(Debug, Deserialize)]
struct HypothesesFile {
    #[serde(default)]
    hypotheses: Vec<Hypothesis>,
}

/// Read a hypotheses YAML file and return both its structured
/// hypotheses and any inline annotations encountered.
pub fn parse_file(path: &Path) -> Result<(Vec<Hypothesis>, Vec<Annotation>)> {
    let text = fs::read_to_string(path)?;
    // The literal YAML uses `@research`, `@tradeoff` etc. inside
    // comment blocks above the `hypotheses:` key. We scan the raw
    // bytes for those before deserialising the structured part.
    let annotations = parse_annotations_from_text(&text, path, 0);

    // Strip lines whose first non-whitespace character is `@`. They
    // are documentation, not valid YAML keys, and would otherwise
    // make `serde_yaml` choke.
    let cleaned: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('@'))
        .collect::<Vec<_>>()
        .join("\n");

    let parsed: HypothesesFile = serde_yaml::from_str(&cleaned).unwrap_or(HypothesesFile {
        hypotheses: Vec::new(),
    });
    Ok((parsed.hypotheses, annotations))
}

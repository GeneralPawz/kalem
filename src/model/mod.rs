//! In-memory model of the scientific corpus extracted from a codebase.
//!
//! @problem Extraction and projection cannot share data without an
//! agreed-upon set of types. Without a model crate, every parser would
//! invent its own representation of an annotation and every renderer
//! would re-implement the conversion.
//!
//! @contribution The `model` module defines `Annotation`, `Corpus`,
//! `Hypothesis`, and `Reference` once for the whole crate. They are
//! `serde`-serialisable so that the corpus survives a round trip
//! through YAML.
//!
//! @research The model is the boundary object @cite{star1989boundaryobjects}
//! between extraction (which speaks file paths and regex matches) and
//! projection (which speaks paper sections and citation lists). Holding
//! it stable across both directions is what allows multiple targets
//! to share one extraction pass.
//!
//! @invariant All types in this module are `serde::Serialize` and
//! `serde::Deserialize` so that a corpus can be persisted to YAML and
//! re-read by a different tool (e.g. a Quarto filter) without loss.

pub mod annotation;
pub mod corpus;

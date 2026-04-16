//! veri-kalem — extracts scientific publications from annotated codebases.
//!
//! @problem A research codebase needs a single library surface that
//! exposes extraction, modelling, and projection without forcing
//! callers to reach into private modules. Without it, the CLI binary
//! and any future embedding (editor plugin, language server) would
//! diverge in their understanding of the corpus shape.
//!
//! @contribution `lib.rs` re-exports the three pillars and the core
//! types (`Annotation`, `AnnotationKind`, `SourceLocation`, `Corpus`)
//! at the crate root so that downstream consumers depend on a single
//! stable surface.
//!
//! @research The library entry point exposes the three pillars of the
//! result-first publishing pipeline: extraction (read the corpus from
//! source artifacts), model (the in-memory representation of scientific
//! provenance), and projection (cast the corpus onto a publication
//! target).
//! @cite{smith2018joss} @cite{barker2022fair4rs}
//!
//! @invariant The library never mutates source artifacts. Extraction is
//! read-only; projection writes only to user-specified output paths.
//!
//! @limitation This crate does not perform semantic analysis of code.
//! It extracts annotations as written; correctness of claims is the
//! author's responsibility, supported by `veri-kalem lint`.

pub mod config;
pub mod extraction;
pub mod model;
pub mod pipeline;
pub mod projection;

pub use model::annotation::{Annotation, AnnotationKind, SourceLocation};
pub use model::corpus::Corpus;

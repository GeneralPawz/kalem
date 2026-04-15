//! Dr. phil. dissertation chapter target (Bauhaus-Universität Weimar
//! house style).
//!
//! @problem A doctoral chapter must demonstrate both novelty and
//! reflexive epistemics — the author must say what they now know
//! that they did not before. Conference papers omit this; a thesis
//! cannot.
//!
//! @contribution `Dissertation`: the only target that accepts
//! `@epistemic` annotations, and the one that consumes the largest
//! slice of the corpus.
//!
//! @cite{barker2022fair4rs}

use anyhow::Result;

use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;
use crate::projection::quarto::render_quarto;
use crate::projection::Target;

pub struct Dissertation;

impl Target for Dissertation {
    fn name(&self) -> &'static str {
        "dissertation-bauhaus"
    }
    fn accepts(&self, _kind: AnnotationKind) -> bool {
        // The dissertation projection keeps everything; nothing in the
        // corpus is irrelevant to a chapter that must justify the work.
        true
    }
    fn render(&self, corpus: &Corpus) -> Result<String> {
        Ok(render_quarto(corpus, |k| self.accepts(k)))
    }
}

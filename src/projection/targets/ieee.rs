//! IEEE Access target.
//!
//! @problem IEEE Access papers are full-length (8–14 pages) and require
//! both methodology and evaluation sections, so they consume a wider
//! slice of the corpus than ECPPM or JOSS.
//!
//! @contribution `Ieee`: accepts research, problem, contribution,
//! tradeoff, invariant, limitation, and benchmark annotations — i.e.
//! everything but `@market` and `@epistemic`.

use anyhow::Result;

use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;
use crate::projection::quarto::render_quarto;
use crate::projection::Target;

pub struct Ieee;

impl Target for Ieee {
    fn name(&self) -> &'static str {
        "ieee-access"
    }
    fn accepts(&self, kind: AnnotationKind) -> bool {
        !matches!(
            kind,
            AnnotationKind::Market | AnnotationKind::Epistemic
        )
    }
    fn render(&self, corpus: &Corpus) -> Result<String> {
        Ok(render_quarto(corpus, |k| self.accepts(k)))
    }
}

//! Journal of Open Source Software (JOSS) target.
//!
//! @problem JOSS papers are short (~1000 words) and primarily exist to
//! provide a citable handle to a piece of research software
//! @cite{smith2018joss}. The accompanying repository is the actual
//! contribution.
//!
//! @contribution `Joss`: emits the four sections JOSS reviewers expect
//! (Summary, Statement of Need, Functionality, Acknowledgements) by
//! projecting research/problem/contribution annotations.

use anyhow::Result;

use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;
use crate::projection::quarto::render_quarto;
use crate::projection::Target;

pub struct Joss;

impl Target for Joss {
    fn name(&self) -> &'static str {
        "joss"
    }
    fn accepts(&self, kind: AnnotationKind) -> bool {
        matches!(
            kind,
            AnnotationKind::Research
                | AnnotationKind::Problem
                | AnnotationKind::Contribution
                | AnnotationKind::Cite
        )
    }
    fn render(&self, corpus: &Corpus) -> Result<String> {
        Ok(render_quarto(corpus, |k| self.accepts(k)))
    }
}

//! ECPPM (European Conference on Product and Process Modelling) target.
//!
//! @problem AEC/construction informatics venues such as ECPPM expect a
//! short conference paper that emphasises problem and contribution and
//! is light on theoretical apparatus.
//!
//! @contribution `Ecppm`: filters the corpus to problem/contribution/
//! tradeoff/limitation kinds — the four sections an ECPPM reviewer
//! actually reads.
//!
//! @market ECPPM is the natural venue for veri-kesesi-adjacent work;
//! this target is the first paper veri-kalem must be able to project.

use anyhow::Result;

use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;
use crate::projection::quarto::render_quarto;
use crate::projection::Target;

pub struct Ecppm;

impl Target for Ecppm {
    fn name(&self) -> &'static str {
        "ecppm"
    }
    fn accepts(&self, kind: AnnotationKind) -> bool {
        matches!(
            kind,
            AnnotationKind::Problem
                | AnnotationKind::Contribution
                | AnnotationKind::Tradeoff
                | AnnotationKind::Limitation
        )
    }
    fn render(&self, corpus: &Corpus) -> Result<String> {
        Ok(render_quarto(corpus, |k| self.accepts(k)))
    }
}

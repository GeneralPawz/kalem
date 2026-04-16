//! The projection engine: takes an extracted corpus and renders it
//! into a target publication format.
//!
//! @problem Existing documentation tools produce fixed-format output.
//! A codebase cannot simultaneously be a JOSS paper, an ECPPM
//! conference paper, and a dissertation chapter using existing tooling.
//!
//! @contribution A format-agnostic projection layer that accepts a
//! Corpus and a Target, producing valid Quarto/LaTeX output conforming
//! to the target's submission requirements.
//!
//! @tradeoff Projection is lossy by design. Not all annotations are
//! relevant to all targets. A JOSS paper does not need @market
//! annotations. A Dr. rer. pol. dissertation needs nothing else.
//! Target implementations define their own annotation filter.
//!
//! @cite{knuth1984} @cite{smith2018joss}

pub mod latex;
pub mod quarto;
pub mod targets;

use anyhow::Result;

use crate::model::annotation::AnnotationKind;
use crate::model::corpus::Corpus;

/// A publication target.
///
/// @invariant `accepts(kind)` is total and pure: it never panics and
/// its result depends only on `kind`. This guarantees that two
/// projections of the same corpus into the same target are bit-stable.
pub trait Target {
    fn name(&self) -> &'static str;

    /// Decide whether annotations of this kind contribute to this
    /// target's output. Used by the projection engine to filter the
    /// corpus before rendering.
    fn accepts(&self, kind: AnnotationKind) -> bool;

    /// Render the (already filtered) corpus into the target's text
    /// representation (typically Quarto markdown or LaTeX).
    fn render(&self, corpus: &Corpus) -> Result<String>;
}

/// Resolve a target by short name.
pub fn target_by_name(name: &str) -> Option<Box<dyn Target>> {
    use targets::*;
    match name {
        "changelog" => Some(Box::new(changelog::Changelog)),
        "ecppm" => Some(Box::new(ecppm::Ecppm)),
        "joss" => Some(Box::new(joss::Joss)),
        "ieee" | "ieee-access" => Some(Box::new(ieee::Ieee)),
        "dissertation" | "dissertation-bauhaus" => {
            Some(Box::new(dissertation::Dissertation))
        }
        _ => None,
    }
}

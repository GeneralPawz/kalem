//! Concrete publication targets. Each module implements `Target`
//! for one venue, choosing which annotation kinds it accepts and how
//! it lays them out.
//!
//! @problem Different venues have incompatible expectations about
//! which scientific claims belong in a paper (JOSS wants Statement of
//! Need; ECPPM wants Tradeoffs; the dissertation wants everything).
//! A monolithic renderer cannot serve all of them.
//!
//! @contribution One source file per venue, each implementing the
//! `Target` trait with a venue-specific `accepts` filter.
//!
//! @research The set of targets is intentionally enumerated, not
//! plugin-loaded. A new target is a new file in this directory and a
//! match arm in `projection::target_by_name`. This keeps the corpus
//! ⇄ target contract reviewable in one pull request.

pub mod changelog;
pub mod dissertation;
pub mod ecppm;
pub mod ieee;
pub mod joss;

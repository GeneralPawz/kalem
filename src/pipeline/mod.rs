//! Pipeline orchestration: bind extraction → model → projection into
//! the three CLI verbs (`extract`, `lint`, `render`).
//!
//! @problem Without a single orchestration layer, the CLI would call
//! parser modules directly and the rendering loop would have to
//! re-implement file I/O. The result would be drift between what
//! `extract` produces and what `render` expects.
//!
//! @contribution `pipeline::runner` exposes one async function per
//! CLI verb (`run_extract`, `run_lint`, `run_render`), all sharing
//! the same `Corpus` type.
//!
//! @research The pipeline is deliberately thin. All scientifically
//! interesting logic lives in `extraction`, `model`, and `projection`;
//! `pipeline` only sequences them. This separation keeps the lint and
//! render benchmarks isolated from each other.
//!
//! @benchmark See `bench/extraction_throughput.rs` for the
//! reproducible measurement of extraction over `src/`.

pub mod runner;

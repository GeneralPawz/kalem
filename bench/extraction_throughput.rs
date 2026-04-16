//! Reproducible benchmark: extraction throughput on `src/`.
//!
//! @benchmark Run with `cargo run --release --bin extraction_throughput`
//! after adding a `[[bin]]` entry in `Cargo.toml`. Output is the wall
//! clock time of one full extraction pass over the project's own
//! source tree, plus annotation count.
//!
//! @problem Without a versioned baseline measurement, performance
//! regressions in the extractor go unnoticed across releases.
//!
//! @contribution A single-file benchmark that any contributor can
//! reproduce locally and that the GitHub Action can record per
//! release.

use std::path::PathBuf;
use std::time::Instant;

use anyhow::Result;
use veri_kalem::config::Config;
use veri_kalem::extraction;

fn main() -> Result<()> {
    let root = PathBuf::from("src");
    let project_root = PathBuf::from(".");
    let cfg = Config::load(&project_root)?;
    let started = Instant::now();
    let anns = extraction::parse_source_tree(&root, &cfg, &project_root)?;
    let elapsed = started.elapsed();
    println!(
        "extraction_throughput: {} annotations in {:?} ({} per ms)",
        anns.len(),
        elapsed,
        if elapsed.as_millis() == 0 {
            anns.len() as u128
        } else {
            anns.len() as u128 / elapsed.as_millis().max(1)
        }
    );
    Ok(())
}

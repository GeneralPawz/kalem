# ADR-002 — Rust as Implementation Language

## Status

Accepted.

## Context

veri-kalem is part of the veri-kesesi ecosystem: a self-hostable BIM
data pod for the AEC/construction industry. The ecosystem already
commits to Rust for its data plane components (memory safety, single
static binary, cross-compilation, predictable performance under
sustained file I/O). veri-kalem extracts annotations by walking source
trees on the user's machine and must therefore be (a) installable from
crates.io with a single command, (b) free of a runtime, and (c)
trivially reviewable by reviewers who already read Rust.

## Decision

Implement veri-kalem in Rust stable, edition 2021. Use Tokio for async
I/O, `clap` for the CLI surface, `serde`/`serde_yaml` for the corpus
format, `anyhow` for error propagation. **No nightly features.**

## Consequences

- @contribution `cargo install veri-kalem` is the entire installation
  story; no Python, no Node, no Docker prerequisite.
- @tradeoff We give up the larger Python research-tooling ecosystem
  (e.g. `papermill`, `nbformat`). The mitigation is that Quarto, our
  rendering engine (ADR-003), is itself language-agnostic and bridges
  to that ecosystem at render time.
- @invariant The crate compiles with the stable toolchain pinned in
  `rust-toolchain.toml` (when added). Reviewers do not need a custom
  toolchain to verify a paper release.

## Alternatives Considered

- **Python.** Rejected: distribution headache (virtualenvs, pip
  conflicts) makes the "install once, render N papers" promise hard to
  keep.
- **Go.** Rejected: weaker derive-macro story for the corpus serde
  format; the rest of the veri-kesesi ecosystem is already Rust.
- **Pandoc-only Lua filters.** Rejected: cannot walk a source tree or
  shell out to `git log` reliably across the supported platforms.

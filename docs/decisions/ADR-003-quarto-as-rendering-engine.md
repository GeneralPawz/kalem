# ADR-003 — Quarto as Rendering Engine

## Status

Accepted.

## Context

A projection target must produce PDF (for conferences and the
dissertation), HTML (for the web release), and ideally JATS XML (for
JOSS submission). Implementing three rendering pipelines from scratch
in Rust is unjustifiable when Quarto already does this on top of
Pandoc and LaTeX.

## Decision

veri-kalem produces Quarto Markdown (`.qmd`) as its native rendering
output. The actual PDF/HTML rendering is delegated to the `quarto`
binary, invoked from CI (`.github/workflows/paper-release.yml`).

## Consequences

- @contribution One Rust binary, one Quarto invocation, N output
  formats. Each conference template lives under `templates/<venue>/`
  as a Quarto extension.
- @tradeoff The CI image must include both Rust and Quarto; the paper
  release job is heavier than a pure-Rust release. We mitigate by
  caching the Quarto extension installs.
- @invariant veri-kalem itself never shells out to `quarto`. The
  binary's responsibility ends at writing valid `.qmd` files; the
  workflow takes them from there. This keeps unit tests fast.
- @cite{knuth1984} Quarto is the closest production tool to the
  literate-programming spirit while explicitly inverting its direction
  (paper from code, not code from paper).

## Alternatives Considered

- **Direct LaTeX emission.** Rejected: every venue would need its own
  bespoke LaTeX preamble in Rust string templates; brittle and
  reviewer-hostile.
- **Hugo / mdBook.** Rejected: lacks first-class scientific PDF output
  and citation handling.
- **Custom Rust → PDF via `printpdf`.** Rejected: re-implements typography
  Quarto already gets right.

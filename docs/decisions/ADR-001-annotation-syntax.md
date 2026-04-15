# ADR-001 — Annotation Syntax

## Status

Accepted.

## Context

Existing documentation conventions for research software — `rustdoc`,
`mkdocs`, `cargo doc`, `sphinx` — produce excellent API reference but
do not capture *scientific provenance*: which line of code embodies a
research claim, which design decision sacrifices what for what, which
external work a given construct draws from. The documentation gap is
empirically established (Schlauch et al., 2022): "scientists document
but they often do not know what to document, why, or for whom."
@cite{schlauch2022documentation} @cite{nygard2011adr}

A new convention is needed that:

1. Lives where the rationale is written *anyway* (doc comments, ADRs,
   commit trailers).
2. Requires zero special tooling to *write*.
3. Is mechanically extractable so that downstream tooling (a paper
   renderer) can build a corpus from it.

## Decision

Adopt a fixed set of `@keyword` annotations, embedded in plain text
inside existing documentation locations. The full set is:

```
@research @problem @contribution @cite{key} @tradeoff
@invariant @limitation @epistemic @benchmark @market
```

Annotations appear in:

- Rust `///` and `//!` doc comments
- ADR files under `docs/decisions/ADR-NNN-*.md`
- `docs/research/hypotheses.yaml`
- Commit message trailers (`Research-Contribution: ...`)

Annotations do **not** appear in `README.md` (user-facing) or in test
files (unless the test *is* the benchmark artefact).

## Consequences

- @contribution Researchers can keep writing prose and code in the
  tools they already use; the only added discipline is the keyword
  vocabulary.
- @tradeoff Annotations are conventions, not enforced syntax. A linter
  (`veri-kalem lint`) is required to catch missing annotations on
  significant modules. Without the linter in CI, annotation coverage
  degrades over time. ADR-005 makes the linter mandatory in CI.
- The keyword set is closed: extending it requires a new ADR.

## Alternatives Considered

- **YAML frontmatter in every source file.** Rejected: too invasive,
  would require every Rust source file to start with a comment block
  the compiler must skip.
- **A separate research notebook (e.g. Jupyter or Org-mode).**
  Rejected: decouples the rationale from code evolution; the notebook
  drifts out of date the moment the code changes.
- **Structured commit messages only.** Rejected: insufficient
  granularity. A single commit can touch many design decisions; a
  commit trailer cannot anchor a claim to a specific line.

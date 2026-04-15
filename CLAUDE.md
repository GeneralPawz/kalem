# CLAUDE.md — Guidance for AI Assistants in this Repository

## What this project is

**veri-kalem** ("data pen / data quill" in Turkish) extracts scientific
publications from annotated codebases. It is part of the veri-kesesi
ecosystem (a self-hostable BIM data pod for the AEC/construction
industry).

The thesis the repository embodies:

> A codebase annotated according to a defined convention is already
> a scientific publication in machine-readable form. Paper generation
> is not transformation — it is **projection**: casting the existing
> artifact into the format a particular venue requires.

This is **result-first publishing** (Ergebnis vor Veröffentlichung).
The system is the primary scholarly contribution; every paper is a
compressed, human-readable index that points back to the system.

## Self-hosting constraint (non-negotiable)

This repo must be processable by its own tool. Every architectural
decision must carry the annotations that veri-kalem extracts. ADR-005
makes self-hosting documentation the acceptance criterion for v1.0,
not a stretch goal.

## Annotation conventions

The full canonical spec lives in `docs/research/ANNOTATION_SPEC.md`.
Quick reference:

| Keyword         | Meaning                                                    |
|-----------------|------------------------------------------------------------|
| `@research`     | A design choice that makes a scientific claim.             |
| `@problem`      | The problem this unit of code solves (one sentence).       |
| `@contribution` | Measurable output: what exists now that did not before.    |
| `@cite{key}`    | BibTeX key of the source this idea draws from.             |
| `@tradeoff`     | What is sacrificed for what gain.                          |
| `@invariant`    | A property the system guarantees; verifiable by test.      |
| `@limitation`   | Conscious boundary; what this does not do.                 |
| `@epistemic`    | What we now know that we did not know before. Use rarely.  |
| `@benchmark`    | Link to a reproducible benchmark result.                   |
| `@market`       | Adoption / economics / licensing observation (veri-pazar). |

Annotations live in:

- Rust `///` and `//!` doc comments
- ADR files under `docs/decisions/ADR-NNN-*.md`
- `docs/research/hypotheses.yaml`
- Commit message trailers (`Research-Contribution: ...`)

Annotations **must not** appear in `README.md` or in test files
(unless the test itself is the benchmark artefact).

## Language and runtime

- **Rust stable, edition 2021. No nightly features.**
- Tokio for async I/O.
- `clap` for CLI, `serde`/`serde_yaml` for the corpus, `anyhow` for
  errors. **Do not use `unwrap()` in non-test code.**

## Before writing any code

Before writing any code, check whether the module you are about to
write already has a `@problem` annotation in `RESEARCH.md` (root) or
in `docs/research/RESEARCH.md`. If not, write one first. Code without
a stated problem is not committed to this repository.

## Hard prohibitions

- **Do not write papers or dissertation chapters directly.** Write
  annotated code and ADRs. The papers emerge from those.
- **Do not put annotation syntax in `README.md`.** That file is
  user-facing.
- **Do not use `unwrap()` in non-test code.** Use `anyhow` to
  propagate errors.
- **Do not add a dependency** without a `@tradeoff` annotation in the
  commit message explaining why this crate and not an alternative.
- **Do not write content directly into `docs/quarto/*.qmd`.** Those
  files are templates with placeholders. They are filled by
  `veri-kalem extract` + render.
- **Do not skip the self-hosting lint step in CI.** It is the
  acceptance criterion.

## Useful commands

```sh
cargo build --release
cargo test
./target/release/veri-kalem lint --strict --source src/ --adrs docs/decisions/
./target/release/veri-kalem extract \
    --source src/ --adrs docs/decisions/ --commits . \
    --hypotheses docs/research/hypotheses.yaml \
    --refs docs/research/refs.bib \
    --output corpus.yaml
```

## Where to look

- `RESEARCH.md` (root) — research questions and module → RQ mapping
- `docs/decisions/` — ADR-001 .. ADR-005, the load-bearing decisions
- `docs/research/ANNOTATION_SPEC.md` — canonical annotation spec
- `docs/research/hypotheses.yaml` — H1, H2, H3, versioned
- `bootstrap.md` — original scaffold spec

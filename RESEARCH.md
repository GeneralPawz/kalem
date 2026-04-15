# veri-kalem Research Entry Point

@research This repository is simultaneously the implementation and the
primary empirical corpus of the result-first publishing method it
implements. @cite{smith2018joss} @cite{barker2022fair4rs}

## Research Questions

**RQ1**: Can a codebase annotated with a lightweight convention serve
as a complete source for multi-format scientific publication
generation?

**RQ2**: What is the minimal annotation overhead required to preserve
scientific provenance without disrupting normal software development
workflow?

**RQ3**: Does self-hosting documentation — a tool that can process its
own codebase — constitute sufficient empirical validation of the
method?

## Module → Research Mapping

| Module        | Primary Annotation Types  | Feeds      |
|---------------|---------------------------|------------|
| `extraction/` | `@problem`, `@tradeoff`   | RQ1, RQ2   |
| `model/`      | `@invariant`, `@research` | RQ1        |
| `projection/` | `@contribution`, `@cite`  | RQ1, RQ3   |
| `pipeline/`   | `@benchmark`              | RQ2        |

## Target Publications

- **JOSS submission**: veri-kalem as research software.
- **Dr. phil. chapter**: "The Annotated Codebase as Scientific
  Artefact."
- **Conference paper (ICSE/MSR)**: Annotation overhead study (RQ2).

## See also

- `docs/research/hypotheses.yaml` — H1, H2, H3, versioned.
- `docs/decisions/` — ADR-001 .. ADR-005, the load-bearing decisions.
- `docs/research/related-work.md` — annotated related work.

# veri-kalem Annotation Specification

This document is the **canonical spec** for the annotation convention
that veri-kalem extracts. It is referenced by ADR-001 and by every
parser in `src/extraction/`.

## Keywords

| Keyword         | Meaning                                                                 |
|-----------------|-------------------------------------------------------------------------|
| `@research`     | A design choice that makes a scientific claim.                          |
| `@problem`      | The problem this unit of code solves (one sentence, precise).           |
| `@contribution` | Measurable output: what exists now that did not before.                 |
| `@cite{key}`    | BibTeX key of the source this idea draws from.                          |
| `@tradeoff`     | Explicit statement of what is sacrificed for what gain.                 |
| `@invariant`    | A property the system guarantees; verifiable by test.                   |
| `@limitation`   | Conscious boundary; what this does not do.                              |
| `@epistemic`    | What we now know that we did not know before. **Use sparingly.**        |
| `@benchmark`    | Link to a reproducible benchmark result.                                |
| `@market`       | Observation about adoption, economics, or licensing (veri-pazar use).   |

## Locations

Annotations appear in:

- Rust `///` doc comments (triple-slash, above the item)
- Rust `//!` inner doc comments (top of module)
- ADR files under `docs/decisions/ADR-NNN-*.md`
- `docs/research/hypotheses.yaml` (above structured entries)
- Commit message trailers, e.g. `Research-Contribution: ...`

Annotations **must not** appear in:

- `README.md` (user-facing surface)
- Test files, unless the test itself is a benchmark artifact

## Syntax

An annotation is the literal token `@<keyword>` followed by free-form
content until end of line. A `@cite{key}` token may appear inline inside
the content of any other annotation; the extractor harvests citation
keys separately into `Annotation.citations`.

### Examples

```rust
/// @problem rustdoc captures API but not scientific provenance.
/// @contribution A regex-based extractor that yields one Annotation
/// per `@keyword` line. @cite{schlauch2022documentation}
```

```markdown
- @tradeoff Annotations are conventions, not enforced syntax.
```

## Versioning

This spec is versioned by `git tag spec-vX.Y`. Backwards-incompatible
changes (renaming or removing a keyword) require a new ADR and a major
spec version bump. Adding a new keyword requires a new ADR and a minor
bump.

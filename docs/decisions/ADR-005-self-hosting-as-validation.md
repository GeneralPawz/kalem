# ADR-005 — Self-Hosting as Validation

## Status

Accepted.

## Context

Any tool that claims to extract scientific publications from annotated
codebases must demonstrate this on at least one codebase. The most
credible possible demonstration is its own. This is the
self-hosting-compiler standard transposed to documentation tooling: a
compiler that cannot compile itself is not considered production-ready.

## Decision

veri-kalem must be able to process `veri-kalem/` and produce both:

1. a coherent draft JOSS paper, and
2. a coherent dissertation chapter draft

…using only its own annotations and ADRs as input. This is the
**acceptance criterion for v1.0**, not a stretch goal.

## Analogy

A self-hosting compiler bootstraps itself: the same property is the
load-bearing demonstration of a documentation extractor. We adopt the
analogous discipline.

## Consequences

- @invariant Every public module in `veri-kalem/src/` must carry at
  minimum a `@problem` annotation and one of `@contribution` or
  `@research`. CI fails if any public module lacks these. This is
  enforced by `veri-kalem lint --strict --source src/` running in the
  CI pipeline against its own source.
- @contribution The first reproducible empirical artifact of the
  project is the corpus produced by veri-kalem extracting itself; it
  is published with every tagged release via
  `.github/workflows/paper-release.yml`.
- @tradeoff Self-hosting forces a chicken-and-egg discipline: the
  earliest commits cannot satisfy the lint rule because the lint rule
  did not yet exist. We accept that early history is grandfathered;
  the rule applies from v0.2 onward.

## Alternatives Considered

- **Validate against a third-party codebase first.** Rejected: weakens
  the project's central claim. If the tool's own repository is not
  good enough to be its first corpus, the convention is too costly.
- **Make self-hosting optional.** Rejected: removing the constraint
  removes the discipline that enforces annotation coverage.

# veri-kalem Research Notes

This file is the working notebook for the project. The user-facing
research entry point is `/RESEARCH.md` at the repository root; this
file is the longer-form version that veri-kalem itself processes.

## Method

The method is **result-first publishing** (Ergebnis vor
Veröffentlichung): the system being built is the primary scholarly
contribution; every paper derived from it is a compressed,
human-readable index that points back to it.

The validation strategy is **self-hosting documentation** (ADR-005):
veri-kalem must be able to extract the dissertation chapter that
describes it from its own annotated source.

## Open Questions

- How sparse can `@epistemic` annotations be while still producing a
  defensible doctoral chapter?
- What is the right cardinality for `@market` annotations in the
  veri-pazar adjacent work?
- Do commit-trailer annotations decay faster than in-source annotations
  as a project ages? (H1-adjacent.)

## See also

- `/RESEARCH.md` — root entry point
- `docs/research/hypotheses.yaml` — versioned hypotheses
- `docs/research/related-work.md` — annotated related work
- `docs/research/refs.bib` — BibTeX references

# ADR-004 — Projection, Not Transformation

## Status

Accepted.

## Context

Prior approaches to bringing code and paper closer together — literate
programming @cite{knuth1984}, executable papers, computational
notebooks — try to make the code and the paper *the same artifact*.
This creates persistent tension: papers must be readable by humans
unfamiliar with the code; code must be executable by machines
unfamiliar with academic conventions. Either the code suffers (it
becomes hard to maintain) or the paper suffers (it becomes hard to
read).

## Decision

veri-kalem treats the codebase as the **primary artifact** and the
paper as a **projection** — a shadow cast by the code onto a
particular publication format. The code does not change to accommodate
the paper. The paper format adapts to what the code contains.

## Analogy

A 3D object cast onto different 2D planes produces different shadows.
The object itself is unchanged. Each shadow is valid and complete from
its viewing angle. This is the same relationship that 2D plans hold
to a 3D BIM model in the AEC/construction industry — the relationship
the entire veri-kesesi ecosystem is built around.

## Consequences

- @contribution The same codebase can produce papers for ECPPM, JOSS,
  IEEE Access, and a dissertation chapter simultaneously, each correct
  for its format, none requiring the source to be modified.
- @tradeoff Papers generated this way will not contain narrative
  transitions that require understanding the whole system. The
  Discussion section always requires human authorship. veri-kalem
  emits structured material; it does not emit prose.
- @research The projection metaphor is the central intellectual claim
  of the project and the load-bearing thesis of the doctoral chapter.
  @cite{smith2018joss} @cite{barker2022fair4rs}

## Alternatives Considered

- **Bidirectional sync (paper edits flow back into code).** Rejected:
  reintroduces exactly the tension we are trying to remove.
- **Single canonical document with conditional includes.** Rejected:
  one document that serves four venues serves none of them well.

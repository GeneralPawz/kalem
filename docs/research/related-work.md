# Related Work

A short, annotated map of the literature veri-kalem builds on.

## Software as scientific output

- **Smith et al. 2018, JOSS design paper.** @cite{smith2018joss}
  Establishes that software articles are *advertising* for the actual
  scholarship, which is the software itself. veri-kalem operationalises
  this position: if the software is the scholarship, then the paper is
  a projection of the software, not the other way round.
- **Barker et al. 2022, FAIR4RS.** @cite{barker2022fair4rs} Software as
  first-class research output, with concrete principles
  (Findable, Accessible, Interoperable, Reusable). The annotation
  convention is one mechanism for satisfying *Reusable* at the
  scientific-rationale level.

## Decision documentation

- **Nygard 2011, ADRs.** @cite{nygard2011adr} The Architecture
  Decision Record is the prior art for structuring design rationale
  as a small, append-only log. veri-kalem adopts ADRs literally and
  treats them as a primary input to extraction.

## Literate programming

- **Knuth 1984.** @cite{knuth1984} The intellectual ancestor.
  veri-kalem inverts the direction of literate programming: rather
  than weaving prose into code so the code reads as a paper, it
  extracts the paper from prose that is *already* in the code.

## Reproducibility and documentation gap

- **Baker 2016.** @cite{baker2016reproducibility} The empirical baseline
  for why this matters now: a majority of researchers report having
  failed to reproduce someone else's results, and the missing artefact
  is most often the code with its rationale.
- **Schlauch et al. 2022.** @cite{schlauch2022documentation} The
  research software documentation gap stated empirically: scientists
  document, but they do not know what to document, why, or for whom.
  The annotation vocabulary is a direct response to this finding.

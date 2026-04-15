# veri-kalem — Bootstrap Prompt for Claude Code

## Context you must internalize before writing a single file

**veri-kalem** ("data pen / data quill" in Turkish) is a research software tool
that extracts scientific publications from annotated codebases. It is part of the
veri-kesesi ecosystem (a self-hostable BIM data pod for the AEC/construction
industry).

**The central thesis this repo embodies:**

> A codebase annotated according to a defined convention is already a scientific
> publication in machine-readable form. Paper generation is not transformation —
> it is projection: casting the existing artifact into the format a particular
> venue requires.
> This is just like 2D plans from the 3D Model in the AEC/construction industry.

This is called **result-first publishing** (Ergebnis vor Veröffentlichung):
the system being built is the primary scholarly contribution; the paper is a
compressed, human-readable index pointing back to it. It's a point in time and can't develop further, unlike the underlying product. 

**This repo must demonstrate its own thesis by being its own first example.**
Every architectural decision, every module, every annotation convention used
in veri-kalem's own source must be annotatable by veri-kalem itself. When the
tool is mature enough to run against its own codebase, it must be able to
generate a draft of the Dr. phil. dissertation that describes it. This property is
called **self-hosting documentation** — analogous to a self-hosting compiler. It can also be called **dog-feeding** in jargon. 

**Academic anchors** (these go into refs.bib immediately):
- JOSS design paper: Smith et al. 2018, PeerJ CS 4:e147
  — "software articles are advertising; the actual scholarship is the software"
- FAIR4RS Principles: Barker et al. 2022, Scientific Data
  — software as first-class research output
- ADR origin: Nygard 2011, cognitect.com/blog
  — architecture decisions as structured rationale records
- Literate Programming: Knuth 1984, Computer Journal 27(2)
  — the intellectual ancestor; we invert its direction
- Reproducibility crisis baseline: Baker 2016, Nature 533
  — context for why this matters now
- Research software documentation gap: Schlauch et al. 2022, Scientific Reports
  — "scientists document but don't know what, why, or for whom"

---

## What you must build — the scaffold

### Constraint: the scaffold must be self-annotating

Every significant file you create must contain at least the annotations that
veri-kalem will later be able to extract. You are writing the first corpus
veri-kalem will process. Write accordingly.

Annotation syntax (define this as the canonical spec in
`docs/research/ANNOTATION_SPEC.md`):

```
@research   — a design choice that makes a scientific claim
@problem    — the problem this unit of code solves (one sentence, precise)
@contribution — measurable output: what exists now that didn't before
@cite{key}  — BibTeX key of the source this idea draws from
@tradeoff   — explicit statement of what is sacrificed for what gain
@invariant  — a property the system guarantees; verifiable by test
@limitation — conscious boundary; what this does not do
@epistemic  — what we now know that we did not know before (rare; use sparingly)
@benchmark  — link to a reproducible benchmark result
@market     — observation about adoption, economics, or licensing (veri-pazar use)
```

These annotations appear in:
- Rust `///` doc comments (triple-slash, above the item)
- ADR files under `docs/decisions/ADR-NNN-*.md`
- `docs/research/hypotheses.yaml`
- Commit message trailers (e.g. `Research-Contribution: ...`)

They must NOT appear in README.md (user-facing) or in test files unless the
test itself is the benchmark artifact.

---

### Directory structure to create

```
veri-kalem/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── extraction/
│   │   ├── mod.rs
│   │   ├── rust_parser.rs
│   │   ├── adr_parser.rs
│   │   ├── commit_parser.rs
│   │   └── yaml_parser.rs
│   ├── model/
│   │   ├── mod.rs
│   │   ├── annotation.rs
│   │   └── corpus.rs
│   ├── projection/
│   │   ├── mod.rs
│   │   ├── quarto.rs
│   │   ├── latex.rs
│   │   └── targets/
│   │       ├── mod.rs
│   │       ├── ecppm.rs
│   │       ├── joss.rs
│   │       ├── ieee.rs
│   │       └── dissertation.rs
│   └── pipeline/
│       ├── mod.rs
│       └── runner.rs
├── docs/
│   ├── decisions/
│   │   ├── ADR-001-annotation-syntax.md
│   │   ├── ADR-002-rust-as-implementation-language.md
│   │   ├── ADR-003-quarto-as-rendering-engine.md
│   │   ├── ADR-004-projection-not-transformation.md
│   │   └── ADR-005-self-hosting-as-validation.md
│   ├── research/
│   │   ├── RESEARCH.md
│   │   ├── ANNOTATION_SPEC.md
│   │   ├── hypotheses.yaml
│   │   ├── refs.bib
│   │   └── related-work.md
│   └── quarto/
│       ├── paper-annotation-conventions.qmd
│       ├── paper-projection-architecture.qmd
│       └── dissertation-chapter-result-first.qmd
├── templates/
│   ├── ecppm/
│   ├── joss/
│   ├── ieee-access/
│   └── dissertation-bauhaus/
├── bench/
│   └── extraction_throughput.rs
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── paper-release.yml
├── Cargo.toml
├── README.md
├── RESEARCH.md          ← root-level, entry point for veri-kalem itself
├── CLAUDE.md
└── LICENSE              ← AGPL-3.0
```

---

### File specifications — write these exactly as described

#### `CLAUDE.md`

This file guides AI assistants working in this repo. Model it after the
veri-kesesi CLAUDE.md pattern. It must contain:

1. Project description and thesis statement
2. The annotation conventions (copy from ANNOTATION_SPEC.md)
3. The self-hosting constraint: "This repo must be processable by its own
   tool. Every architectural decision must carry the annotations that
   veri-kalem extracts."
4. Language: Rust stable only, Tokio for async I/O, no nightly features
5. A section: "Before writing any code, check whether the module you are
   about to write already has a @problem annotation in RESEARCH.md. If not,
   write one first."
6. Explicit prohibition: "Do not write papers or dissertation chapters
   directly. Write annotated code and ADRs. The papers emerge from those."

#### `RESEARCH.md` (root level)

This is the entry point for veri-kalem when it processes itself. Structure:

```markdown
# veri-kalem Research Entry Point

@research This repository is simultaneously the implementation and the
primary empirical corpus of the result-first publishing method it implements.
@cite{smith2018joss} @cite{barker2022fair4rs}

## Research Questions

RQ1: Can a codebase annotated with a lightweight convention serve as a
     complete source for multi-format scientific publication generation?

RQ2: What is the minimal annotation overhead required to preserve scientific
     provenance without disrupting normal software development workflow?

RQ3: Does self-hosting documentation — a tool that can process its own
     codebase — constitute sufficient empirical validation of the method?

## Module → Research Mapping

| Module | Primary Annotation Types | Feeds |
|--------|-------------------------|-------|
| extraction/ | @problem, @tradeoff | RQ1, RQ2 |
| model/ | @invariant, @research | RQ1 |
| projection/ | @contribution, @cite | RQ1, RQ3 |
| pipeline/ | @benchmark | RQ2 |

## Target Publications

- JOSS submission: veri-kalem as research software
- Dr. phil. chapter: "The Annotated Codebase as Scientific Artefact"
- Conference paper (ICSE/MSR): Annotation overhead study (RQ2)
```

#### `docs/research/hypotheses.yaml`

```yaml
# Hypotheses are versioned. Each entry records when it was stated,
# when it was tested, and how. This file IS the methodology section
# of the dissertation chapter.
# @research @cite{popper1959logic}

hypotheses:
  - id: H1
    stated: "2025-01-01"
    text: >
      A codebase annotated with the veri-kalem convention requires
      less than 3% overhead in characters per source file compared
      to unannotated documentation-quality code.
    status: untested
    test_artifact: null
    @tradeoff: "Overhead threshold is arbitrary; 3% chosen to match
                typical docstring density in well-documented Rust crates."

  - id: H2
    stated: "2025-01-01"
    text: >
      A paper generated by projecting a veri-kalem-annotated codebase
      into JOSS format requires less than 2 hours of human editing to
      reach submission quality.
    status: untested
    test_artifact: null
    @contribution: "If confirmed: establishes the practical viability
                    of result-first publishing for research software."

  - id: H3
    stated: "2025-01-01"
    text: >
      veri-kalem can process its own codebase and generate a coherent
      draft of the dissertation chapter describing it, requiring only
      the Discussion and Conclusion sections to be written by hand.
    status: untested
    test_artifact: null
    @epistemic: "Self-hosting documentation, if achieved, collapses the
                 distinction between implementation and publication."
```

#### `docs/decisions/ADR-001-annotation-syntax.md`

Write a full Nygard-format ADR. It must include:

- **Status:** Accepted
- **Context:** The problem that existing documentation conventions (mkdocs,
  rustdoc, cargo doc) do not capture the scientific provenance of design
  decisions. @cite{schlauch2022documentation} @cite{nygard2011adr}
- **Decision:** A set of `@keyword` annotations embedded in existing
  documentation locations (doc comments, ADR files, YAML). Not a new file
  format. Not a separate tool invocation. Zero tooling required to write;
  tooling required only to extract.
- **Consequences:** Lists both benefits and the key tradeoff:
  @tradeoff Annotations are conventions, not enforced syntax. A linter
  (veri-kalem lint) is required to catch missing annotations on significant
  modules. Without the linter in CI, annotation coverage degrades over time.
- **Alternatives considered:** YAML frontmatter in every source file
  (rejected: too invasive), separate research notebook (rejected: decouples
  from code evolution), structured commit messages only (rejected:
  insufficient granularity).

#### `docs/decisions/ADR-004-projection-not-transformation.md`

This ADR captures the core intellectual distinction of the project. Write it carefully.

- **Context:** Prior approaches (literate programming @cite{knuth1984},
  executable papers) tried to make code and paper the same artifact. This
  creates tension: papers must be readable by humans unfamiliar with the code;
  code must be executable by machines unfamiliar with academic conventions.
- **Decision:** veri-kalem treats the codebase as the primary artifact and
  the paper as a *projection* — a shadow cast by the code onto a particular
  publication format. The code does not change to accommodate the paper. The
  paper format adapts to what the code contains.
- **Analogy:** A 3D object cast onto different 2D planes produces different
  shadows. The object itself is unchanged. Each shadow is valid and complete
  from its viewing angle.
- **Consequences:** @contribution The same codebase can produce papers for
  ECPPM, JOSS, IEEE Access, and a dissertation chapter simultaneously, each
  correct for its format, none requiring the source to be modified.
  @tradeoff Papers generated this way will not contain narrative transitions
  that require understanding the whole system. The Discussion section always
  requires human authorship.

#### `docs/decisions/ADR-005-self-hosting-as-validation.md`

- **Context:** Any tool that claims to extract scientific publications from
  annotated codebases must demonstrate this on at least one codebase. The
  most credible possible demonstration is its own codebase.
- **Decision:** veri-kalem must be able to process `veri-kalem/` and produce
  a coherent draft JOSS paper and a coherent dissertation chapter draft. This
  is the acceptance criterion for v1.0, not a stretch goal.
- **Analogy:** A compiler that cannot compile itself (a self-hosting compiler)
  is not considered production-ready. The same standard applies here.
- **Consequences:** @invariant Every module in veri-kalem must carry at
  minimum a @problem and one of (@contribution | @research) annotation.
  CI fails if any public module lacks these. This is enforced by
  `veri-kalem lint --strict` running in the CI pipeline against its own src/.

#### `src/model/annotation.rs`

The core data type. Write production-quality Rust with full doc annotations
that themselves use the annotation convention. Example structure:

```rust
/// Represents a single extracted annotation from a source artifact.
///
/// @research Annotations are the atomic unit of scientific provenance
/// in the result-first publishing model. Each annotation maps a location
/// in the codebase to a claim, citation, or measurement.
/// @cite{nygard2011adr} @cite{smith2018joss}
///
/// @invariant An annotation always carries its source location (file +
/// line range) so that generated papers can link back to the exact code
/// that produced each claim.
#[derive(Debug, Clone, PartialEq)]
pub struct Annotation {
    pub kind: AnnotationKind,
    pub content: String,
    pub source: SourceLocation,
    pub citations: Vec<String>,  // BibTeX keys extracted from @cite{...}
}

/// The kind of scientific claim an annotation makes.
///
/// @research The taxonomy of annotation kinds corresponds to the
/// structural sections of a scientific paper: problem → introduction,
/// contribution → abstract + conclusion, tradeoff → discussion,
/// invariant → evaluation, limitation → future work.
/// @cite{swanson1990paperstructure}
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationKind {
    Research,
    Problem,
    Contribution,
    Tradeoff,
    Invariant,
    Limitation,
    Epistemic,
    Benchmark,
    Market,
    Cite,      // standalone citation without additional claim
}
```

#### `src/projection/mod.rs`

```rust
/// The projection engine: takes an extracted corpus and renders it
/// into a target publication format.
///
/// @problem Existing documentation tools produce fixed-format output.
/// A codebase cannot simultaneously be a JOSS paper, an ECPPM
/// conference paper, and a dissertation chapter using existing tooling.
///
/// @contribution A format-agnostic projection layer that accepts a
/// Corpus and a Target, producing valid Quarto/LaTeX output conforming
/// to the target's submission requirements.
///
/// @tradeoff Projection is lossy by design. Not all annotations are
/// relevant to all targets. A JOSS paper does not need @market
/// annotations. A Dr. rer. pol. dissertation needs nothing else.
/// Target implementations define their own annotation filter.
///
/// @cite{knuth1984} @cite{smith2018joss}
```

#### `.github/workflows/paper-release.yml`

```yaml
name: Generate Paper Release

on:
  push:
    tags:
      - 'paper-*'
      - 'thesis-*'
      - 'joss-*'

jobs:
  extract-and-render:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0  # full history for commit annotation extraction

      - name: Install Rust stable
        uses: dtolnay/rust-toolchain@stable

      - name: Install Quarto
        uses: quarto-dev/quarto-actions/setup@v2

      - name: Install LaTeX (TinyTeX)
        run: quarto install tinytex

      - name: Build veri-kalem
        run: cargo build --release

      - name: Run veri-kalem lint (self-check)
        run: |
          ./target/release/veri-kalem lint \
            --strict \
            --source src/ \
            --adrs docs/decisions/

      - name: Extract annotations
        run: |
          ./target/release/veri-kalem extract \
            --source src/ \
            --adrs docs/decisions/ \
            --commits . \
            --hypotheses docs/research/hypotheses.yaml \
            --refs docs/research/refs.bib \
            --output /tmp/corpus.yaml

      - name: Determine paper target from tag
        id: target
        run: |
          TAG="${{ github.ref_name }}"
          if [[ $TAG == joss-* ]]; then
            echo "qmd=docs/quarto/paper-projection-architecture.qmd" >> $GITHUB_OUTPUT
            echo "template=joss" >> $GITHUB_OUTPUT
          elif [[ $TAG == thesis-* ]]; then
            echo "qmd=docs/quarto/dissertation-chapter-result-first.qmd" >> $GITHUB_OUTPUT
            echo "template=dissertation-bauhaus" >> $GITHUB_OUTPUT
          else
            echo "qmd=docs/quarto/paper-annotation-conventions.qmd" >> $GITHUB_OUTPUT
            echo "template=ecppm" >> $GITHUB_OUTPUT
          fi

      - name: Render paper
        run: |
          quarto render ${{ steps.target.outputs.qmd }} \
            --to pdf \
            --output-dir _output/ \
            -M corpus-path:/tmp/corpus.yaml \
            -M template:${{ steps.target.outputs.template }}

      - name: Create release with paper
        uses: softprops/action-gh-release@v1
        with:
          body: |
            ## Auto-generated from `${{ github.sha }}`

            This release was generated by veri-kalem processing its own codebase.
            It demonstrates H3 (self-hosting documentation).

            **Template:** `${{ steps.target.outputs.template }}`
            **Source:** `${{ steps.target.outputs.qmd }}`
            **Corpus:** attached as `corpus.yaml`

            To reproduce: `git checkout ${{ github.sha }} && cargo run -- extract ...`
          files: |
            _output/*.pdf
            /tmp/corpus.yaml
```

#### `README.md`

User-facing. Does NOT contain annotations. Contains:
- One-sentence description: "veri-kalem extracts scientific publications from
  annotated codebases."
- Quick demo: `veri-kalem extract --source ./src --output corpus.yaml`
- Link to RESEARCH.md for the scientific rationale
- Badge showing latest paper release
- Installation: `cargo install veri-kalem`
- The license: AGPL-3.0

**Explicitly does NOT contain:** annotation syntax documentation (that's in
ANNOTATION_SPEC.md), the thesis statement (that's in RESEARCH.md), or any
dissertation content.

---

### The Cargo.toml

```toml
[package]
name = "veri-kalem"
version = "0.1.0"
edition = "2021"
description = "Extracts scientific publications from annotated codebases"
license = "AGPL-3.0"
repository = "https://github.com/[your-org]/veri-kalem"
keywords = ["research", "documentation", "publishing", "bim", "science"]
categories = ["command-line-utilities", "development-tools"]

# Research metadata — machine-readable, appears in JOSS paper
[package.metadata.research]
thesis = "result-first-publishing"
doctoral-target = ["dr-phil-medienwissenschaft"]
ecosystem = "veri-kesesi"

[dependencies]
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_yaml = "0.9"
serde_json = "1"
clap = { version = "4", features = ["derive"] }
anyhow = "1"
walkdir = "2"
regex = "1"
tera = "1"            # templating for Quarto output

[dev-dependencies]
insta = "1"           # snapshot testing for paper output regression
```

---

## What success looks like when you are done

1. `cargo build` compiles without errors or warnings
2. `cargo test` passes
3. `veri-kalem lint --strict --source src/` produces zero errors (the
   scaffold itself is fully annotated)
4. `veri-kalem extract --source src/ --adrs docs/decisions/ --output corpus.yaml`
   produces a non-empty corpus with at least 15 annotations
5. The corpus.yaml contains entries from both Rust source AND ADR files
6. The GitHub Action workflow file is syntactically valid
7. `docs/research/hypotheses.yaml` is valid YAML with three hypotheses
8. `docs/research/refs.bib` contains all six cited works listed above
9. Every ADR file is in valid Nygard format (Title, Status, Context,
   Decision, Consequences sections present)
10. Running `veri-kalem extract` against `veri-kalem/` and comparing the
    output to the RQ formulations in RESEARCH.md shows at least partial
    coverage of all three research questions

When these ten conditions hold, the repo scaffold has demonstrated its
own thesis at the structural level. The tool does not yet fully work —
but its architecture already instantiates what it argues for.

---

## What you must NOT do

- Do not write a paper or dissertation chapter directly. The papers emerge
  from the annotations. Write annotations, write code, write ADRs.
- Do not put annotation syntax in README.md.
- Do not use `unwrap()` in non-test code. All errors propagate via `anyhow`.
- Do not add dependencies without a `@tradeoff` comment in the commit
  message explaining why this crate and not an alternative.
- Do not create a `docs/paper.md` or similar. The Quarto files in
  `docs/quarto/` are templates with placeholders; they are filled by
  `veri-kalem extract`. They should not contain manually written content
  that duplicates what is in the annotations.
- Do not skip the self-hosting lint step in CI. It is the acceptance
  criterion, not a nice-to-have.

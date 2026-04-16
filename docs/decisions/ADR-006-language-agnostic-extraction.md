# ADR-006 — Language-Agnostic Extraction via Comment Strippers

## Status

Accepted.

## Context

veri-kalem's annotation convention (ADR-001) lives in doc comments.
But doc comments are syntactically different in every language:

- Rust: `///` and `//!`
- Python: triple-quoted `"""..."""` docstrings, `#:` Sphinx markers
- JavaScript / TypeScript: `/** ... */` JSDoc blocks (with `*` line
  prefixes)
- Java / Kotlin: `/** ... */` Javadoc (near-identical to JSDoc)
- Go: contiguous `//` line-comment blocks above a declaration
- C / C++: `/** */` or `/*! */`, `//!`

What *is* constant across languages is the `@keyword` vocabulary.
Research software written in any of these languages must be
extractable without veri-kalem maintaining N parallel regex-tangled
implementations.

We also must not replace the language-native API documentation tools
(`rustdoc`, `mkdocs`/`sphinx`, `typedoc`, `godoc`). They render API
reference; veri-kalem renders the *research* layer. Both pipelines
run in parallel on the user's project. `@keyword` tokens are simply
ignored as text by the native tools.

## Decision

Introduce a `Language` trait with one implementation per supported
language. Each implementation's only job is to **strip comment
syntax** and return cleaned text blocks plus line offsets. The
existing `parse_annotations_from_text` then runs unchanged across
any language's output.

```rust
pub trait Language: Send + Sync {
    fn name(&self) -> &'static str;
    fn file_extensions(&self) -> &'static [&'static str];
    /// Returns (cleaned_text, line_offset) for each doc block.
    fn extract_doc_blocks(&self, source: &str) -> Vec<(String, usize)>;
}
```

The set of supported languages is **enumerated, not plugin-loaded**.
A new language requires a new ADR entry and a new file in
`src/extraction/language/`, matching the closed-vocabulary discipline
established by ADR-001.

Initial set:

- `language::rust::Rust` (`.rs`)
- `language::python::Python` (`.py`)
- `language::javascript::Javascript` (`.js`, `.ts`, `.mjs`, `.cjs`,
  `.jsx`, `.tsx`)
- `language::go::Go` (`.go`)

Svelte/Vue **intentionally excluded**. They are multi-block SFC files
whose `<script>` blocks would need pre-extraction before the JS
stripper runs. Frontend code rarely carries research claims (see
ADR-007); a UI-only project can exclude its frontend entirely via
`veri-kalem.toml`.

## Consequences

- @contribution One common annotation vocabulary spans Rust, Python,
  JavaScript/TypeScript, and Go. Cross-language research projects
  (e.g. a Python analysis pipeline calling a Rust kernel) produce a
  single unified corpus.
- @tradeoff A generic plugin system (load comment regexes at runtime)
  was rejected. Each new language costs one ADR and one file, but
  the closed-vocabulary reviewability discipline from ADR-001
  survives.
- @limitation Tree-sitter / LSP-based parsing was also rejected for
  now. The stripper-only approach is regex-driven and misses
  pathological cases (e.g. annotations inside Python raw strings).
  Upgrading to Tree-sitter is a future-work item; current precision
  is sufficient for @problem/@contribution density extraction.
- Native API-doc tools (`cargo doc`, `mkdocs`, `sphinx`, `typedoc`,
  `godoc`) continue to own their respective HTML outputs. veri-kalem
  does not render API reference.

## Alternatives Considered

- **Generic plugin system.** Rejected: open-ended vocabulary drift
  would undermine the reviewability guarantee from ADR-001.
- **Tree-sitter / LSP.** Rejected for v1: overkill for comment
  stripping; adds heavy native deps to a crate whose main promise is
  `cargo install`.
- **Parse only Markdown-embedded snippets.** Rejected: the thesis
  requires annotations in the *source* artifacts, not in a separate
  Markdown layer.

# ADR-007 — Lint Scope Configuration

## Status

Accepted.

## Context

ADR-005 requires that every public module in `veri-kalem/src/` carries
at minimum `@problem` and one of `@contribution` | `@research`. That
rule works for veri-kalem itself because its entire codebase carries
scientific claims — it is a tool-only repository.

It does **not** work for the typical target user: a research project
that mixes scientific code (algorithms, data models, analysis) with
presentation code (UI components, routing, styling, test fixtures).
Requiring every `Button.svelte` or `setup.py` to carry a research
claim would force either dishonest annotations or silent lint failure.

The annotation convention must stay *honest*: a file carries `@`-tags
iff it makes a scientific claim.

## Decision

Introduce three per-file **lint modes**:

| Mode | Semantics |
|------|-----------|
| `strict` | File must carry `@problem` **and** one of `@contribution` / `@research`. |
| `optin`  | If the file carries at least one `@`-tag, it must be complete (strict rule). If it carries none, it is skipped. |
| `ignore` | File is neither extracted nor linted. |

Modes are configured via `veri-kalem.toml` at the repository root:

```toml
[lint]
default = "optin"                     # fallback for files not matched below

[[lint.paths]]
glob = "src/core/**/*.rs"
mode = "strict"                       # algorithmic core must be complete

[[lint.paths]]
glob = "ui/**/*"
mode = "ignore"                       # frontend UI is not research

[[lint.paths]]
glob = "**/tests/**/*"
mode = "ignore"
```

First matching glob wins. Files not matched use `default`. Default
default is `optin` — honest per-file declaration.

For **veri-kalem's own repository**, `veri-kalem.toml` sets
`default = "strict"` so that ADR-005 continues to hold unchanged.

## Consequences

- @contribution Users can adopt veri-kalem in mixed-code projects
  without being forced to annotate UI glue. The annotation becomes
  a self-declared "this is a research contribution" marker, not a
  universal tax.
- @invariant ADR-005's self-hosting validation still passes because
  `veri-kalem.toml` in this repo selects strict-all for `src/`.
  Self-hosting is a per-project configuration, not a hard-coded
  library constant.
- @tradeoff Opt-in trusts the author. A contributor who forgets to
  add `@problem` to a new algorithmic module will not be caught by
  the linter unless the module is under a strict-mode glob. The
  mitigation is to place algorithmic sub-trees under strict globs
  explicitly (as this repo does for `src/`).
- @limitation Glob matching does not distinguish *declarations* from
  *glue*. A `BigRenderer.svelte` that does carry a novel rendering
  algorithm must be opted-in manually by either annotating it (which
  then triggers the optin rule) or by placing it under a strict glob.

## Alternatives Considered

- **File-level opt-out markers** (`@ui`, `@glue`). Rejected: still
  requires touching every file, and a forgotten marker silently
  violates the rule.
- **Strict-all with exclusion list.** Rejected: couples lint policy
  to every new UI file added — noisy.
- **No config, always optin.** Rejected: would loosen ADR-005 for
  veri-kalem itself, breaking the self-hosting validation.

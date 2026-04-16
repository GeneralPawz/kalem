# Contributing to veri-kalem

Thank you for considering a contribution. veri-kalem is research
software — every change, however small, feeds into the scientific
record that veri-kalem publishes from its own codebase (see
[ADR-005](docs/decisions/ADR-005-self-hosting-as-validation.md)).
The discipline below is not bureaucracy; it is the method.

## Quick start

```sh
git clone https://github.com/generalpawz/veri-kalem.git
cd veri-kalem
cargo build --release
cargo test
```

## The annotation discipline

Before touching code, read the canonical spec:
[`docs/research/ANNOTATION_SPEC.md`](docs/research/ANNOTATION_SPEC.md).

**Every public module** must carry at minimum:

- a `@problem` annotation (one sentence: what this module solves), and
- one of `@contribution` or `@research` (what it adds or claims).

This is enforced by CI:

```sh
./target/release/veri-kalem lint --strict --source src/ --adrs docs/decisions/
```

Run it locally before pushing. If it fails, your PR will fail too.

## Before writing code

1. Check whether the module you are about to write already has a
   `@problem` in [`RESEARCH.md`](RESEARCH.md). If not, add one there
   first. Code without a stated problem is not merged.
2. If your change involves an architectural choice, write an ADR under
   `docs/decisions/` in the Nygard format (Status, Context, Decision,
   Consequences). Look at ADR-001 through ADR-005 for examples.

## Commit messages

Use conventional, imperative-mood summaries. If the change carries
scientific weight, add a commit trailer:

```
Research-Contribution: <one-sentence claim>
```

The `commit_parser` extracts these into the corpus. They end up in
the CHANGELOG and in projected papers.

## Adding a dependency

Do not add a `[dependencies]` entry without a `@tradeoff` annotation
in the commit message that explains why this crate and not an
alternative. See the Cargo.toml comments for examples.

## What not to do

- Do not write papers or dissertation chapters by hand. Write
  annotated code and ADRs; the papers emerge from extraction.
- Do not put `@` annotations in `README.md` — it is user-facing.
- Do not use `unwrap()` in non-test code. Propagate errors via
  `anyhow`.
- Do not skip the `lint --strict` step. It is the acceptance
  criterion, not a nice-to-have.

## Running the full self-check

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

If all four commands succeed, your working tree is in a publishable
state.

## License

By contributing you agree that your contribution is licensed under
[AGPL-3.0](LICENSE), the same license as the project.

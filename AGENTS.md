# Operating contract for agents

You are working on a personal POSSE bliki. This file is read by every
agent and human who touches the repo. Read it fully before changing
anything.

## The contract

1. **Spec is the source of truth.** [`spec/`](spec/) defines what
   "correct" means. The build is regenerable; the spec is not.
2. **Tests enforce the spec.** [`tests/harness/`](tests/harness/) is an
   automated harness, one Rust module per spec area, run with the unit
   tests in `build/` by `cargo test`. A change is correct iff `make ci`
   (lint, test, build) is green.
3. **Edit `build/` only.** Don't add new dependencies, frameworks, or
   abstractions outside this directory unless an ADR justifies it.
4. **Don't bypass the harness.** If a test fails, fix the implementation
   or update the spec + ADR — never silence the test.

## How to add a feature

1. Read relevant specs in `spec/`. Update them if the feature changes
   what "correct" means.
2. If the change is architectural (new dep, new layer, new external
   service) or a lasting choice that lives partly outside the repo
   (hosting, domain, DNS, third-party accounts), add an ADR in `docs/adr/`
   named `YYYY-MM-DD-short-slug.md` (see `docs/adr/README.md`).
3. Add or update a test in `tests/` that fails today and passes when
   the feature is done.
4. Edit `build/` (Rust, std only — no crates) to make it pass.
5. Run `make ci` locally. Green before commit.
6. Commit with a message that names the spec file or ADR.
   The commit message carries the *why* of a change; code comments only
   for a *why* the code and its history can't show, never a restatement.

## How to fix a bug

Same loop, starting from step 3: write a regression test that reproduces
the bug, then fix it.

## Commands

```sh
make setup                           # install the pinned Rust toolchain (once)
make ci                              # full local CI — same as GitHub Actions
make lint                            # rustfmt check + clippy, warnings are errors
make test                            # harness + unit tests (cargo test)
make build                           # build site → public/
make serve                           # build + serve at :8080 with watch
make validate                        # Nu HTML Checker on built pages (Java + Node, CI job `html`)
make help                            # list all targets
```

The CI workflow runs `make ci`, plus `make validate` in its `html` job —
there is no separate command list. If you
need to focus a single test:

```sh
cargo test --release --test harness design::focus   # tests whose name matches
```

## Files you will touch often

- `content/` — the notes; each is on the site once it has `published: true`
  (ADR 2026-11-14-published-checkbox). Edit notes here. The Obsidian vault is the
  repo root (ADR 2026-11-14-vault-at-repo-root).
- `spec/` — outcome contracts. Edit when intent changes.
- `tests/harness/` — harness. Edit when adding/fixing features. Shared
  fixtures and the std-only HTML, XML, microformats and JSON Schema
  checkers live in `tests/harness/support/`.
- `build/` — implementation (Rust, zero dependencies). Replaceable.

## Files you should rarely touch

- `docs/adr/` — append-only. New ADRs only.
- `rust-toolchain.toml` — the pinned Rust version; bump it in its own
  change and review the output diff.
- `Cargo.toml`, `Cargo.lock` — the build has no dependencies and gains none
  without an ADR.

## Hard rules

- No network access during build.
- No randomness, no `datetime.now()` in output.
- No dependencies anywhere: build, tests and tools use the Rust standard
  library only (ADR 2026-10-06-rust-build-zero-dependencies, ADR 2026-10-11-rust-only-toolchain).
- No new dependencies without an ADR.
- GitHub Actions are pinned to a full commit SHA with the version in a
  comment (`uses: actions/x@<sha> # v1.2.3`); Dependabot proposes bumps
  (ADR 2026-10-14-supply-chain-pinned-actions), and CI's `dependabot-merge`
  job merges them once every other CI job passes, so it must `need` each
  new job (ADR 2026-12-26-dependabot-merge-job).
- Notes link with relative Markdown paths (`[text](other-note.md)`), not
  wikilinks or site URLs, so links work on GitHub, in Obsidian and on the
  site (ADR 2026-10-16-relative-markdown-links).
- No unresolved wikilinks, no broken internal links — both are build errors.
- A change that reworks what a note says sets its `updated_at` to the
  current UTC time (`date -u +%Y-%m-%dT%H:%M:%SZ`). A typo, a formatting
  fix or a change made across many notes leaves it alone, so the note
  doesn't move up Home and Notes (ADR 2026-11-12-obsidian-stamps-updated-at).
- No `<script>` tags in output except the style picker
  (`build/static/style-picker.js`, inline in `<head>`), which only
  remembers the picked style and starts the offline-reading worker
  `/sw.js`, and, on `/search/` alone, `/search.js`, which searches
  `/search.json` in the browser; everything else works with JS off
  (ADR 2026-10-18-style-picker, ADR 2026-10-29-offline-reading,
  ADR 2026-11-21-search-page). It and the house style are allowed
  inline by their hashes in the CSP, which the build computes
  (ADR 2026-11-11-inline-house-style-and-script).
- No minifying or uglifying output: HTML and CSS ship readable so readers can audit and remix them (Stallman's reason; ADR 2026-10-14-mobile-first).
- Mobile-first CSS: `min-width` queries only (spec/performance.md).
- No editing snapshot files in `tests/snapshots/` without a corresponding
  spec change explaining why output changed.

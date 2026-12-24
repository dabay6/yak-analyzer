# Shared test helpers in tests/common

**Status:** draft.

**Work item:** `2026-12-18-shared-test-helpers-in-tests-common`. It answers no issue.

**Builds from:** `rust-integration-tests`, a rule of yakshaver's generic rule pack, which this repository
follows (`yak rules list` names it). It says that code the integration tests share sits in
`tests/common/mod.rs`, which Cargo does not run as a test of its own. This spec reads the rule as naming
the folder: files beside `mod.rs` that a test file takes in with `#[path]` satisfy it too, since Cargo runs
none of them as a test either. This spec covers no requirement of the analyzer's design spec: it moves test
code, and what the analyzer does stays the same.

**Owner** marks what the owner, who maintains this repository and approves its specs, decided in this
item's brainstorm. Everything else is the **session's call**: the session that wrote this spec decided it.

## Intent

The Rust tests in `tests/` share helpers, which this repository keeps in `tests/support/`. The rule names
the folder `tests/common/`. The review of pull request 120 reported the difference on 2026-12-18, and the
owner had it queued. Until the folder has the rule's name, a review against the rules can report it again,
and someone who knows the convention looks for the helpers in the wrong place.

The folder holds four files, which the test files take in by two routes:

| File | What it holds | How a test file takes it in |
|---|---|---|
| `mod.rs` | running the binary on a hand-off file | `mod support;`, in `declarations.rs`, `hand-off.rs` and `hand-off-schema.rs` |
| `project.rs` | a made-up project as a git repository | `#[path = "support/project.rs"] mod project;`, in 24 files |
| `python.rs` | starting the Python reader | `#[path = "support/python.rs"] mod python;`, in `python-proof.rs` |
| `store.rs` | a store of made-up projects | `#[path = "support/store.rs"] mod stores;`, in `proof.rs`, `python-proof.rs` and `store.rs` |

## Goals, non-goals and anti-goals

**Goals:**

- The shared helpers sit in `tests/common/`, and nothing that describes or uses them today names the old
  folder.

**Non-goals:**

- Changing how the test files take the helpers in, or what the helpers do. The owner has no complaint
  about them beyond the folder's name.
- Specs and plans already in `docs/`, and `CHANGELOG.md`, which record what was true when they were
  written.

**Anti-goals,** failures even if it technically works:

- A test that ran before the change and does not run after it.
- A new lint exception, or a changed one. The exceptions here are the `#[expect(dead_code, ...)]`
  attributes above some of the `mod` lines, for helpers that a test file takes in and does not use.

## Requirements

- **MOVE-1** `mod.rs`, `project.rs`, `python.rs` and `store.rs` move from `tests/support/` to
  `tests/common/` with their content unchanged, so git follows each file's history. `tests/support/` is
  gone.
- **MOVE-2** Every test file takes the helpers in from the new folder by the route it uses today:
  `mod support;` and `use support::` become `mod common;` and `use common::`, and each
  `#[path = "support/<file>.rs"]` becomes `#[path = "common/<file>.rs"]`. The module names `project`,
  `python` and `stores` stay, and nothing else in the test files changes.
- **MOVE-3** MOVE-1 and MOVE-2 are one commit, so that every commit builds and runs all the tests.
- **MOVE-4** `cargo test --release --locked` runs the same tests with the same results as before the
  change: the names and results it prints for each test file, saved before the move, are compared with
  those after it. The other gates `CONTRIBUTING.md` lists pass.
- **DOC-1** The "Fixtures" section of `CONTRIBUTING.md` names `tests/common/project.rs`, and
  `scripts/contributing.test.mjs`, which checks the guide's phrases, looks for that path. Both change in
  one commit, since the check fails with only one of them changed.
- **SHIP-1** The work is one pull request, whose commits have types that release nothing, since the
  analyzer itself does not change: those `release-please-config.json` marks `hidden`, such as `refactor`,
  `test` and `docs`.

## Alternatives considered

- **Take everything in through one `mod common;`,** with `project`, `python` and `store` as its child
  modules. It would do away with the `#[path]` lines. Rejected because Cargo compiles the shared code
  separately into each test file, so a file would then be warned about every helper it does not use, and
  need more lint exceptions than today. It also changes every test file for no gain the owner asked for.
- **Keep `tests/support/` and record an exception to the rule.** It costs less now. Rejected because the
  name has no reason behind it to record, and the rename is small.

## Risks

- **A path is missed.** A test file with an old path does not compile, so the lint gate and the tests both
  stop on it. `scripts/contributing.test.mjs` catches the guide.
- **A test is lost in the move.** Cargo takes a folder in `tests/` for a test only when it holds a
  `main.rs`, and neither the old folder nor the new one does, so the list of test targets stays the same.
  MOVE-4 compares the tests that run before and after.
- **Another branch adds a test file with the old path.** It merges without a conflict and then does not
  compile. The branch that merges second takes in `main` and corrects the path. On 2026-12-24 the only
  unmerged branches on the remote were dependency updates.
- **A review still reports the three files beside `mod.rs`.** The rule names `tests/common/mod.rs`, and a
  reader could take it to mean that one file. Accepted: such a finding is answered with the reading under
  "Builds from", and if it keeps coming back, the rule's wording is changed in yakshaver's rule pack.

## Left to the builder

- How the work is divided into commits, beyond MOVE-3 and DOC-1.

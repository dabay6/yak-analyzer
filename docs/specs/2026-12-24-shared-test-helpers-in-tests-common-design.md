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

## Amendments

<!-- The entry below quotes words the spelling check refuses. cspell:ignore Texter elsewise fooo nosuch feff spelt jsons repositorys copys pnpms aspnets -->
<!-- cspell:ignore labelled honour normalised CPLX FIXT PTEST NVARCHAR esbuild hexdigit modelcontextprotocol reindented setuptools subpaths vitest -->

### 2026-12-24: The spelling in the test files the move touches is settled first

The plan for this spec was refused on 2026-12-24. yak checks a plan before the owner approves it, and that
check runs cspell, the spell checker, over the whole of each file the plan changes, not only over its changed
lines. The move changes a few lines in each of 27 test files, and 15 of those files hold 60 older spelling
errors, of 25 different words. That is cspell's count, which names one word at most five times in a file, so a
few words stand in more places. The other files the pull request changes, the four helpers, `CONTRIBUTING.md`
and `scripts/contributing.test.mjs`, have none. MOVE-2 lets nothing else in the test files change, so no plan for the move could
pass. The owner decided that this pull request settles those errors first, in a commit of its own.

The work item `2026-12-18-spelling-in-rust-test-files` is queued to settle the spelling in all the Rust code.
What is left to it is `src/` and `tests/life.rs`, which this pull request does not touch, and "spelt" in a
message of `src/files.rs` with its copy in `tests/file-list.rs` (SPELL-4). A trial of SPELL-1 to
SPELL-4 on 2026-12-24, in a copy outside the repository, left no cspell error in the test files the move touches.

- **SPELL-1** A commit before the move settles every place those 25 words stand, as SPELL-2 to SPELL-4 say, so that cspell
  reports nothing in the 27 test files: `node_modules/.bin/cspell lint --no-progress <files>`, run after
  `npm ci`, with the repository's own `cspell.json`. The tests still prove the same things. MOVE-1 to MOVE-3 still describe the
  move's own commit: MOVE-2's "nothing else in the test files changes" is about that commit alone.
- **SPELL-2** Misspellings and British spellings are corrected where nothing outside the test reads them:
  - in comments: `honour` in `audit.rs`, `normalised` in `python-proof.rs` and `spelt` in `serve.rs`;
  - `labelled` becomes `labeled`, as a helper function in `audit.rs` and as a function of a made-up project,
    with its expected name, in `complexity.rs`;
  - eight tests whose names hold a possessive written without its apostrophe, such as `repositorys`, get a
    name that says the same without it: two in `packages.rs` and one each in `entries.rs`, `file-list.rs`,
    `proof.rs`, `store.rs`, `stylesheets.rs` and `templates.rs`.
- **SPELL-3** Words that are right as they are go into `.cspell/project-words.txt`: the names of tools and of
  things in them (`esbuild`, `hexdigit`, `modelcontextprotocol`, `NVARCHAR`, `setuptools`, `vitest`), the
  prefixes of requirement IDs (`CPLX`, `FIXT`, `PTEST`), and the terms `reindented` and `subpaths`. The commit
  message check reads the same list, so it accepts them too.
- **SPELL-4** A word that means something only inside a test is named in a `// cspell:ignore` comment in each
  file that holds it, below its opening comment: made-up names (`nosuch` in `audit.rs`, `elsewise` in `complexity.rs`, `fooo` in
  `resolve.rs`, `Texter` in `python-proof.rs`), the escape `feff` in `imports.rs` and `packages.rs`, and
  `spelt` in `file-list.rs`. That last one is in a message the analyzer prints, which the test compares, and
  the analyzer does not change here. Whoever corrects the message corrects the test and removes the comment.
- **SPELL-5** MOVE-4's "before" is the commit of SPELL-1. That commit is compared with the one before it in the
  same way: the same tests give the same results, and the names differ only in SPELL-2's eight.

**Alternatives considered:**

- **Do the queued spelling item first.** This pull request would stay a rename. Rejected because the rename
  would wait on a larger job that covers `src/` too (owner).
- **Turn the spelling check off for the test files, or put every word in the list.** Rejected because both hide
  later mistakes, and the list is also what commit messages are checked against.
- **Have yak's plan check report only the changed lines.** It would end the problem at its source. Rejected here
  because the check is in the yakshaver repository, and this pull request would wait on a change and a release
  there. These errors would still be left to correct.

**Risk:** a corrected word turns out to be part of what a test checks. The test then fails in SPELL-5's
comparison. The two such words known are in `complexity.rs`, where the made-up function and its expected name
change together, and `spelt`, which stays.

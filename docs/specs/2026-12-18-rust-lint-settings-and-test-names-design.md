# Rust lint settings and test file names

**Status:** draft.

**Work item:** `2026-12-13-rust-lint-settings-and-test-names`. It answers no issue.

**Amends:** `docs/specs/2026-11-28-lints-table-and-rustfmt-design.md`, its LINT-1: the lints table gains
three lints.

**Builds from:** two rules of yakshaver's generic rule pack, which this repository follows
(`yak rules list` names them): `rust-tool-settings`, the settings a Rust project carries, and
`rust-test-file-names`, how its test files are named. This spec covers no requirement of the analyzer's
design spec: it changes how the code is checked and how its tests are found, not what the analyzer does.

**Owner** marks what the owner, who maintains this repository and approves its specs, decided in this
item's brainstorm. Everything else is the **session's call**: the session that wrote this spec decided
it. **The builder** is whoever plans and carries out this spec.

## Intent

The readers that check code against the rules found two gaps while reviewing the MCP server's work on
2026-12-13. Both were there before that work.

- **Three lints are missing.** `rust-tool-settings` now also asks for the compiler's `unsafe_code` and
  for `unwrap_used` and `undocumented_unsafe_blocks` from clippy, Rust's linter. Without them, nothing
  catches an `unwrap()` outside test code, which panics without saying why the value should have been
  there, or a block of `unsafe` code.
- **Sixteen test files have a second dot in their name,** such as `tests/cli.test.rs`. Cargo cannot make
  a test target, the program it builds from one test file, from such a name. So `Cargo.toml` turns
  Cargo's own search for tests off (`autotests = false`) and lists all 29 test files by hand, each in a
  `[[test]]` entry. A new test file that nobody lists never runs, and nothing says so.

The dots came from decision 4 of the first plan (`docs/plans/2026-11-11-skeleton-1-binary-packages-ci.md`):
yak's plan format then took a task's test files from names like `*.test.*`. That no longer holds. Later
plans went through with names such as `tests/unreported.rs` and `tests/serve.rs`, and 13 of the 29 files
have no second dot today.

## Goals, non-goals and anti-goals

**Goals:**

- `Cargo.toml` and `clippy.toml` carry the lints `rust-tool-settings` asks for, and the lint gate passes.
- Every test file is `tests/<name>.rs`, and a new one runs with no edit to `Cargo.toml` (owner).
- `CONTRIBUTING.md` describes both as they are after the change.

**Non-goals:**

- Other lints, rustfmt's settings, and anything else the readers found.
- The JavaScript tests in `scripts/`, which keep their `.test.mjs` names.
- The dotted names in earlier specs and plans, which record what was true when they were written.

**Anti-goals,** failures even if it technically works:

- A test that ran before the change and does not run after it.
- A change to what the analyzer reads, parses or reports.

## Requirements

### Lints

- **LINT-1** The lints tables of `Cargo.toml` read:

  ```toml
  [lints.rust]
  missing_docs = "warn"
  unsafe_code = "deny"

  [lints.clippy]
  pedantic = { level = "warn", priority = -1 }
  undocumented_unsafe_blocks = "warn"
  unwrap_used = "warn"
  ```

- **LINT-2** A new `clippy.toml` at the repository root holds exactly `allow-unwrap-in-tests = true`, so
  test code may still call `unwrap()`.
- **LINT-3** The lint gate of `CONTRIBUTING.md`,
  `cargo clippy --release --all-targets --locked -- -D warnings`, passes on all five of CI's targets with
  no new `#[allow]` or `#[expect]`.
- **LINT-4** `scripts/rust-settings.test.mjs` compares the lints tables with LINT-1's text, and
  `clippy.toml` with LINT-2's.

### Test file names

- **NAME-1** Each of the 16 `tests/<name>.test.rs` files is renamed to `tests/<name>.rs`, in a commit that
  leaves the content of every renamed file as it was, so git follows each file's history.
- **NAME-2** `autotests = false` and every `[[test]]` entry leave `Cargo.toml`, in the same commit as the
  renames, so that every commit builds and runs all the tests (owner, for removing them).
- **NAME-3** Cargo finds the same test targets, under the same names, as before the change: 29, unless
  `main` has gained or lost a test file by then. `cargo test --release --locked` runs the same tests with
  the same results, and `cargo test --release --locked --test resolve` still runs one file's tests.

### Contributors

- **DOC-1** The "Lints" section of `CONTRIBUTING.md` names the three new lints and their levels, and says
  that `clippy.toml` lets test code call `unwrap()`.
- **DOC-2** Its "Fixtures" section says that Cargo finds each `tests/<name>.rs` by itself, so a new file
  needs no entry in `Cargo.toml`, and that the name has no second dot. This replaces the sentence that
  asks for a `[[test]]` entry.

### Delivery

- **SHIP-1** The work is one pull request. Its commits have types that release nothing (`chore`, `test`,
  `docs` and the like), since the analyzer itself does not change.

## Alternatives considered

- **Keep the `[[test]]` entries and only correct their paths.** It is the smaller change and keeps a stray
  file in `tests/` from running. Rejected because a forgotten entry means a test that silently never runs,
  which is worse than a stray file that does (owner).
- **Leave out `clippy.toml` and change the test code instead.** Clippy would then flag ten calls on `main`
  at `f2538d0`, all in the unit tests of `src/narrow/` and `src/duplication/`. Rejected because the rule
  asks for the file, and a failed `unwrap()` in a test already does its job by failing the test.
- **Two pull requests, one for each rule.** Rejected because both edit `Cargo.toml` and the same guide, and
  each part is small enough to review beside the other.

## Risks

- **A test is lost in the move.** Handled by NAME-3: the list of targets and the counts of tests are
  compared before and after. A trial on 2026-12-18, the change applied to a copy of `main` at `f2538d0`,
  found the same 29 names. Its tests passed except those in `proof` and `store` that start the C# reader,
  which was not built in that copy.
- **A lint fires only in code that another target builds.** The same trial ran clippy on Linux only, and
  it was clean. A search of all of `src/` and `tests/` found no `unsafe`, and `unwrap()` only in the two
  unit-test files above, so no other target should differ. CI's run on all five shows it.
- **Work in flight conflicts.** `main` already has commits this branch lacks that edit
  `tests/duplication.test.rs`, so the branch takes in `main` before the renames. Another branch that edits
  a renamed file usually has its edit carried over by git. One that adds a `[[test]]` entry must drop it
  when it takes in this change, and a dotted test file it adds must be renamed.
- **A file put straight into `tests/` becomes a test of its own.** Accepted (owner). Shared helpers are
  safe where they are, in `tests/support/`: Cargo takes a folder for a test only when it holds a `main.rs`.

## Left to the builder

- The wording of the two `CONTRIBUTING.md` passages. `scripts/contributing.test.mjs` checks some of the
  guide's phrases, and those stay.
- Whether the checks of LINT-4 are one test or two, and their names.
- How the work is divided into commits, beyond NAME-1 and NAME-2.

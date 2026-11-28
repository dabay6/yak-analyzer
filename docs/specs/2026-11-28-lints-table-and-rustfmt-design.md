# Lints table and rustfmt settings

**Status:** draft.

**Work item:** `2026-11-24-lints-table-and-rustfmt`. It answers no issue.

**Builds from:** yakshaver's `rust-tool-settings` rule, part of the generic rule pack that yakshaver
installs into a project and that this repository follows (`yak rules list` prints it). This spec covers
no requirement of the analyzer's design spec: it changes how the code is checked and laid out, not
what the analyzer does.

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record: the log yakshaver keeps of each question, answer and decision of the
brainstorm (`yak work brainstorm-show --item 2026-11-24-lints-table-and-rustfmt`). Everything else is
the **session's call**: the session that wrote this spec decided it, and the owner has not ruled on
it.

## Intent

yakshaver's `rust-tool-settings` rule, finished on 2026-11-24, asks every Rust project it manages for
four things:

- a committed `Cargo.lock`;
- a `rust-toolchain.toml` that pins one toolchain with the `rustfmt` and `clippy` components;
- a `[lints]` table: `[lints.rust] missing_docs = "warn"` and
  `[lints.clippy] pedantic = { level = "warn", priority = -1 }`;
- a `rustfmt.toml` with `edition = "2024"` and `max_width = 120`.

yak-analyzer has the first two and lacks the last two. The cost of the gap:

- **clippy's pedantic group is off.** Clippy is Rust's linter; its pedantic group is a set of stricter
  checks that are off by default. With the group off, the code drifts from the style every other
  managed Rust project is held to, and nothing catches it. Measured on main at `9705d43`, turning it
  on gives 81 warnings on Windows (39 in `src/`, 42 in `tests/`).
- **There is no `rustfmt.toml`.** rustfmt, Rust's formatter, falls back to its defaults (lines of at
  most 100 characters), and yak does not recognise the project as a rustfmt project:
  `yak stack format` answers "No file to format". With `max_width = 120`, `cargo fmt` changes 563
  places across the 53 tracked `.rs` files.

So this item adds the table and the file, and brings the code in line with both.

Terms:

- **CI** is the GitHub Actions workflow `.github/workflows/ci.yml`. It runs the four gates of
  `CONTRIBUTING.md` on five targets: win32-x64, darwin-arm64, darwin-x64, linux-x64 and linux-arm64.
  The lint gate is `cargo clippy --release --all-targets --locked -- -D warnings`, where
  `-D warnings` turns every warning into an error.
- **`#[expect(lint, reason = "...")]`** is a Rust attribute put on one item (a function, a statement,
  an expression) that silences the named lint there and states why. Unlike `#[allow]`, it is itself
  an error (`unfulfilled_lint_expectations`) once the lint stops firing at that place, so a stale one
  cannot linger.
- **A crate-wide allow** is a line in the `[lints]` table such as `lint_name = "allow"`, which turns a
  lint off everywhere in the crate.
- **The squash merge:** this repository merges a pull request by squashing it into one commit on
  main.

## Goals, non-goals and anti-goals

**Goals:**

- `Cargo.toml` and `rustfmt.toml` say exactly what `rust-tool-settings` asks for.
- Every `.rs` file is formatted to the new settings, in a commit that changes nothing else.
- CI passes on all five targets with the pedantic group on and `-D warnings` unchanged.
- `git blame` on GitHub skips the formatting commit.
- A contributor learns the warning policy from `CONTRIBUTING.md`.

**Non-goals:**

- Lint groups beyond what the rule asks: `nursery`, `restriction`, `cargo`.
- Any change to what the analyzer reads, parses or reports. In particular, files with upper-case
  extensions (`App.VUE`, `main.TS`) stay unread, as they are today (owner). Reading them, if ever
  wanted, is its own item.
- Changing CI's commands.

**Anti-goals,** failures even if it technically works:

- A crate-wide allow that silences a lint everywhere to make the warnings go away (owner, for the
  extension lint; the session's call for every lint).
- A formatting commit that also changes code: it is listed in `.git-blame-ignore-revs` and would hide
  that change from blame.
- A lint fix that changes behaviour. The lints pull request changes a test only where clippy flags the
  test's own code.

## Requirements

### Delivery

- **SHIP-1** The work lands as two pull requests from this one item, merged in order: first the
  reformat (FMT-1, FMT-2), then the lints table, its fixes and the notes for contributors (FMT-3,
  LINT, DOC), opened on main after the first has merged. The reason: the squash merge folds a pull
  request into one commit, so one pull request would put the reformat and the lint fixes in the same
  commit, and that commit could not be listed in `.git-blame-ignore-revs` without also hiding the
  fixes from blame (session's call, which the owner left to the session).

### The reformat

- **FMT-1** `rustfmt.toml` at the repository root holds exactly `edition = "2024"` and
  `max_width = 120`.
- **FMT-2** The same pull request runs `cargo fmt` over the whole crate. Its diff holds `rustfmt.toml`
  and formatting changes only, and `cargo test --release --locked` runs the same tests, all passing,
  before and after it.
- **FMT-3** `.git-blame-ignore-revs` at the repository root lists the hash of FMT-2's squash commit on
  main, with a comment naming what the commit was. It goes into the lints pull request, the first
  change made after that hash exists (session's call).

### The lints table

- **LINT-1** `Cargo.toml` gains:

  ```toml
  [lints.rust]
  missing_docs = "warn"

  [lints.clippy]
  pedantic = { level = "warn", priority = -1 }
  ```

  The crate is binary-only, so `missing_docs` checks almost nothing today; it goes in because the rule
  asks for it and it costs nothing (session's call).
- **LINT-2** Every warning the table brings is settled in the same pull request, so CI passes on all
  five targets. A warning is fixed by default. It is silenced only where the fix would read worse
  than the code it replaces, and then with `#[expect(lint, reason = "...")]` on the smallest item that
  covers it, never with a crate-wide allow or a module-wide attribute (session's call).
- **LINT-3** The seven `case_sensitive_file_extension_comparisons` warnings are silenced, each at its
  site with `#[expect]`, with a reason saying the analyzer matches extensions by case on purpose, as
  TypeScript and the bundlers do (owner). The sites on main at `9705d43`: `src/files.rs` (`.vue`,
  `.mdx`, `.html`, `tsconfig*.json`), `src/imports.rs` (`.tsx`), `src/resolve.rs` (`.html`) and
  `src/tsconfig.rs` (`.json`).
- **LINT-4** A warning in code compiled only on some targets (`#[cfg(unix)]`,
  `#[cfg(target_os = "linux")]`, `#[cfg(not(unix))]`) is fixed, never silenced with `#[expect]`: an
  expectation the other targets don't meet is an error there (session's call). Such code sits today
  in `src/launcher.rs`, `tests/file-list.test.rs` and `tests/life.test.rs`; the Windows count of 81
  does not include its warnings, and CI's run on all five targets is what shows them.
- **LINT-5** CI keeps `-D warnings`. A Rust toolchain update that brings new pedantic lints, such as
  Dependabot's weekly `rust-toolchain` pull request, fails CI until that pull request fixes them; that
  is accepted as the cost of the group (owner).

### Contributors

- **DOC-1** `CONTRIBUTING.md` says, in its section on the gates, that the pedantic group is on, and that
  a warning is fixed or silenced at its site with `#[expect(lint, reason = "...")]`, never with a
  crate-wide allow.
- **DOC-2** `CONTRIBUTING.md` says that `.git-blame-ignore-revs` lists formatting-only commits, that
  GitHub's blame view reads it by itself, and that a local `git blame` needs
  `git config blame.ignoreRevsFile .git-blame-ignore-revs` run once in the checkout.

## Alternatives considered

- **One pull request for everything.** Simpler to track, but the squash merge would fold the reformat
  and the lint fixes into one commit, which `.git-blame-ignore-revs` could not list without hiding the
  fixes (SHIP-1).
- **Lints first, the reformat after the duplication work merged.** The first plan. It was meant to keep
  the reformat away from three open duplication branches, but the lints table would have hit them
  too, so both parts were held instead (owner). The duplication branches have since merged and none
  remains open, so the reason to wait has gone.
- **One crate-wide allow for the extension lint.** One line instead of seven, but it would also hide
  the lint in future code where matching extensions without regard to case is right (owner).
- **Reading upper-case extensions.** Fixing only the seven flagged checks would read `App.VUE` but not
  `main.TS`, because the script and declaration endings are checked through lists clippy doesn't
  flag. Doing it properly changes which files are read in every module, and the tools the analyzer
  follows match extensions by case. Rejected for this item (owner).
- **Softening CI for pedantic lints** (warnings shown but not failing). It would let new pedantic
  lints from a toolchain update pile up unfixed; the owner accepted that toolchain updates must fix
  them (LINT-5).
- **Closing the item after one part and opening a second item for the other** (the zoom-out reader's
  suggestion). Two items add a second brainstorm, spec and approval for a settings file and a
  formatting run; one item with two pull requests keeps the same separation (session's call).

## Risks

- **The reformat conflicts with work in flight.** It touches every `.rs` file. Handled by timing: no
  unmerged branch remains on the remote, and the reformat goes first, so the lints pull request starts
  from formatted code.
- **A lint fix changes behaviour.** Some pedantic fixes alter types or ownership (passing by
  reference, `map_or`, casts). Handled by the test suite on all five targets, and by LINT-2's rule
  that a fix reading worse is not made; a lint whose fix would change behaviour, like the extension
  one, goes to the owner.
- **Warnings only some targets see.** Handled by LINT-4 and CI's five-target run.
- **The count is from a debug build on Windows; CI lints a release build.** Some lints depend on the
  build profile or target. Handled the same way: the release-build CI run on all five targets is the
  measure that counts, and the builder runs CI's lint command locally before opening the pull request.
- **A wrong hash in `.git-blame-ignore-revs`.** A listed commit that does not exist makes a local
  `git blame` that uses the file fail. Handled by FMT-3: the hash is taken from main after the squash
  merge, not from the branch.

## Left to the builder

- The fix for each warning, which ones read worse fixed than silenced (LINT-2), and each `#[expect]`'s
  reason.
- How each of the nine functions `too_many_lines` flags is handled: split, or `#[expect]` with a reason
  where splitting would scatter one step's logic.
- The commits inside each pull request; the squash merge leaves one on main.
- The wording of the `CONTRIBUTING.md` notes and of the `.git-blame-ignore-revs` comment.

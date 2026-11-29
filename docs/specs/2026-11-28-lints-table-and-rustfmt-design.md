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
it. **The owner** is the person who maintains this repository and approves its specs and pull
requests; **the builder** is whoever plans and carries out this spec.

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
  managed Rust project is held to, and nothing catches it. Measured on main at `9705d43` on Windows,
  with a debug build, `cargo clippy --all-targets --locked -- -W clippy::pedantic -W missing_docs`
  gives 81 warnings (39 in `src/`, 42 in `tests/`), nine of them `too_many_lines`. These were counted
  before the reformat; at 120 columns some counts will move (`too_many_lines` counts lines), so the
  lints pull request measures again from formatted main.
- **There is no `rustfmt.toml`.** rustfmt, Rust's formatter, falls back to its defaults (lines of at
  most 100 characters), and yak does not recognise the project as a rustfmt project:
  `yak stack format` answers "No file to format". With `max_width = 120`, `cargo fmt` changes 563
  places across the 53 tracked `.rs` files (counted as the `Diff in` lines of
  `cargo fmt --check -- --config max_width=120`).

So this item adds the table and the file, and brings the code in line with both.

Terms:

- **CI** is the GitHub Actions workflow `.github/workflows/ci.yml`. It runs the four gates of
  `CONTRIBUTING.md` on five targets: win32-x64, darwin-arm64, darwin-x64, linux-x64 and linux-arm64.
  The lint gate is `cargo clippy --release --all-targets --locked -- -D warnings`, where
  `-D warnings` turns every warning into an error.
- **`#[expect(lint, reason = "...")]`** is a Rust attribute put on one item (a function, a statement,
  a `let` or other statement; stable Rust allows none on an expression such as an `if` condition)
  that silences the named lint there and states why. Unlike `#[allow]`, it raises a
  warning of its own (`unfulfilled_lint_expectations`) once the lint stops firing at that place; CI's
  `-D warnings` makes that warning fail the build, so a stale one cannot linger.
- **A crate-wide allow** is a line in the `[lints]` table such as `lint_name = "allow"`, which turns a
  lint off everywhere in the crate.
- **How pull requests merge:** with a merge commit or a rebase, never a squash (`CONTRIBUTING.md`,
  "Commits and pull requests"; the repository's settings turn squashing off). Every commit of a pull
  request reaches main. A merge commit keeps each commit's hash; GitHub's rebase merge writes each
  commit again, with a new hash.

## Goals, non-goals and anti-goals

**Goals:**

- `Cargo.toml` and `rustfmt.toml` say exactly what `rust-tool-settings` asks for, and yak recognises
  the project as a rustfmt project. yak's rustfmt stack is the part of yak that runs `rustfmt` on the
  files a session edits; it is switched on for a project that has a `rustfmt.toml`, which is why
  today `yak stack format` answers "No file to format". (Checked on 2026-11-28: `yak stack list` in
  this checkout shows rustfmt not detected, and in a throwaway crate with a root `rustfmt.toml` shows
  it detected.) After FMT-1, `yak stack list` shows the
  rustfmt stack and `yak stack format` no longer gives that answer.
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
  reformat and the strict ruleset (GUARD-1, FMT-1, FMT-2), then the lints table, its fixes and the notes for contributors (FMT-3,
  LINT, DOC), opened on main after the first has merged. The reason: `.git-blame-ignore-revs` must
  name the formatting commit's hash as it is on main, and that hash is only certain once the commit is
  there, since a rebase of the branch or a rebase merge gives it a new one. Two pull requests let the
  second take the hash from main, whichever way the first was merged (session's call, which the owner
  left to the session). The first pull request comes from the item's branch,
  `feat/lints-table-and-rustfmt`; the second from a new branch made from main after the first has
  merged, added to the item with `yak work branch-add` (its name is the builder's).

### Main's ruleset

- **GUARD-1** `.github/rulesets/main.json` sets `strict_required_status_checks_policy` to `true`, so a
  pull request merges only once it is up to date with main and CI has passed on that state (owner).
  The change goes in the reformat pull request. The live ruleset on GitHub ("required checks on
  main") is updated to match the file before that pull request merges, with the owner's rights, and
  the setting read back from GitHub, as the release-machinery plan
  (`docs/plans/2026-11-11-skeleton-2-release-machinery.md`) did when it made the ruleset. From then
  on every pull request, Dependabot's included, is brought up to date with main (GitHub's "Update
  branch", or an `@dependabot rebase` comment) and passes CI again before it can merge; that cost is
  accepted (owner).

### The reformat

- **FMT-1** `rustfmt.toml` at the repository root holds exactly `edition = "2024"` and
  `max_width = 120`.
- **FMT-2** The same pull request holds exactly one commit that changes Rust code: `rustfmt.toml` and the
  result of `cargo fmt` over the whole crate, and nothing else, typed `style:`. release-please, which
  cuts this repository's releases from commit types, releases only for `feat`, `fix` and breaking
  changes by default, and `release-please-config.json` does not change that, so the commit releases
  nothing. `cargo test --release --locked` runs the same
  tests, all passing, before and after it. (The branch's other commits are this spec, its review fixes and GUARD-1's ruleset file, none of
  which touches Rust code.)
- **FMT-3** `.git-blame-ignore-revs` at the repository root lists the hash FMT-2's commit has on main
  after its pull request merged, with a comment naming what the commit was. The lints pull request's
  first commit adds it. The lints pull request holds no
  formatting-only commit of its own: any layout change it needs goes in the commit whose fix needs it
  (session's call).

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
  covers it, never with a crate-wide allow or a module-wide attribute (session's call). A warning
  whose fix would change what the analyzer reads, parses or reports is never fixed in this item: the
  builder silences it with `#[expect]`, keeping today's behaviour, and names it in the pull request's
  description, where the owner decides whether it becomes an item of its own (session's call).
- **LINT-3** The seven `case_sensitive_file_extension_comparisons` warnings are silenced, each at its
  site with `#[expect]`, with a reason saying the analyzer matches extensions by case on purpose, as
  TypeScript and the bundlers do (owner). The sites on main at `9705d43`: `src/files.rs` (`.vue`,
  `.mdx`, `.html`, `tsconfig*.json`), `src/imports.rs` (`.tsx`), `src/resolve.rs` (`.html`) and
  `src/tsconfig.rs` (`.json`). Five of them sit inside an `if` condition, where stable Rust allows no
  attribute; each of those comparisons is bound to a named `let` just before its `if`, and the
  `#[expect]` goes on that `let`. `src/tsconfig.rs`'s already is a `let` statement. So each
  expectation still covers one comparison, and a comparison added later is still flagged (session's
  call, keeping the owner's per-site choice).
- **LINT-4** Every target's warnings are settled, not only Windows'. Two cases differ:
  - Code compiled only on some targets (`#[cfg(unix)]`, `#[cfg(target_os = "linux")]`,
    `#[cfg(not(unix))]`) sits today in `src/launcher.rs`, `tests/file-list.test.rs` and
    `tests/life.test.rs`. The Windows count of 81 does not include its warnings. LINT-2 applies to it
    as to any code: the compiler removes code under a false `cfg` before lints run, so an `#[expect]`
    there is checked only on the targets that build it.
  - A lint that fires on only some targets in code built on all five (one that depends on the size of
    a type or a platform API, for example) is fixed where a fix reads as well; otherwise it is
    silenced with `#[cfg_attr(<those targets>, expect(lint, reason = "..."))]`, since a plain
    `#[expect]` would go unfulfilled, and so fail, on the other targets (session's call).

  CI's run on all five targets is what shows both.
- **LINT-5** CI keeps `-D warnings`. A Rust toolchain update that brings new pedantic lints, such as
  Dependabot's weekly `rust-toolchain` pull request, fails CI until that pull request fixes them; that
  is accepted as the cost of the group (owner). The same holds for an `#[expect]` the new toolchain
  no longer meets, or whose lint it renames. Dependabot writes no fixes: whoever takes up the failing
  pull request (the owner, or a session the owner asks) pushes the fixes to its branch.

### Contributors

- **DOC-1** `CONTRIBUTING.md` says, in its section on the gates, that the pedantic group is on, and that
  a warning is fixed or silenced at its site with `#[expect(lint, reason = "...")]`, never with a
  crate-wide allow.
- **DOC-2** `CONTRIBUTING.md` says that `.git-blame-ignore-revs` lists formatting-only commits, that
  GitHub's blame view reads it by itself, and that a local `git blame` needs
  `git config blame.ignoreRevsFile .git-blame-ignore-revs` run once in the checkout. It also says
  how a branch begun before the reformat is rebased, in the three steps the Risks section gives.

## Alternatives considered

- **One pull request for everything,** with the formatting commit first and `.git-blame-ignore-revs`
  naming it in a later commit. Every commit reaches main, so blame could still skip the reformat
  alone. It is rejected because the hash it names is the branch's: any rebase of the branch while
  the lint fixes are reviewed, or a rebase merge, gives the commit a new hash, and the file goes
  stale without any check failing (SHIP-1).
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
- **Two work items, one per pull request.** Each would need its own brainstorm, spec and approval,
  for a settings file and a formatting run that come from the same rule; one item with two pull
  requests keeps the same separation on main (session's call).

## Risks

- **The reformat conflicts with work in flight.** It touches every `.rs` file. Handled by timing: no
  unmerged branch remains on the remote, and the reformat goes first, so the lints pull request starts
  from formatted code. A branch begun before the reformat, local or new, is rebased in three steps,
  not merged by hand. With `F` the formatting commit's hash, as `.git-blame-ignore-revs` lists it:
  1. `git rebase F^`, onto the commit just before the reformat, settling conflicts as usual;
  2. `git rebase -X theirs F --exec "cargo fmt && git commit -a --amend --no-edit --allow-empty"`:
     each conflicting hunk keeps the branch's own side (in a rebase, git calls that side "theirs"),
     and every replayed commit, conflicting or not, is formatted as it lands;
  3. `git rebase main`, settling conflicts as usual.

  Step 1 leaves the reformat as the only change step 2 meets, so keeping the branch's side there
  loses nothing but layout, which `cargo fmt` puts back; what main gained after the reformat is met
  only in step 3. Step 2 stops, to be settled by hand, on a conflict `-X theirs` cannot settle (a
  file deleted or renamed on one side) and on a commit `cargo fmt` cannot parse; after settling,
  run `cargo fmt`, `git add` and `git rebase --continue`. `CONTRIBUTING.md` gives the recipe with
  these limits, under DOC-2 (session's call).
- **A pull request that passed CI before a merge merges after it unchecked.** The ruleset for main
  (`.github/rulesets/main.json`) requires CI to pass but not on a branch up to date with main
  (`strict_required_status_checks_policy` is `false`). So a pull request opened before the reformat,
  most likely Dependabot's, could merge after it and break `cargo fmt --check` on main; one opened
  before the lints pull request could break clippy. Handled by GUARD-1: the ruleset becomes strict
  before the reformat merges, so GitHub refuses to merge a pull request until it is up to date with
  main and has passed CI there (owner).
- **Blame shows the reformat between the two merges.** Until the lints pull request merges,
  `.git-blame-ignore-revs` does not exist and GitHub's blame attributes reformatted lines to the
  formatting commit. Accepted: the gap lasts only until the second pull request merges.
- **A lint fix changes behaviour.** Some pedantic fixes alter types or ownership (passing by
  reference, `map_or`, casts). Handled by the test suite on all five targets, and by LINT-2: a fix
  that would change behaviour is not made, and the warning is silenced and named in the pull request.
- **Warnings only some targets see.** Handled by LINT-4 and CI's five-target run.
- **The count is from a debug build on Windows; CI lints a release build.** Some lints depend on the
  build profile or target. Handled the same way: the release-build CI run on all five targets is the
  measure that counts, and the builder runs CI's lint command locally before opening the pull request.
- **A wrong hash in `.git-blame-ignore-revs`.** A listed commit that does not exist makes a local
  `git blame` that uses the file fail. Handled by FMT-3: the hash is taken from main after the first
  pull request merged, not from the branch.

## Left to the builder

- The fix for each warning, which ones read worse fixed than silenced (LINT-2), and each `#[expect]`'s
  reason.
- How each function `too_many_lines` flags after the reformat is handled: split, or `#[expect]` with a reason
  where splitting would scatter one step's logic.
- The commits of the lints pull request, each a Conventional Commit whose type does not release
  (`style`, `refactor`, `test`, `docs`, `chore`), since nothing the analyzer does changes. Each
  reaches main.
- The wording of the `CONTRIBUTING.md` notes and of the `.git-blame-ignore-revs` comment.

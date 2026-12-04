# A skipped jsconfig.json no longer panics the config index

**Status:** draft.

**Work item:** `2026-12-04-jsconfig-skip-panic`. It answers no issue. It was found while yakshaver,
the program this analyzer is built for, tried its new Rust code reviewer on this repository:
yakshaver's work item `2026-11-18-rust-reviewer`, whose requirement PRF-2 asks for that trial. The
finding is quoted in this item's description (`yak work show --item
2026-12-04-jsconfig-skip-panic`).

**Covers:** requirement AN-7 of the analyzer's design spec,
`docs/specs/2026-11-10-in-house-code-analyzer-design.md` in the yakshaver repository: at the base,
the project's own files stop nothing. This repository's dead-code spec carries it out as COMMIT-4
(`docs/specs/2026-11-13-dead-code-findings-design.md`), and this spec fixes a bug against COMMIT-4.
It changes no earlier spec's text.

How to read the marks: the owner handed every choice in this item to the session ("skip the
questions, make the calls"). That answer is on the item's brainstorm record, the log yakshaver keeps
of each question, answer and decision of this item's design, which `yak work brainstorm-show --item
2026-12-04-jsconfig-skip-panic` prints. So every choice below is the **session's call**: the Claude
session that wrote this spec decided it. The owner rules on them by approving this spec. **The
builder** is whoever plans and carries out this spec.

## Intent

`yak-analyzer audit --base <commit>` reads the project twice: as it is in the working tree, and as
it was at the base commit, so it can mark each finding new or unchanged. At the base, a broken file
of the project's own stops nothing, because nobody can fix the base: it is skipped with a notice
(dead-code spec COMMIT-4). For a tsconfig, "skipped" means it governs nothing, and the search for a
governing tsconfig goes on upward (reading spec CFG-2,
`docs/specs/2026-11-11-reading-a-project-design.md`).

Terms:

- **A notice** is what the analyzer says about a run without stopping it. In `audit`'s SARIF report
  each notice is one entry of `invocations[0].toolExecutionNotifications`, its kind in
  `descriptor.id` and its file in its first location; a notice about the base has
  `properties.base: true`. The helper `marked` in `tests/audit.test.rs` reads these three.
- **A config a file depends on** (reading spec CFG-4, `depended_on` in `src/tsconfig.rs`) is a
  `tsconfig.json` or `jsconfig.json` in a folder at or above a script the analyzer reads, or a
  config such a config `extends` or `references`, in turn. Only these are in `self.named`, below.
- **The resolver** is the `oxc_resolver` library, which finds where an import leads, following the
  `paths` and `baseUrl` of the tsconfig that governs the importing file. The analyzer gives it no
  access to the disk: it reads only an in-memory set of configs, `Served` in `src/tsconfig.rs`, and
  any path not in that set is "not found" to it. It looks for a governing config only under the
  name `tsconfig.json`, from the importing file's folder upward, stopping at the first one it finds.

A tsconfig a file depends on is skipped at the base in one of three ways:

1. it cannot be parsed;
2. a file it `extends` is not there;
3. a field the analyzer reads does not have its form, such as `"include": "src"` where a list is
   wanted (the `forms` check in `src/tsconfig.rs`).

Ways 1 and 2 are found when the configs are loaded (`load` in `src/tsconfig.rs`); way 3 when they
are checked (`Loaded::checked`). Each gives a `file-skipped` notice for the config, marked as the
base's. A config no file depends on is never in `self.named`, so it never reaches the bug, however
it is treated: in ways 1 and 2 it is left out with a `tsconfig-skipped` or
`tsconfig-extends-left-out` notice instead, and in way 3 it is skipped with `file-skipped` like any
other config, since `checked` runs `forms` on every config read.

**The bug.** A `jsconfig.json` governs as a `tsconfig.json` does in a folder that has none (reading
spec CFG-2). Since the resolver looks only for `tsconfig.json`, the analyzer serves it a stand-in: a
copy of the `jsconfig.json`'s served content (its text as put in the in-memory set: plain JSON
holding only the fields the resolver uses, made by `Loaded::served`) at the path of a
`tsconfig.json` in the same folder, made only when the folder has no `tsconfig.json` of its own in
the set. `Loaded::checked` builds the set in two loops over `self.named`, the configs some file
depends on:

- the first serves each config that is still in `self.configs`, guarded by `if let Some`;
- the second makes the stand-ins, and reads the `jsconfig.json`'s served content with
  `served[&absolute(&self.root, path)]`, which panics when the key is missing.

A skipped config is taken out of `self.configs` but not out of `self.named`, which was built before
any skip. So the first loop serves nothing for a skipped `jsconfig.json`, and the second indexes a
key that was never inserted and panics. So a base crashes the run, where COMMIT-4 says it should
finish with a notice, whenever a `jsconfig.json` a file depends on is skipped in any of the three
ways and no `tsconfig.json` beside it is served. With a served `tsconfig.json` beside it, the loop
makes no stand-in and never reaches the index.

## Goals, non-goals and anti-goals

**Goals:**

- A base with a skipped `jsconfig.json` finishes its run, with the skipped notice COMMIT-4 gives.
- The skipped `jsconfig.json` governs nothing, as COMMIT-4 says of every skipped tsconfig.

**Non-goals:**

- Any change to how a config is read, checked or skipped, or to the notices, on the base or the
  working tree.
- Any change to how a `jsconfig.json` that is not skipped governs.

**Anti-goals,** failures even if it technically works:

- A skipped `jsconfig.json` that still governs its folder through its stand-in. That would make the
  base read differently from what COMMIT-4 promises, and silently.
- Turning the base's skip into a stop of the run.

## Requirements

The prefixes SKIP, STAND and PROOF are used by no other spec in `docs/specs/`, so a code comment
may cite these IDs without naming this spec.

### Skipping

- **SKIP-1** At the base, a `jsconfig.json` skipped in any of the three ways the Intent lists ends
  no run: the run finishes normally, exits 0, and gives the `file-skipped` notice COMMIT-4 gives for
  it.
- **SKIP-2** A skipped `jsconfig.json` gets no stand-in `tsconfig.json`. The files in its folder are
  governed as though the folder held no config, so the search goes on upward and a `tsconfig.json`
  or `jsconfig.json` in a folder above governs them if there is one (reading spec CFG-2, dead-code
  spec COMMIT-4).
- **SKIP-3** Nothing else changes in how a `jsconfig.json` governs, in three cases (reading spec
  CFG-2):
  - (a) a `jsconfig.json` that is not skipped, in a folder with no `tsconfig.json`, gets its
    stand-in and governs the folder;
  - (b) a folder that has both a `tsconfig.json` and a `jsconfig.json` is governed by the
    `tsconfig.json`;
  - (c) when that `tsconfig.json` is skipped at the base and the `jsconfig.json` is not, the
    `jsconfig.json`'s stand-in governs the folder, since the folder then holds no other config.
    Session's call: this reads COMMIT-4's "governs nothing, and the search goes on upward" as
    letting the search reach the next config, which here is the `jsconfig.json` in the same folder
    (CFG-2 puts it beside the `tsconfig.json` in the search). It is also what the code does today.

### The stand-in

- **STAND-1** The stand-in loop in `Loaded::checked` reads the `jsconfig.json`'s served content with
  `served.get(..)`, as the loop above it reads `self.configs`, and makes no stand-in when there is
  none. Session's call: this is the smallest change, it matches the loop above it, and it covers
  all three ways of skipping in one place, since each leaves the config unserved.

### Proof

- **PROOF-1** A regression test runs `audit --base` on a made-up project with a script in a folder
  whose `jsconfig.json` it depends on, and no `tsconfig.json` beside it. The `jsconfig.json` is
  broken at the base and fixed in the working tree, in three cases, one for each way of skipping: it
  does not parse; it `extends` a relative path to a file that is not there and that git does not
  ignore (a package that is not a workspace package of the project, or an ignored file, is left out
  with `tsconfig-extends-left-out` instead, by `Finder::extended` in `src/tsconfig.rs`, and would
  not reach the bug); it parses but has a field of the wrong form, such as `"include": "src"`. In
  each case the run exits 0 and its notices include `file-skipped` for the `jsconfig.json`, with
  `properties.base: true`. The test follows
  `a_base_whose_files_cannot_be_read_skips_them_and_marks_every_finding_new` in
  `tests/audit.test.rs`, and fails on main today with the panic.
- **PROOF-2** A fourth case of the same test holds SKIP-3 (c) as far as the output shows it: a
  folder with a `tsconfig.json` broken at the base and a healthy `jsconfig.json` beside it. The run
  exits 0, with `file-skipped` for the `tsconfig.json` only.
- **PROOF-3** A test of `graph` on the working tree holds SKIP-3 (b): a folder with
  both a `tsconfig.json` and a `jsconfig.json`, each with a different `paths` alias. An import
  through the `tsconfig.json`'s alias leads to its file (`files("paths", ..)` in that test file's
  helpers), and one through the `jsconfig.json`'s leads outside (`package("outside", .., false)`),
  as for a file no config covers. It sits beside the test in `tests/tsconfig.test.rs` that already
  holds SKIP-3 (a) (the
  `web/jsconfig.json` case, whose `~/util` import resolves), which passes unchanged.

- **PROOF-4** A unit test in a `#[cfg(test)] mod tests` at the end of `src/tsconfig.rs`, as
  `src/glob.rs` and others have, holds SKIP-2 and SKIP-3 (c) directly, since the audit's output
  cannot show them (Risks). It builds a `Loaded` by hand with `skipping: true` (its fields are
  visible inside the module), calls `checked`, and asks the result's `governing` which config
  governs a file:
  - with a healthy `tsconfig.json` at the root and an `app/jsconfig.json` whose field has the wrong
    form, `governing("app/x.ts")` is the root's `tsconfig.json` (SKIP-2);
  - with an `app/tsconfig.json` whose field has the wrong form and a healthy `app/jsconfig.json`
    that has a `paths` alias, `governing("app/x.ts")` is the stand-in at `app/tsconfig.json`, and
    its `paths` holds the `jsconfig.json`'s alias (SKIP-3 (c)).

  The root is an absolute path on every runner, so `governing`'s check that a config lies under the
  root, and the resolver's upward search, work as in a real run: the test takes
  `std::env::temp_dir()` joined with a folder name of its own, through `clean` as `load` does
  (`root: clean(root)`). Each case asserts that `governing` gives `Some` config with the expected
  path, so a `None` fails the test. The configs are served from memory (`Served`), so the test
  touches no disk, and the folder need not exist. Session's call: one
  small test inside the module, rather than leaving the anti-goal untested.

## Alternatives considered

- **Take each skipped config out of `self.named` as well as `self.configs`.** This keeps the
  invariant "every named config is served" true, so the indexing could stay. Rejected: the skips
  happen in two places (`load` and `checked`), so both would need the change, against one line for
  STAND-1, and the stand-in loop would still panic on the next path that leaves a named config
  unserved. Session's call.
- **Serve the skipped `jsconfig.json` as an empty config** (`{}`) at its stand-in path, so its
  folder still has a config. Rejected: an empty config governs the folder and stops the upward
  search, which breaks COMMIT-4's "governs nothing, and the search goes on upward". Session's call.

## Risks

- **Which config governs a file at the base cannot be seen in the audit's output today.** Once any
  file is skipped at the base, every dead-code finding is marked new and no duplication finding is
  compared (COMMIT-4's `base-files-skipped` notice), so where the base's imports led does not show
  in the report. So no test through the binary can hold SKIP-2 or SKIP-3 (c). Handling: both follow
  from how the resolver is given configs (the Terms above). With no stand-in and no `tsconfig.json`
  served in a folder, the resolver finds nothing there and looks further up, as it does for any
  folder with no config (SKIP-2). With the `tsconfig.json` skipped and so not served, the stand-in
  loop finds no `tsconfig.json` in the set and makes the `jsconfig.json`'s stand-in, as it does
  today (SKIP-3 (c)). The tests hold what the output shows: that the run finishes, with the right
  notices; PROOF-4 holds the resolution itself, one level down, as a unit test of `Loaded::checked`.
- **Another read with the same fault.** Only the two loops in `Loaded::checked` read `self.named`;
  `builds` and `named_files` iterate `self.configs`, which holds no skipped config, so they cannot
  miss a key. The stand-in loop's index is the only unguarded one.
- **Data, security and hosts.** The change only makes a read go on where it crashed; the analyzer
  still only reads, writes nothing and uses no network, so no data or security risk is added. It
  behaves the same on every host CI runs on, since the configs it serves are in memory; PROOF-4's
  root is the one part that depends on the host, and is handled there.

## Left to the builder

- The test names, the made-up projects' file layout, and whether PROOF-1's and PROOF-2's four cases
  are one test or several, matching the style of `tests/audit.test.rs`.
- The exact form of the guarded read in STAND-1 (`if let Some(..) = served.get(..).cloned()`, or an
  equivalent).

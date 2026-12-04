# A skipped jsconfig.json no longer panics the config index

**Status:** draft.

**Work item:** `2026-12-04-jsconfig-skip-panic`. It answers no issue. Found by the proof of
yakshaver's `rust-reviewer` (yakshaver item `2026-11-18-rust-reviewer`, its requirement PRF-2).

**Covers:** the analyzer's design spec AN-7 (at the base, the project's own files stop nothing),
through this repository's dead-code spec COMMIT-4
(`docs/specs/2026-11-13-dead-code-findings-design.md`), which this spec fixes a bug against. It
changes no earlier spec's text.

How to read the marks: the owner handed every choice in this item to the session ("skip the
questions, make the calls", on the item's brainstorm record, which
`yak work brainstorm-show --item 2026-12-04-jsconfig-skip-panic` prints). So every choice below is
the **session's call**; the owner rules on them by approving this spec. **The builder** is whoever
plans and carries out this spec.

## Intent

`yak-analyzer audit --base <commit>` reads the project twice: as it is in the working tree, and as
it was at the base commit, so it can mark each finding new or unchanged. At the base, a broken file
of the project's own stops nothing, because nobody can fix the base: it is skipped with a notice
(dead-code spec COMMIT-4). For a tsconfig, "skipped" means it governs nothing, and the search for a
governing tsconfig goes on upward (reading spec CFG-2,
`docs/specs/2026-11-11-reading-a-project-design.md`).

A tsconfig is skipped at the base in one of three ways:

1. it cannot be parsed, and a file the analyzer reads depends on it;
2. a file it `extends` is not there;
3. a field the analyzer reads does not have its form, such as `"include": "src"` where a list is
   wanted (the `forms` check in `src/tsconfig.rs`).

Ways 1 and 2 are found when the configs are loaded (`load` in `src/tsconfig.rs`); way 3 when they
are checked (`Loaded::checked`).

**The bug.** A `jsconfig.json` governs as a `tsconfig.json` does in a folder that has none (reading
spec CFG-2). The analyzer does this by serving the resolver library a stand-in: a copy of the
`jsconfig.json`'s content at the path of a `tsconfig.json` in the same folder. `Loaded::checked`
builds the content it serves in two loops over `self.named`, the set of every config some file
depends on:

- the first serves each config that is still in `self.configs`, guarded by `if let Some`;
- the second makes the stand-ins, and reads the `jsconfig.json`'s served content with
  `served[&absolute(&self.root, path)]`, which panics when the key is missing.

A skipped config is taken out of `self.configs` but not out of `self.named`, which was built before
any skip. So the first loop serves nothing for a skipped `jsconfig.json`, and the second indexes a
key that was never inserted and panics. Any base whose `jsconfig.json` is skipped in any of the
three ways crashes the run, where COMMIT-4 says it should finish with a notice.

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

### Skipping

- **SKIP-1** At the base, a `jsconfig.json` skipped in any of the three ways the Intent lists ends
  the run without a panic, with the `file-skipped` notice COMMIT-4 gives for it, and the run goes on
  as COMMIT-4 says.
- **SKIP-2** A skipped `jsconfig.json` gets no stand-in `tsconfig.json`. The files in its folder are
  governed as though the folder held no config, so the search goes on upward and a `tsconfig.json`
  or `jsconfig.json` in a folder above governs them if there is one (reading spec CFG-2, dead-code
  spec COMMIT-4).
- **SKIP-3** A `jsconfig.json` that is not skipped gets its stand-in exactly as before, and a folder
  that has both a `tsconfig.json` and a `jsconfig.json` is governed by the `tsconfig.json`, as
  before.

### The fix

- **FIX-1** The stand-in loop in `Loaded::checked` reads the `jsconfig.json`'s served content with
  `served.get(..)`, as the loop above it reads `self.configs`, and makes no stand-in when there is
  none. Session's call: this is the smallest change, it matches the loop above it, and it covers
  all three ways of skipping in one place, since each leaves the config unserved.

### Tests

- **TEST-1** A regression test runs `audit --base` on a made-up project whose `jsconfig.json`, which
  a script depends on, cannot be parsed at the base and is fixed in the working tree. The run exits
  0 and its notifications include `file-skipped` for the `jsconfig.json`, marked as the base's. The
  test follows `a_base_whose_files_cannot_be_read_skips_them_and_marks_every_finding_new` in
  `tests/audit.test.rs`.
- **TEST-2** A second regression test does the same with a `jsconfig.json` that parses at the base
  but has a field of the wrong form, such as `"include": "src"`.
- **TEST-3** The existing tests that read a `jsconfig.json` in a folder with no `tsconfig.json`
  still pass unchanged, which holds SKIP-3.

## Alternatives considered

- **Take each skipped config out of `self.named` as well as `self.configs`.** This keeps the
  invariant "every named config is served" true, so the indexing could stay. Rejected: the skips
  happen in two places (`load` and `checked`), so both would need the change, against one line for
  FIX-1, and the stand-in loop would still panic on the next path that leaves a named config
  unserved. Session's call.
- **Serve the skipped `jsconfig.json` as an empty config** (`{}`) at its stand-in path, so its
  folder still has a config. Rejected: an empty config governs the folder and stops the upward
  search, which breaks COMMIT-4's "governs nothing, and the search goes on upward". Session's call.

## Risks

- **SKIP-2 cannot be seen in the audit's output today.** Once any file is skipped at the base, every
  dead-code finding is marked new and no duplication finding is compared (COMMIT-4's
  `base-files-skipped` notice), so which config governed a file at the base does not show in the
  report. Handling: SKIP-2 follows directly from FIX-1, since with no stand-in the resolver library
  finds no config in that folder and looks further up, as it does for any folder with none. The
  tests hold SKIP-1, the part that can be seen; the builder adds a test of SKIP-2 only if an
  existing test helper can already observe the base's resolution. Session's call.
- **Another read with the same fault.** Only the two loops in `Loaded::checked` read `self.named`;
  `builds` and `named_files` iterate `self.configs`, which holds no skipped config, so they cannot
  miss a key. The stand-in loop's index is the only unguarded one.

## Left to the builder

- The test names, the made-up projects' file layout, and whether TEST-1 and TEST-2 are two tests or
  one with two cases, matching the style of `tests/audit.test.rs`.
- The exact form of the guarded read in FIX-1 (`if let Some(..) = served.get(..).cloned()`, or an
  equivalent).

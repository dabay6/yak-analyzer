# Cache an import read's values by file and symbol in the built-in reader

**Status:** draft.

**Work item:** `2026-12-05-yak-graph-import-cache`. It answers no issue. It is a follow-up to
yak-graph plan 13 (`docs/plans/2026-12-05-yak-graph-13-call-paths.md`), which let a conditional's
branches read imports; the risk was found by reading that plan's code, and nobody has seen the
analyzer hang on it.

**Covers:** requirements FACT-10 and FACT-12 of the yak-graph spec,
`docs/specs/2026-11-30-yak-graph-first-slice-design.md`: a string or a template's part that reads an
import is worked out from the file the import leads to, followed no more than 32 imports deep
(FACT-10), and a read of a conditional constant gives each of its branches' values (FACT-12). This
spec changes how fast that is worked out, not what it gives. It changes no earlier spec's text.

How to read the marks: a choice the owner made says so; every other choice is the **session's
call**, made by the Claude session that wrote this spec, and the owner rules on it by approving the
spec. **The playback** is the summary of the work the owner confirmed in the brainstorm, and **the
idea review** is the three fresh readers who reviewed the idea before this spec was written. The
brainstorm record behind both is printed by `yak work brainstorm-show --item
2026-12-05-yak-graph-import-cache`. **The builder** is whoever plans and carries out this spec.

## Intent

Speed has always been yak-analyzer's goal, and a hang is worse than slowness (the owner's words).

Terms, all in `src/readers/built_in.rs` unless named otherwise:

- **A run** of the built-in reader is one call of `BuiltIn::read`, which reads one project and turns
  it into that project's facts through `facts`. One analyzer command may read several projects, each
  in its own run.
- **`reading` and `landing`** are what `facts` works from: `reading` (`Reading` in `src/reading.rs`)
  holds every file the run read, and `landing` (`Landing` in `src/uses.rs`) finds the file and
  export a read of an import lands on.

- **A read of an import** (`Imported` in `src/strings.rs`) is a place in a file's code that reads a
  name the file imports, perhaps with members after it, as `Uri.billing.run`.
- **A target** is where such a read lands: a file that declares the export, and the **dotted
  symbol** there, the export's name followed by the members read, joined with dots, as `constants`
  keys it (`Constants`).
- **Depth** is how many imports have been followed to reach a string, counted from the string the
  reader is reporting, which is at depth 0: it is the `depth` argument `valued` is called with.
  `DEPTH = 32` is the limit: past it a read is taken as known only at run time.
- **`valued`, `known` and `values_of`** work a string's values out. `valued` gives a string's
  values; for each read of an import in it, it calls `values_of`, directly for a read that is the
  whole string or through `known` for a template's part. `values_of` finds the read's targets and
  calls `valued` on each target's strings at depth + 1. `values_of` also returns a **conditional
  flag**, true when a target's strings are branches of a conditional (`Text::branch`, `Text` in
  `src/strings.rs`); `known` gives no value when the flag is set.

**What goes wrong.** Nothing caches this work. A value whose template has k parts that read imports
does the work below it k times; a conditional whose branches read imports does it once per branch.
So the work multiplies by the number of such reads at each level, up to 32 levels: k^32 calls in the
worst case. Two shapes reach it:

- **A circle:** `a.ts` has `` export const A = `${B}${B}` `` reading `B` from `b.ts`, which has ``
  export const B = `${A}${A}` ``. The reads go round until depth 32, about 2^32 calls.
- **A converging chain** (a diamond): each level's value reads the same symbol one level down twice,
  as `` L1 = `${L2}/${L2}` ``, `` L2 = `${L3}/${L3}` ``, and so on in different files, with no
  circle. A long chain whose reads never meet again does no repeated work and is not a problem.

The output does not blow up with the work: `bounded` in `src/strings.rs` caps a value at 64 KiB
(`LARGEST`). Only the time does, and the analyzer would run for hours on such a project.

`src/strings.rs` already caches the same kind of work within one file: `Finder.values`, a
`RefCell<HashMap<(NodeId, usize), Option<Worked>>>` (`Worked` is a value as one file works it out)
keyed by the expression and the depth it was worked out at. This work does the same across files.

## Goals, non-goals and anti-goals

**Goals:**

- Each target is worked out at most once at each depth in a run, so the work is bounded by the
  number of targets times 32, however the imports read each other.
- Every value and every fact the reader reports is exactly what it reports today.

**Non-goals:**

- Any change to `DEPTH`, to what a read stands for, or to `src/strings.rs`.
- A cache that outlives one run, settings for it, or eviction.

**Anti-goals,** failures even if it technically works:

- A value that differs from today's, even near the depth limit: a result cut off deep in the chain
  standing in for a full one reached higher up.
- `known` answering differently on a cache hit than on a miss.

## Requirements

The prefixes MEMO and HANG are used by no other spec in `docs/specs/`, so a code comment may cite
these IDs without naming this spec. MEMO is not CACHE because the design spec's CACHE-1, which other
specs here cite as "design CACHE-1", is about a cache kept between runs, built only if measurements
call for one. This work keeps nothing between runs: it is a cache within one run, like
`Finder.values` in `src/strings.rs`, so design CACHE-1 does not govern it.

### The cache

- **MEMO-1** For each target, by its file's path, its dotted symbol and the depth its strings are
  worked out at (the `depth + 1` that `values_of` passes to `valued`), the reader keeps what working
  it out gave: its values, deduplicated as `values_of` does today, and whether any of its strings is
  a branch of a conditional. A later read that reaches the same target at the same depth takes these
  from the cache and does not work them out again. The key's depth is the session's call, matching
  `Finder.values` in `src/strings.rs`; the owner confirmed it in the playback.
- **MEMO-2** A cache hit gives exactly what a miss would: the same values in the same order, and the
  same conditional flag, so `values_of`, `known` and `valued` return what they return today. The
  per-target flag is what that target adds to `values_of`'s running flag, which `values_of` still
  combines across targets as today, early returns included. A target whose file gives the symbol no
  value (no entry in `Constants`) is not cached: it is one map lookup, and `values_of` returns early
  for it as today.
- **MEMO-3** The cache is built once per run of the built-in reader, in `facts`, and shared by every
  file that run reports, so work one file's strings start is not redone for another's. It lives only
  for that run and so holds one project's files: a cache kept across runs would mix two projects'
  values under the same paths. The session's call, from the idea review: a cache per file would redo
  every cross-file target for each importer.
- **MEMO-4** A circle of imports needs nothing beyond the key: each step down raises the depth, so
  no key is reached again while it is being worked out, and depth 32 still ends the circle as today.

### Proof

Every HANG test reads its project through the built-in reader, as the existing tests' `read` helper
in `src/readers/built_in/tests.rs` does (`BuiltIn::read`), and asserts the values the facts report
(`StringUse::value`), as HANG-5 requires.

- **HANG-1** A test reads a project with a doubling circle, the `a.ts` / `b.ts` shape in the Intent,
  through the built-in reader on a thread, and waits for it with a 10-second limit
  (`recv_timeout(Duration::from_secs(10))`, as in `tests/life.test.rs`). The closest model is
  `works_out_names_that_repeat_each_other_in_time_bounded_by_the_file` in `src/strings/tests.rs`,
  which does the same for the within-file cache; it waits 20 seconds, but this spec's limit is 10.
  Before the cache the test fails on the limit; after it, it ends in milliseconds and asserts the
  values reported for both files. A second test does the same for a converging chain 32 files deep,
  the full `DEPTH`, so the uncached work is about 2^31 calls whatever the machine's speed. The owner
  chose this kind of test in the brainstorm.
- **HANG-2** A test reads a converging chain, the diamond in the Intent, shallow enough that the
  uncached code finishes it quickly (a few levels), and asserts its values. It passes with the same
  assertions before and after the cache, which shows the cache changes no value.
- **HANG-3** A test reads a diamond in which the symbol reached twice, at the same depth, is a
  conditional whose branches read imports and give the same value, as `` export const C = flag ?
  `${X}` : `${X}` ``, so `values_of` deduplicates them to one value with the conditional flag set,
  and the second reach is a cache hit. One string reads that symbol as a template's part, so the hit
  comes through `known`, and the test asserts the part is reported as a hole (`Piece::Hole` in
  `src/facts.rs`, a part known only at run time): `known` gives no value for a conditional, and only
  the flag stops it here, since one value would otherwise pass its match. Another string is the
  whole read, and the test asserts its one value. It passes with the same assertions before and
  after the cache, which shows a hit keeps the conditional flag.
- **HANG-3a** A test reads a circle with one import part per level and a literal at each, as ``
  export const A = `a${B}` `` and `` export const B = `b${A}` ``, which the uncached code follows to
  depth 32 in a few dozen calls. Two strings in other files read it from different starting depths:
  one reads `A` directly, the other reads a constant that reads `A`, so `A` is first reached at
  depth 1 by one and depth 2 by the other, and their values, cut off at the limit, differ. The test
  asserts both values, and passes with the same assertions before and after the cache, which shows a
  cut-off result reached deep never stands in for one reached higher up (MEMO-1's depth).
- **HANG-4** The reader's existing tests in `src/readers/built_in/tests.rs` pass unchanged.
- **HANG-5** No HANG test calls `valued`, `known` or `values_of` directly: each reads a project
  through `BuiltIn::read` and asserts the reported values, so the same assertions hold before and
  after the cache, whatever shape the cache gives those functions.

HANG-2, HANG-3 and HANG-3a guard against a changed value, so they pass before the cache as after it.
They go in the same plan task as HANG-1's tests, so that task's recorded test run, which must fail
before the code is written, fails on HANG-1's time limit while the guards already pass.

## Alternatives considered

- **Key by file and symbol alone, without the depth.** Smaller, and one entry per target in place of
  up to 32. Rejected (the session's call, confirmed by the owner): the first visit fixes the result,
  so a result cut off by the depth limit, reached deep in a chain, could stand in for a full one
  reached higher up, and values near the limit would change.
- **Cache each read of an import (the importing file and its `Imported`), not the target.**
  Rejected: one target is reached from many reads in many files, so this saves less, and a read can
  land in several files whose answers `values_of` combines; caching the target caches the shared
  part.
- **Cache only the values, without the conditional flag.** Rejected, from the idea review: `known`
  reads the flag, so a hit would answer differently from a miss.
- **A cache per file.** Rejected (MEMO-3).
- **Lower `DEPTH`.** Rejected: k^DEPTH stays exponential, and fewer values would be worked out.
- **Mark targets in progress to break circles.** Not needed (MEMO-4).

## Risks

- **Memory.** `bounded` caps a value at `LARGEST` (65,536) counted as bytes of text plus one for
  each piece, not as bytes in memory. A template of 65,536 holes is under the cap and takes about
  1.5 MiB as a `Vec<Piece>`. An entry holds one value per branch, and a target has up to 32 entries,
  one per depth, kept for the whole run. In a real project this is a few small entries per constant
  read through imports. In a crafted one, such as HANG-1's circle, whose values grow toward the cap,
  it can reach about 48 MiB for a symbol with one value per entry (32 entries of about 1.5 MiB), and
  that again for each further branch. A hit clones the values, as `Finder.values` does. No limit is
  added, the session's call: today's uncached code builds the same values, only many more times, so
  the choice is memory held for one run against hours of work, and a limit would be a new rule about
  which values are reported, which this work does not change.
- **Threads.** The cache is a `RefCell` shared by every file of a run, so `facts` keeps reading its
  files one after another on one thread, as it does today. Reading them in parallel later (as
  `src/scripts.rs` does with scoped threads elsewhere) would need the cache behind a lock or one
  cache per thread; that is not this work.
- **A changed value.** Handled by the key's depth (MEMO-1), by keeping the flag (MEMO-2), and by
  HANG-2, HANG-3, HANG-3a and HANG-4, which assert values the uncached code gives.
- **A red test that hangs.** HANG-1's 10-second limit makes it fail rather than hang; the thread
  left running is dropped when the test process ends. Until then it keeps a core busy, so other
  tests in that run may be slower, and its temporary project folder (the `Folder` the tests' `read`
  helper writes) is left on disk, since its `Drop` never runs. Both happen only while the test is
  red, before the cache exists.

## Left to the builder

- HANG-1's fixtures must be owned or `'static` data, such as string literals, since the tests'
  `read` helper borrows its arguments and runs here on a spawned thread.
- How the cache's `RefCell` is borrowed. The borrow must end before the recursive `valued` call, or
  a nested read of the cache panics (`BorrowMutError`): look the key up in one borrow and insert in
  another, as `Finder::value` in `src/strings.rs` does, never with an `entry().or_insert_with`
  around the recursion.
- Names, and the shape of the holder: the session's call is a struct built in `facts` that holds
  `reading`, `landing`, `constants` and a `RefCell` map, with `valued`, `known` and `values_of` as
  its methods, in place of an eighth parameter, as `Finder` holds `values` in `src/strings.rs`.
- Where in `values_of` the cache sits, so long as it caches per target (MEMO-1) and `values_of`
  still combines targets and returns early exactly as today.
- The exact values HANG-1 asserts, worked out by hand from `DEPTH`, `joined` and `bounded` in
  `src/strings.rs`, and the files and depth of HANG-2's and HANG-3's chains.
- Whether HANG-1 sits in `src/readers/built_in/tests.rs` with its `read` helper, which the session's
  call prefers.

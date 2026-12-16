# duplicates at fallow's time: a lists-only reading, parsing on threads, faster grouping

**Status:** draft.

**Work item:** `2026-12-12-mcp-duplicates-resident-cache`. It answers no issue. The item was opened
under the title "Resident cache for the MCP server's duplicates tool"; the brainstorm moved it away
from a cache, and the item cannot be retitled yet, so this spec's title names the real scope.

**Amends:**

- `docs/specs/2026-11-21-parallel-cold-reading-design.md` (**the parallel reading spec**): its
  non-goal "Parsing on several threads", its alternative "Parse on the threads too", PAR-2's "On the
  base the loop reads each file through `Tree::read` as today", PAR-5's "no thread but the reading's
  own parses, so they need no larger stack", and CLOCK-1's "`scriptsParse` stays each file's time in
  the loop …, summed over the files". THR-1 to THR-7 replace them.
- `docs/specs/2026-12-12-mcp-server-design.md` (**the MCP server spec**): PACE-4's resident cache for
  `duplicates` is not built; this work takes its place (MEET-3).

**Builds on:** `main` at `f85e12b`, after the entry points item (`2026-12-12-mcp-entry-points-resident-cache`,
pull requests #102 to #104) gave every command an in-process file listing and added
`Mode::Entries`. Every source file and symbol named here is cited as it stands at that commit.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository (**the design spec**). It covers no new design requirement and leaves
CACHE-1 to CACHE-4 unbuilt.

**Names used below.** The analyzer's command `duplication` and the MCP server's tool `duplicates`
both call `duplication::document` (`src/duplication.rs`), so everything here applies to both;
**`duplicates`** below means either. Its other commands are `audit`, `complexity`, `graph` and
`entry-points`, and `links` and `impact`, which read a store for yak's code graph; the MCP server's other tools are `audit`, `complexity`, `entry_points` and **the
explain tools** (`explain_export`, `explain_file`, `import_path`). **A reading** is one run of
`reading::read_as` (`src/reading.rs`) over a tree and its file list, in one of the modes of
`scripts::Mode` (`src/scripts.rs`): `Checkout` (`graph`, `audit`, `complexity`, `duplicates` today,
the explain tools), `Store` (a store's projects, for yak's code graph) and `Entries` (`entry_points`).
**The base** is the commit `audit --base` reads beside the working tree, its files read through one
git process (`Tree::base`, `src/tree.rs`). **The statement lists** are what `forms::lists`
(`src/forms.rs`) reads from a script's parse, and what `duplication::groups` finds copies in; a
stylesheet's lists come from `styles::read` (`src/styles.rs`). **The grouping step** is
`duplication::groups`. **The lens** (`duplication::Lens`) is what a parse reads statement lists
through: it exists only where the hand-off file declares a `duplicationMinimum` (`Settings::lens`), so
"under a lens" means "where duplication is looked for". **A store's hand-off file** is the hand-off
file, format 2, that yak writes for a store, naming each of its projects (yak-graph first slice spec,
`docs/specs/2026-11-30-yak-graph-first-slice-design.md`). **The pre-read** is the working tree's reading of the files' bytes on
several threads before they are parsed (parallel reading spec PAR-1; `ahead` in `src/scripts.rs`).
**Pieces** are the groups of the four list kinds other than statements (inside statements spec,
`docs/specs/2026-11-29-duplication-inside-statements-design.md`). **Yakshaver's pack** is the set of
tools and their pinned versions yakshaver installs for a project, fallow's among them. **The five list kinds** are `ListKind`'s statements, properties, children,
rules and markup. **The MCP server item's report folder** is `<git common dir>/yak-reports/2026-12-12-mcp-server/`, where
`<git common dir>` is what `git rev-parse --path-format=absolute --git-common-dir` prints; it lives on
each of the owner's machines and is never committed. Its `pace/judged-pace.md` (Linux) and
`pace/judged-pace-windows.md` (Windows) hold the times quoted here, **the six roots** they were timed
on and the commits they were pinned at; only yakshaver is named here, since private names stay out of
the repository (CONTRIBUTING.md). Its `pace/scripts/` are **the pace scripts** that timed them.
**The judged list** is the file of times and judgments a measuring run writes; this item's is
`judged-pace.md` in its own report folder (MEET-4). **A probe build** is a scratch build, never
committed, that prints the time of each part of a step.

How to read the marks: a choice the owner made says so; every other choice is the **session's call**,
made by the Claude session that wrote this spec, and the owner rules on it by approving the spec.
**The playback** is the summary of the work the owner confirmed in the brainstorm. **The spike** is a
throwaway program the brainstorm used to time three variants of `duplication`; nothing of it is
kept. The record behind both is printed by `yak work brainstorm-show --item
2026-12-12-mcp-duplicates-resident-cache`. **The builder** is whoever plans and carries out this
spec.

## Intent

The MCP server item timed each of its tools against fallow's matching tool (MCP server spec PACE-1 to
PACE-3). `duplicates` missed fallow's `find_dupes` on every root on Windows, 2 to 4 times slower (on
yakshaver 2.61 s first call and 2.46 s warm, against 0.71 s and 0.59 s), and on four of the six roots
on Linux (on yakshaver 0.79 s and 0.72 s against 0.21 s and 0.20 s). A run of fallow with its cache
off was just as fast: fallow wins by doing less, not by caching. Fallow is the floor (owner).

Where the time goes (code read, 2026-12-13):

- **Reading it does not need.** `duplication::document` runs the whole reading `audit` runs
  (`reading::read`, `Mode::Checkout`): packages, tsconfig files, every script, type declaration file,
  Vue component, MDX document and HTML page parsed, every import resolved, the entry points found,
  every use found. The grouping step reads only the statement lists of scripts, Vue components and
  stylesheets, with the marks and the duplication settings.
- **A parse that does more than duplication needs.** For each script, `imports::parse`
  (`src/imports.rs`) runs oxc's parse, then oxc's full semantic build, the import, export and use
  finder, complexity scoring (`functions::units`), and only then `forms::lists`, which needs the
  parse's program and tokens alone.
- **One thread.** The files' bytes are read ahead on several threads (parallel reading spec PAR-1),
  but every parse runs on one thread, one file after another. Fallow's duplicate finder parses only,
  with no semantic build, on several threads (fallow's source, read in the brainstorm on 2026-12-13;
  the brainstorm record holds it).

The spike, on Linux, yakshaver at `f85e12b`, the CLI, five runs each, median:

| Variant | Wall time |
|---|---|
| today | 0.73 s |
| a cut parse: lists only, only scripts and Vue components parsed, so resolving and uses find nothing | 0.41 s |
| the cut parse, parsed on 16 threads, results taken in list order | 0.16 s |
| fallow `dupes --no-cache`, same root and settings | 0.12 s |

The output was byte-identical across the three variants (278 groups). At 0.16 s the listing took
0.02 s, reading 0.02 s, the threaded parse 0.05 s and the grouping step, on one thread, 0.067 s; the
rest was start-up. The spike kept every stage and only emptied its inputs; this spec cuts more
(ONLY-1), so the spike is an upper bound on the reading's time, not a proof of the whole.

So the work is three things, all in this item (owner): a reading of its own for `duplicates` that
reads only what the grouping step needs; parsing on several threads, for every reading; and a faster
grouping step. The owner kept the grouping step in because the Windows machine is always much slower
than Linux, so whatever gap Linux shows is wider there.

## Goals, non-goals and anti-goals

**Goals:**

- `duplicates`, through the MCP server, within 10% of fallow's `find_dupes` on the first call, on
  every one of the six roots, on Linux and on Windows (owner; MEET-1, MEET-2). Faster is welcome, not
  required.
- Every reading parses on several threads (owner), so `audit`, `complexity`, `graph` and the explain
  tools gain from it too.

**Non-goals:**

- No resident cache; design CACHE-1 to CACHE-4 stay unbuilt (owner: fallow gains nothing from its
  cache here). A cache, if the numbers still call for one, is a later item shared with the explain
  tools.
- No cut to the reading of any other command or tool. `complexity` needs only the functions, and is
  the obvious next cut, but it is not this item's.
- No change to what any command or tool other than `duplicates` prints.
- No warm-call bar: the first call decides (owner). A warm call where fallow gets faster and
  `duplicates` does not is written in the judged list and looked into, not ignored (owner; MEET-2).

**Anti-goals,** failures even if it technically works:

- Any change to `duplicates`' groups, its settings or duplication's own notices, or to their order,
  on any project, whatever the number of threads (owner). The notices and stops that leave its output
  are only those ONLY-3 names.
- Any change to any other command's output or exit, on any project, whatever the number of threads:
  findings, notices and their order, the set of gone files, and which broken file's line stops a run
  when two are broken (parallel reading spec, anti-goals).
- `audit`, or any other command, getting slower beyond run-to-run noise, as MEET-5 judges it.
- A new option, setting or environment variable for the number of threads.
- Two ways of reading the statement lists that could drift apart (ONLY-4).

## Requirements

### The lists-only reading

- **ONLY-1** `duplicates` reads through a reading of its own, named for what it reads (lists only),
  not for the command: an entry point of its own in `src/reading.rs`, beside `reading::read`,
  `reading::store` and `reading::entries`, that runs only the stages below and fills every other part
  of `Reading` with its empty default, leaving `read_as` as it is; `scripts::read` gains a fourth
  mode beside `Checkout`, `Store` and `Entries`, which chooses the files and the parse (session's
  call, from the zoom-out review: the stages it skips are most of `read_as`). It reads
  only: the hand-off file and the root; the file list; the marks (data, generated, unreported); the
  duplication settings (`Settings::of`); the scripts and Vue components that are neither data nor
  generated, for their statement lists and, for a Vue component, its passed-over blocks
  (`Scripts::blocks`), but not the digest of its text (`Scripts::texts`), which only `audit --base`
  reads (`src/inherit.rs`); and the stylesheets, as `styles::read`
  reads them today. It does not read `package.json` or tsconfig files, type declaration files, MDX
  documents or HTML pages; it does not build the resolver, resolve any import, find the entry points
  or find any use. The parts of `Reading` it does not read hold empty values, as `Mode::Entries`
  leaves `uses` (the playback, owner; session's call to drop packages, tsconfig and entries, which the grouping
  step never reads). A generated script or Vue component is not parsed at all: today it is parsed,
  its lists included, and the grouping step then leaves it out (`groups` keeps no generated file), so
  it gives nothing the grouping step uses. With no `duplicationMinimum`, so no lens, the grouping step finds nothing (`groups`
  returns no group), so the lists-only reading parses no script, Vue component or stylesheet at all,
  and `duplicates` prints its settings and the notice that no duplication is looked for
  (`duplication-not-checked`), with the notices of the stages it still runs (session's call, from the
  comprehension review: it reports only about duplication).
- **ONLY-2** A script or Vue component is parsed for its statement lists alone, exactly as today up
  to the lists: the source type chosen from its path, or from a Vue script block's `lang`
  (`imports::source_type`, `imports::read_block`); oxc's parse keeping its tokens; the same check of
  its diagnostics and fatal error; and the same retry, as a module first and then as a script, with
  the module's error given when both fail (`imports::read_as`); then the statement lists
  (`forms::lists`). No semantic build, no import, export or use finder, and no complexity scoring. A
  Vue component's blocks are read as `pages::vue` reads them under a lens. Since the parse, its check
  and its retry are the same, where a `duplicationMinimum` is declared, a script or Vue component that
  is not generated and stops today's `duplicates` stops it still, with the same line.
- **ONLY-3** `duplicates` reports only about duplication (owner). Its groups, its `settings`, and the
  notices of the stages it still runs stay byte for byte as today: the hand-off file's, the listing's,
  the marks', the loop's for scripts and Vue components (`file-gone`, `untracked-file-skipped`,
  `vue-block-not-read`), the stylesheets' (`duplication-block-not-read`), and duplication's own (`accepted-group-not-found`, the settings notice, the counts of the unreported globs). These
  leave its output: every notice and stop of the `package.json` and tsconfig stages, of the resolver
  and of the entry points stage; and every notice and stop of a type declaration file, MDX document or
  HTML page, and of a generated script or Vue component, in the loop (a tracked `.d.ts`, or a tracked
  generated script, that does not parse no longer stops `duplicates`, nor does any script with no
  `duplicationMinimum` declared; `mdx-line-not-read`, and the
  `file-gone`, `untracked-file-skipped` and `vue-block-not-read` of those files, leave; and with no
  `duplicationMinimum` declared, every notice of the loop leaves, since nothing is parsed). `audit`
  and `graph` keep reporting all of them, as entry points at fallow's time spec CUT-3 did for
  `entry_points` (owner). The notices that stay keep their words, even where they say "so its imports
  are not read" (`untracked-file-skipped`, a script block's `vue-block-not-read`): `audit` gives the
  same notices from the same code, and a notice's wording is outside this work (session's call).
- **ONLY-4** The full parse and the lists-only parse share one function for the parse: the source
  type, oxc's parse, its check and the retry as a script (ONLY-2). The statement lists, and in the full
  parse the semantic build, the finder and the complexity scoring, are separate steps after it, so
  each parse runs the steps it needs on the same parse, and a later change to the parse or to how
  lists are read lands on both (session's call, from the design-critic's review of the idea and the
  zoom-out review; a later cut for `complexity` could take the scoring alone the same way).
- **ONLY-5** A unit test inside the crate (the crate is a binary, so the tests under `tests/` reach
  only the commands) reads each working-tree project of the duplication fixtures
  (`tests/duplication.test.rs`, `tests/pieces.rs`, `tests/templates.rs`, `tests/style-blocks.rs`,
  `tests/stylesheets.rs`, and the working-tree projects with duplication in `tests/unreported.rs` and
  `tests/audit.test.rs`, which cover the unreported files and `duplicationAccepted`) through both the full reading (`reading::read`) and the lists-only one, and
  checks that the grouping step gives the same groups, in the same order, with the same duplication
  notices (session's call). The base fixtures (`tests/markup-base.rs`, `tests/rules-base.rs`) run
  `audit --base`, which the lists-only reading never serves, and stay as they are. How the test
  gets the fixtures' projects (shared with the tests under `tests/`, or made in the test as
  `src/scripts/tests.rs` makes its own) is left to the builder. The existing tests of `duplication` pass unchanged, their written-down output
  included, except where a fixture holds a notice ONLY-3 removes.
- **ONLY-6** New fixtures show ONLY-3 where it matters: a tracked `.d.ts` that does not parse, beside
  two copies of a script, makes `duplication` print its groups, where `audit` and `graph` still stop
  on it; a `package.json` that does not parse does the same; and so does a tracked script declared
  generated that does not parse. Each existing fixture of the
  duplication tests whose output changes under ONLY-3 is named in the plan with the notice it loses.

### Parsing on several threads

- **THR-1** In every reading, the working tree's and the base's, in every mode, each file the loop of
  `scripts::read` would parse is parsed on several threads, and each file's result (its `Read` with
  what its reader passed over, or why it was not read) is kept in its place in the list. The loop then
  takes the results in list order and does with each what it does today: the same notices in the same
  order, the same `gone` set, the same `unparsed` in a store's reading, and the first tracked broken
  file in list order stopping the run (owner: every reading, unless it would break something; nothing
  found breaks). On the working tree the parse is a pass of its own after the pre-read, not folded
  into it, so the pre-read and THR-6's keys keep their meaning (session's call, from the zoom-out
  review: in the spike the reading took 0.02 s of 0.16 s, so folding saves little; if Windows' timing
  shows otherwise, that is MEET-3's follow-up). This replaces the parallel reading spec's non-goal
  "Parsing on several threads" and its alternative "Parse on the threads too".
- **THR-2** One helper runs every such pass on threads, the pre-read, the parse and the stylesheets
  alike: the pre-read's `ahead` (`src/scripts.rs`), made to take the work done on each file, so there is
  one pool with one rule for refusal and panics (session's call, from the zoom-out review). The number
  of threads is PAR-4's: `available_parallelism()`, or 1 when it cannot be told,
  and never more than the files to parse. There is no setting for it. The calling thread is one of
  them, a thread that cannot start leaves its files to the others, and a panic while working on a file is
  kept in that file's place, as its result, and passed on only when the loop reaches that file in list
  order, so a stop on an earlier file still wins and a run's exit is the same as when the files were
  parsed one after another (session's call, from the critic review; this narrows PAR-3's "passes its
  panic on once every thread is joined"). So a run that succeeds today never stops because
  a thread could not start.
  A stack overflow cannot be kept this way, since it ends the process; `STACK` is sized so that none
  happens (dead-code spec LIFE-3).
- **THR-3** Every thread THR-2's helper starts, for any pass, is started with `STACK` (session's call:
  one rule for the one helper; the stack is reserved, and given memory only as it is used) (`src/main.rs`, dead-code spec LIFE-3), as the thread a reading runs on is. This replaces PAR-5's "no thread but the reading's own parses, so they
  need no larger stack".
- **THR-4** On the base, the files are still read one at a time through its one git process, in list
  order, before they are parsed, so git's first failure is still found in list order (parallel reading
  spec, non-goal "Reading the base in parallel"); only the parse runs on threads. This replaces PAR-2's
  "On the base the loop reads each file through `Tree::read` as today" (session's call: the base
  keeps its reads' order and gains the parse).
- **THR-5** Stylesheets (`styles::read`, which reads them one after another today, outside the
  scripts' loop) go on threads too, in the readings that read them (every reading in `Mode::Checkout`, and the lists-only reading, wherever a `duplicationMinimum` is
  declared: `duplicates`, `graph`, `complexity`, the explain tools, and `audit`'s working tree and
  base; `src/reading.rs`, `lens`), through THR-2's helper and in two
  passes as the scripts do: on the working tree, their bytes are read on threads, then parsed on
  threads; on the base, their bytes are read one at a time through its one git process in list order
  (THR-4), then parsed on threads. Their results are taken in list order, so their notices keep their
  order. No timing key covers them, today or after: their time stays in what the timed stages leave unexplained, the `other` the cold and warm
  measurements spec derives (its MEAS-3) (session's call: the
  owner's "every reading" covers them, and the frontend roots hold many).
- **THR-6** The timing switch keeps its keys and its line (parallel reading spec CLOCK-1; TIME-5 of
  `docs/specs/2026-11-19-cold-warm-measurements-design.md`): `scriptsRead` stays the wall-clock time of the working tree's pre-read, and each file's read
  summed on the base; `scriptsParse` becomes the wall-clock time of the parse on threads, so the keys
  still add up to nearly all of `scripts::read`'s time (session's call). This replaces CLOCK-1's
  "summed over the files" for `scriptsParse`.
- **THR-7** The pre-read's existing unit tests (`src/scripts/tests.rs`, parallel reading spec
  PTEST-1) are extended to the parse: a test runs it with 1, 2, 3 and 8 threads over a made-up list
  of more files than threads, with a script that does not parse, a Vue component, a file that cannot be
  read and a missing file among them, and checks that every run gives the same results at the same
  positions as parsing one after another (as parallel reading spec PTEST-1 does for the reading). The
  existing tests that two broken tracked scripts stop on the first by path, and every other existing
  test, pass unchanged, apart from the pre-read's own tests, which call `ahead` with the shape THR-2
  gives it and keep every check they make.

### A faster grouping step

- **GRP-1** Before it is changed, the grouping step's parts are timed by a probe build on yakshaver on
  Linux: finding the repeats of each of the five list kinds, keeping only the widest groups (which
  compares every pair of groups), removing copies in unreported files, hiding pieces behind the groups
  of statements, and sorting. The split goes in the judged list (MEET-4) (session's call: fix what the timing
  shows, not what reading the code suggests).
- **GRP-2** The parts the split shows to be most of the step are made faster, without changing what
  the step gives. The plan names each change with the part it speeds up and its timing before and
  after. Two candidates the code read found, not a list to build: the five list kinds are found
  independently and can be found on threads, through THR-2's one helper with its thread count,
  `STACK`, and rules for refusal and panics; and `outermost` compares every pair of groups, where
  groups sorted by file and start need compare only those that can overlap.
- **GRP-3** Whatever changes, the groups, their order, their copies' order, their acceptance and the
  notices are the same as before on every fixture and on the six roots (owner). Where a part is
  replaced by another way of computing the same answer (such as `outermost`'s pairs), a test runs the
  old way, kept in the tests only, and the new one over the duplication fixtures and a made-up set of
  nested and overlapping groups, and checks they agree.

### Meeting the bar

- **MEET-1** `duplicates` is timed beside fallow's `find_dupes` as the MCP server item timed them:
  with the pace scripts, through both MCP servers over stdio, the first call three times, each from a
  fresh server, the two tools taking turns, then five warm calls straight after a first, medians
  counting (MCP server spec PACE-1, PACE-2); on the six roots at the commits they were pinned at, with
  the same fallow configuration, on the owner's Linux machine and Windows machine (owner). fallow is at
  the version yakshaver's pack pins on the day, as the MCP server spec's FLOOR-1 takes it. The CLI's times are diagnostics only.
- **MEET-2** The bar is met when, on every root and both machines, the first-call median of
  `duplicates` is at most 1.1 times fallow's (owner). Where the first-call median of `duplicates` lies between 1.0 and 1.2 times fallow's, the pair
  is timed once more and the second timing decides, as PACE-3 does. A warm median where fallow is
  faster than `duplicates` is written in the judged list with its split (a probe build of
  `duplicates`, as GRP-1's) and looked into; it does not miss the bar (owner).
- **MEET-3** A root that still misses the bar after both pull requests does not hold the item: the
  item merges what it gained, and the root's times and split go in the judged list and open a
  follow-up item, for a cache or more work, through `yak work open` (owner). This takes the place of
  the MCP server spec's PACE-4 for `duplicates`.
- **MEET-4** The times, fallow's beside them, the split of GRP-1 and each judgment go in the judged
  list in this item's report folder
  (`<git common dir>/yak-reports/2026-12-12-mcp-duplicates-resident-cache/`), never in the repository.
- **MEET-5** The same sitting times the tools `audit`, `complexity`, `entry_points` (whose HTML
  pages are parsed on threads too, few as they are) and the explain tools, as MEET-1 times `duplicates`,
  once with this work's build and once with `f85e12b`'s; the commands `audit`, `complexity` and
  `graph` run the same reading, so the tools' times stand for them. The `audit` tool is timed with a
  base (MCP server spec PACE-2), so it covers two readings parsing on threads at once. A store's
  reading, which no tool runs, is timed the same way through the command `links` on yakshaver's store
  hand-off file, timed from outside, five runs, median (session's call, from the zoom-out review). A tool whose first-call or warm median is slower with this work by more than a tenth is
  timed once more, and if still slower is a fault fixed before the pull request leaves draft
  (session's call; it holds the anti-goal).
- **MEET-6** The Windows timing runs from a package sent to the Windows machine by Taildrop: the
  Windows build of the analyzer, the six roots' hand-off files the pace scripts use
  (`pace/scripts/handoffs.py` writes them), the pace scripts and their settings, and a file of
  instructions an agent there follows to run the timing and bring back the results, as the entry
  points item's Windows timing was run (owner). The package holds no private repository; the roots
  are already on that machine.
- **MEET-7** Before any timing counts, `duplicates`' output on each of the six roots is compared with
  `f85e12b`'s: the groups and `settings` are byte-identical, and the notices differ only by those
  ONLY-3 removes. A difference is a fault, not a timing.

### The two pull requests

- **PR-1** The first pull request holds the lists-only reading (ONLY-1 to ONLY-6) and parsing on
  threads (THR-1 to THR-7), with MEET-7's comparison, `duplicates` timed on Linux (MEET-1), and
  MEET-5's check on Linux, since parsing on threads lands here, so the gain of the two is known, and no
  other command slower, before the grouping step changes (session's call: the spike measured them
  together). It leaves draft only once that check passes.
- **PR-2** The second, stacked on the first, holds the grouping step (GRP-1 to GRP-3) and the
  measuring against the bar on both machines (MEET-1 to MEET-7).

## Alternatives considered

- **A resident cache** (design CACHE-2 to CACHE-4), which the item was opened for under the MCP
  server spec's PACE-4. Rejected by the owner: fallow is as fast with its cache off, so the gap is
  work done, not work repeated, and a cache would still list and check every file.
- **Only the cut, with no threads.** Rejected: in the spike it reached 0.41 s against fallow's 0.12 s
  on Linux; the parse of the lists themselves is most of what is left.
- **Only threads, with no cut.** Rejected: it keeps resolving and finding uses, about 0.19 s on
  yakshaver on Linux in the spike, above fallow's whole answer.
- **Keeping every stage of today's reading and emptying its inputs**, as the spike did, so that every
  notice stays. Rejected by the owner: `duplicates` reports only about duplication, and keeping the
  entries and packages stages costs time for notices about something else; `audit` reports them.
- **Parsing on threads only in the lists-only reading.** It was the session's first guess. Rejected
  by the owner, from the zoom-out review: it leaves two ways to parse in `scripts::read`, and the
  parallel reading spec's reason against threads ("parsing is not where the cold time goes") no longer
  holds.
- **Each thread reading and parsing its own files in one pass**, as the spike did, rather than
  parsing after the pre-read. Rejected (session's call, from the zoom-out review): the timing switch's
  keys would lose their meaning, and the reading was 0.02 s of the spike's 0.16 s on Linux. Taken up
  again only if Windows' timing shows the reading matters (MEET-3).
- **Stopping at the cut and threads, about 30% over fallow on Linux.** Rejected by the owner: Windows
  widens any gap Linux shows.

## Risks

- **The cut drops something the grouping step reads.** Handled by ONLY-5 (every duplication fixture
  through both readings) and MEET-7 (the six roots compared with today's output).
- **The two parses drift apart.** Handled by ONLY-4 (one shared parse, the lists a step after it) and ONLY-5.
- **Threads change an output's order or which broken file stops a run.** Handled by THR-1's results in
  list order, THR-7's thread counts, and the existing tests of two broken files.
- **Memory.** Every helper thread reserves `STACK`, 256 MiB of address space, which the system gives
  memory only as it is used (`STACK`'s own comment in `src/main.rs`; true of Linux's default
  overcommit, of Windows' reserved stacks and of macOS); `audit --base` parses both sides at once, so up to twice the machine's parallelism of them.
  On 64-bit systems the reservation is far inside the address space. A host that limits address space
  (`ulimit -v`), or that turns overcommit off, may refuse a thread; THR-2 leaves its files to the others, so the run is slower, not
  wrong. Each thread also holds one parse's tree at a time, freed before the next file. The base's file
  bytes are now all held at once before its parse (THR-4, THR-5), as the working tree's already are
  after the pre-read, so `audit --base` holds both sides' bytes at once: the size of the files it
  parses, twice. Accepted: the working tree's pre-read already holds one side's.
- **A broken file now costs every file's parse before the stop**, where today the loop stops as soon
  as it reaches it. Accepted: it costs at most one threaded parse, and the stop and its line are
  unchanged.
- **An MCP call the server gives up on as over time keeps its threads busy** while the next call runs
  (`src/serve/worker.rs`). Since a second call that overruns while an abandoned one still runs ends
  the server (MCP server spec SRV-6a), busy threads make that a little likelier. Accepted: parsing on
  threads makes the abandoned call itself end sooner, the limit is far above every timed call, and
  MEET-1's timings show how far.
- **The bar is near run-to-run noise.** 10% of fallow's 0.12 s is 12 ms. Handled by PACE-2's medians
  and PACE-3's retime of a near pair (MEET-2), and by MEET-3: a miss opens a follow-up, it does not
  hold the item.
- **The grouping step's fix finds less than the gap.** The spike leaves about 0.03 s to find in a
  step of 0.067 s, on Linux alone. Handled by GRP-1's timing before the fix, and by MEET-3.
- **Another command gets slower**, such as a reading of a few files paying for threads. Handled by
  MEET-5, and by THR-2's count, never more than the files.

## Left to the builder

- The name of the fourth mode and of the reading's entry point (ONLY-1), within "named for what it
  reads".
- How the lists-only parse and the full parse are split (ONLY-4), and how a Vue component's blocks are
  read under the lists-only parse (ONLY-2).
- How `ahead` is made to take the work done on each file (THR-2).
- Which parts of the grouping step change, from GRP-1's split (GRP-2).
- The Windows package's layout and instructions (MEET-6).

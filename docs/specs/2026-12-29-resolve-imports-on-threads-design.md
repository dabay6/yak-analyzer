# Resolve imports on several threads, so the explain tools meet fallow's time

**Status:** draft.

**Work item:** `2026-12-13-mcp-explain-resident-cache`. It answers no issue. The item was opened under
the title "Resident cache for the MCP server's explain tools"; the brainstorm moved it away from a
cache, and its id stays.

**Amends:** `docs/specs/2026-12-12-mcp-server-design.md` (**the MCP server spec**), PACE-4: the
resident cache it asks for is not built for the explain tools; this work takes its place (MET-3).

**Builds on:** `main` at `ebdec71`. Every source file and symbol named here is cited as it stands at
that commit. It uses the helper for passes on threads that
`docs/specs/2026-12-15-duplicates-at-fallow-time-design.md` (**the duplicates spec**) made, in its THR-1
to THR-3.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md` in
the yakshaver repository. It covers no new design requirement, and leaves that spec's cache requirements,
CACHE-1 to CACHE-4, unbuilt.

**Names used below.** **The explain tools** are the MCP server's `explain_export`, `explain_file` and
`import_path`. **fallow** is the analyzer yakshaver uses today; its matching tools are `trace_export`,
`trace_file` and `trace_import_path`. **A reading** is one run of `reading::read` (`src/reading.rs`) over
a project's files; every explain call makes one. **Resolving** is the part of a reading that works out
where each import leads: `Resolver::resolve` (`src/resolve.rs`). **The first call** is the first one a
freshly started server answers, and **a warm call** is one made straight after another.
**The trial** is a throwaway copy of the analyzer that the brainstorm timed; nothing of it is kept.

A choice the owner made says so. Every other choice is the **session's call**, made by the Claude
session that wrote this spec, and the owner rules on it by approving the spec. The record of the
brainstorm is printed by `yak work brainstorm-show --item 2026-12-13-mcp-explain-resident-cache`.

## Intent

An agent asks the explain tools why an export is used, what a file imports and who imports it, and how
one file reaches another. fallow is the bar for how fast they answer (owner). On 2026-12-13 they took
0.65 s to 0.72 s on yakshaver, where fallow took 0.23 s to 0.43 s, so the item was opened for a cache.

Later work (pull requests #102 to #104, #113 and #114) made every reading faster. Timed again on
2026-12-29 on Linux, on yakshaver, the first call now beats fallow and only warm calls are slower.
Of a reading's 0.29 s, resolving takes 0.17 s, on one thread; parsing, already on threads, takes
0.02 s.

The trial resolved each script on several threads. Warm calls on yakshaver, Linux, 16 threads, the
median of ten, the three taking turns call by call on a busy machine:

| Tool | Before | On threads | fallow |
|---|---|---|---|
| `explain_export` | 0.37 s | 0.22 s | 0.33 s |
| `explain_file` | 0.36 s | 0.21 s | 0.27 s |
| `import_path` | 0.41 s | 0.23 s | 0.31 s |

Resolving went from about 0.19 s to 0.03 s, and the output of `graph` was the same, byte for byte, on the
three repositories compared.

Resolving is slow on one thread because yakshaver has 21,065 imports, at about 9 µs each, and not because
of one slow part. A second scratch build timed the parts and cut the two repeats that showed: it found the
tsconfig that governs a script once per script, not once per import, and made each file name to look for
only when it was needed. Medians of 12 runs of resolving alone, on yakshaver, on a busy machine:

| Code | 1 thread | 4 threads | 16 threads |
|---|---|---|---|
| Today's | 242 ms | 70 ms | 34 ms |
| With both repeats cut | 193 ms | 52 ms | 29 ms |

## Goals, non-goals and anti-goals

**Goals:**

- The explain tools are no slower than fallow, on Linux and on Windows.
- Every reading gains, since `audit`, `complexity` and `graph` resolve imports the same way.

**Non-goals:**

- A cache. The owner likes one for calls repeated in a row, but only if it is never stale; it is an item
  of its own, `2026-12-29-mcp-hash-checked-cache` (owner).
- Putting any other step of a reading on threads, such as finding uses.
- A setting for the number of threads.

**Anti-goals,** failures even if it technically works:

- An answer, a notice, or the message of a run that stops differs from today's, or differs from one run
  to the next.
- Another tool gets slower.

## Requirements

### Resolving on threads

- **LEAD-1** `Resolver::resolve` works out where the imports of each script lead on several threads, one
  script at a time on each, through `scripts::ahead` (`src/scripts.rs`), the one helper for such passes.
  The number of threads is `scripts::threads`' for the machine's parallelism and the number of scripts.
  This holds in every reading that resolves, `audit`'s base included. Working out one import reads only
  what the reading already holds, and neither the disk nor git, so scripts do not depend on each other.
- **LEAD-2** The results are taken in the scripts' order, by path. When working out more than one script
  fails, the run stops on the first of them by path, with the message it gives today. A script whose
  slot holds no result is worked out by the thread that takes the results, as
  `scripts::read` does for a file no thread parsed, and a panic is passed on when its script is reached
  (`scripts::taken`).
- **LEAD-3** What follows does not change: git is asked once, after every script is worked out, about all
  the paths that led to no file.
- **LEAD-4** The timing line keeps its keys. `resolve` stays the wall-clock time of the whole step.

### Proof

- **SAME-1** A unit test resolves a made-up project with 1, 2, 3 and 8 threads, and with more scripts
  than threads, and gets the same outcomes and rules in the same order each time. It checks them against
  the outcomes written in the test, not only one run against another.
    - Its imports include one that leads to a file, one that leads outside the project, one that leads to
      no file, and one that leads to a file git ignores.
    - Some go through a tsconfig's `paths`, from several scripts under one tsconfig and from scripts under
      another. Only such imports reach the tsconfig library's cache, which the threads share.
    - Each number of threads starts from tsconfigs loaded afresh, so that the cache starts empty.
- **SAME-2** Every existing test passes unchanged.
- **SAME-3** On each root that MET-1 times, `graph` prints the same bytes with this work's build and with
  `ebdec71`'s, run on the same checkout, before any timing counts. So does `links` on yakshaver's store
  hand-off file (the file, format 2, that yak writes for a store, naming each of its projects). A
  difference is a fault.
- **SAME-4** A test covers the order of failures (LEAD-2). In two folders, a tsconfig and a second config
  extend each other in a loop, which the analyzer finds only while it resolves, and a script in each
  folder imports a package. With 1 thread and with 8, the run stops on the script that is first by path.

### Meeting fallow's time

- **MET-1** The explain tools are timed beside fallow's as the MCP server spec's PACE-1 and PACE-2 say:
  through both servers, on the same six roots and commits, on the owner's Linux and Windows machines,
  with the pace scripts in the report folder of `2026-12-12-mcp-server`. The Windows times are the
  first taken for these tools, and run from a package sent to that machine, as the duplicates spec's
  MEET-6 says.
- **MET-2** The bar is met on a root when neither the first-call median nor the warm median of any explain
  tool is slower than fallow's there. Where two medians are within a tenth of each other, the pair is
  timed once more and the second timing decides (PACE-3).
- **MET-3** A root that still misses the bar does not hold this work back: what it gained is merged, and
  that root's times are written on the cache item, `2026-12-29-mcp-hash-checked-cache`. This takes the
  place of PACE-4 for the explain tools.
- **MET-4** In the same sitting, the other tools that resolve imports, `audit`, `complexity` and
  `entry_points`, are timed with this work's build and with `ebdec71`'s. `duplicates` resolves none. A
  store's reading, which no tool makes, is timed through the command `links` on the file SAME-3 names,
  five runs, their median. One whose first-call or warm median, or `links`' median, is slower by more than
  a tenth is timed once more, and if it is still slower, that is a fault to fix before merging.
- **MET-5** The times and judgments go in `judged-pace.md`, with the machine's name for the Windows run,
  in this item's report folder, never in the repository. Of the private roots, only yakshaver is named in
  the repository.

## Alternatives considered

- **A cache of the last reading in the server.** A repeated question could be answered in about 0.03 s to
  0.05 s, by the brainstorm's estimate. Rejected for this item (owner): it does nothing for the first
  call or for the call after an edit, it holds a project's reading in memory, and it needs a check that
  every file is unchanged on every call.
- **A reading of their own for the explain tools,** as `duplicates` and `entry_points` have. Rejected: the
  three tools need every import resolved and every use found, so there is little to leave out.
- **Resolving a script on the thread that parsed it,** in one pass. Rejected: resolving a file needs only
  the listing, but it would mix two steps that are timed and tested apart, to save little: the parse
  takes 0.02 s.

- **Cutting the repeated work instead of using threads.** Rejected: it takes a fifth off resolving, where
  threads take off six sevenths, so the explain tools would still be slower than fallow on warm calls.
- **Cutting it as well.** Rejected for now: with threads it saves about 5 ms of a call of about 0.2 s, for
  a second way through the code that looks for a file. MET-3's times on Windows may give it a reason.

## Risks

- **Threads change an order, or which failure stops the run.** Handled by LEAD-2. SAME-1 and SAME-3 check
  the order of the results, and SAME-4 which failure stops the run.
- **The library that finds the tsconfig of a file keeps a cache inside itself,** which threads now share.
  It is `oxc_resolver`, given the configs from memory. The trial compiled, so the compiler accepts sharing
  it, and its output was the same. SAME-1 fills that cache from several threads, in every run of the test
  suite, and SAME-3 compares whole projects.
- **`audit` makes two readings at once,** each with its own threads, so it may start twice as many as the
  machine runs at once. Parsing already does this; MET-4 times it.
- **Windows gains less than Linux.** Not known until it is timed; MET-3 says what happens then.

## Left to the builder

- How `resolve` is given the number of threads for SAME-1's test.
- Where the test sits, and the made-up project it uses.

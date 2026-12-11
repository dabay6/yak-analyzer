# Cut an impact answer by closeness, and list every direct use on request

**Status:** draft.

**Work item:** `2026-12-05-impact-cut-by-closeness`. It answers no issue. It was found on 2026-12-05
while comparing yak-analyzer's `impact` with other code-graph tools, as the item's description says
(`yak work show --item 2026-12-05-impact-cut-by-closeness`).

**Amends:** `docs/specs/2026-11-30-yak-graph-first-slice-design.md` (**the first slice** below): its
IMP-3 (the order an answer is listed in, which this spec keeps for display but no longer uses to choose
what the cut keeps), IMP-6 (which places the cut keeps, and what it says) and CMD-1 (a new option of
`impact`). VERS-1 holds: the JSON document only gains keys.

**Also amends:** `docs/specs/2026-12-06-yak-graph-python-reader-design.md`, its Risks entry "A call
guessed at many candidates floods the answer", which accepts that risk because IMP-6's cut bounds an
answer's size. An answer asked for with `--direct` (DIRECT-1) has no such bound; this spec's Risks
says how that is handled instead.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository, as the first slice does; this spec changes none of its statements.
**Covers:** no requirement ID of the design spec: `impact` is the first slice's own, built where the
owner set the design spec's statements aside (the first slice's Builds from). It keeps AN-7 (the
analyzer does not guess through what it cannot read): an uncertain place stays marked, never shown as
certain.

How to read the marks: a choice marked **owner** is one the owner made in the item's brainstorm; one
marked **session's call** is one the Claude session that wrote this spec made, which the owner rules
on by approving the spec. The brainstorm record (`yak work brainstorm-show --item
2026-12-05-impact-cut-by-closeness`) holds each question, answer and decision.

## Intent

`yak-analyzer impact` answers "what does changing this file or symbol affect?" across a store's
projects. **A store** is the set of projects, often in several repositories, that one hand-off file
names (the first slice, CMD-1). A person reads the answer's text at a terminal. **yakshaver**, the
program this analyzer is built for, runs `impact --json` from a tool its AI coding agent calls (**the
agent tool** below), and reads the JSON.

Terms, as the first slice and `src/impact.rs` use them:

- **A place** is a symbol at its declaration, or a whole file, in one project.
- **A chain** is the path of dependencies from a changed place to an affected one. Each step after the
  first is a reference, an implementation or override, a use through an interface or base member, a
  candidate, a link, or a package publication (`How` in `src/impact.rs`). **Its length** is its number
  of steps after the changed place, not counting two kinds of step that only move from a place onto
  something that holds it (session's call, from the spec's comprehension and critic reviews: the uses
  past them are code that must be edited):
  - a package publication step (`How::Published`, the first slice's IMP-7), from a place onto the
    package it is part of; and
  - a step from an object's member onto an object that holds it (the first slice's IMP-8: a reference
    to `Uri.billing` or `Uri` depends on each member under it), such as from `Uri.billing.run` to
    `Uri.billing`.

  So a place that uses the changed place itself is at length 1; so is code that reads `Uri.billing` or
  destructures `Uri` when `Uri.billing.run` changes; and so is another project's use, through a
  package link, of the package the changed place is published in.
- **A certain place** is one an exact chain reaches. **An uncertain place** is one only a chain through
  an ambiguous link, or through a candidate the language reader that read the file could not choose
  between, reaches; the answer already marks it `ambiguous` (IMP-4). An affected place shows its shortest exact chain when it has
  one, and otherwise its shortest chain of any kind.
- **A direct use** is a place reached by a chain of length 1. A use of an export through a file that
  re-exports it (an index or "barrel" file), under its own name or a new one, is already a direct
  use: the TypeScript reader resolves such a use to the export's declaration (`src/readers/built_in/tests.rs`,
  the `Uri as Routes` case).
- **The places that may be affected** are IMP-4's call sites that may reach a changed or affected
  route or procedure, which a person checks by hand. They have no chain. A call site that is itself
  a changed or affected place is not listed among them: it is already listed (`src/impact/possible.rs`).

Today the answer sorts the affected places by project, file, line and symbol (IMP-3), then cuts it at
500 places (IMP-6), keeping the first 500 in that order. Which places survive therefore depends on file
paths, not on how close they are to the change. On one front end, renaming a constants object, the
answer dropped 82 direct importers of the object and 17 direct users of a base type while it kept
chains of 6 to 10 steps. The graph held every edge; only the listing lost them. The text output also
prints the number kept ("Affected: 500"), not the number affected; the number left out is only on the
answer's last line.

The owner uses `impact` for two things, which need different answers (owner):

1. **A question,** "what would this change affect?" A short answer is fine: the closest places, and
   the count of everything affected. The limit is right here: it keeps an agent's context small.
2. **Acting on a change,** "go ahead and rename it." The agent edits only the direct uses, so it needs
   every direct use, uncut, and nothing deeper. Handing it the closest 500 and a count would leave it to
   find the rest itself; handing it every place at any depth would bury the places it must edit among
   thousands it must not touch.

## Goals, non-goals and anti-goals

**Goals:**

- When an answer is cut, it keeps the closest places: every certain place before any uncertain one,
  and within each, shorter chains before longer ones.
- An answer says how many places are affected in all, not only how many it kept.
- An agent about to edit code can ask for every direct use of a change, uncut.
- A cut answer tells its reader how to ask for every direct use.

**Non-goals:**

- Changing yakshaver's agent tool to pass the new option. That is a follow-up item in the yakshaver
  repository (session's call: this item covers yak-analyzer only).
- Ranking the places that may be affected by closeness: they have no chain.
- Changing the limit of 500, which the first slice leaves to the builder once measured.
- Paging, or any other way to fetch the rest of a cut answer.

**Anti-goals,** failures even if it technically works:

- A cut answer that drops a certain direct use while it keeps a place further away.
- An uncertain place kept while a certain one is dropped, whatever their chain lengths (owner).
- An answer whose display order or JSON shape changes for a caller that asks nothing new: the kept
  places print in IMP-3's order, as today.
- An answer that says or implies nothing else is affected when it was cut (IMP-5).

## Requirements

### Which places the cut keeps

- **NEAR-1** When an answer has more affected places than its limit, the cut keeps them by rank: every
  certain place ranks ahead of every uncertain one (owner); within each, a shorter shown chain ranks
  ahead of a longer one; and places of the same rank keep IMP-3's order between them (session's call:
  a stable order the first slice already defines). This replaces IMP-6's "kept first, in IMP-3's
  order" for which places are kept.
- **NEAR-2** The places the cut keeps are listed in IMP-3's order, grouped by project and file, as
  today: rank chooses which places are kept, never where they are printed (session's call, from the
  idea review: the text's grouping and the JSON's order stay as callers read them).
- **NEAR-3** The places that may be affected keep IMP-6's handling: they take the room the affected
  places leave, in IMP-3's order.

### What a cut answer says

- **TOTAL-1** The text of every answer states how many places are affected in all, before any cut,
  on its `Affected:` heading, with how many are shown when the answer is cut (as in `Affected: 1,240
  (the nearest 500 shown)`) (session's call: the heading printed the kept count, which read as the
  total). The JSON document is unchanged here: its totals are already the places listed plus its `cut`
  counts (session's call, from the spec's zoom-out review).
- **TOTAL-2** When an answer asked for without `--direct` has affected places cut, its text's notice
  of the cut also names `--direct` and what it gives: every direct use of the change, uncut. The
  notice does not name it when only places that may be affected were cut, nor in an answer asked for
  with `--direct`, since `--direct` would not bring those back (session's call, from the idea review:
  a reader who needs the rest must be told how).

### Every direct use

- **DIRECT-1** `impact` takes a new option, `--direct`. With it, the answer lists every direct use of
  the changed places and nothing further away, and its affected places are never cut (owner: the
  agent needs only the direct uses, all of them). `--direct` goes with `--json` or without it, and the rest of CMD-1 is unchanged.
  This adds to CMD-1.
- **DIRECT-2** With `--direct`, a place that has a certain chain of length 1 is listed as certain. A
  place whose only chains of length 1 are uncertain is listed, marked ambiguous, even when a longer
  certain chain also reaches it, and it shows that uncertain chain of length 1, not the longer certain
  one, so the agent checks it by hand rather than missing a break (session's call: IMP-5's "never
  implies nothing else is affected"). So with `--direct`, `ambiguous` means "no certain chain of
  length 1 reaches it", where without it, it keeps today's meaning, "no certain chain reaches it".
  Places are listed in IMP-3's order, as NEAR-2 says.
- **DIRECT-3** With `--direct`, the places that may be affected are those that may reach a changed
  place itself, and a call site is left out as already listed when it is a changed place or a direct
  use. They are cut at 500 of their own, in IMP-3's order, which the direct uses do not count
  against, and the cut is said as today (session's call, from the spec's zoom-out review: they are
  checks by hand, not edits, and can be every run-time call of their kind in the store).
- **DIRECT-4** With `--direct`, the answer states that it lists direct uses only: the text on its
  heading, which replaces `Affected:` (as in `Direct uses: 82`), and the JSON with a new key whose
  value is `true`, present only in an answer asked for with `--direct` (so an answer asked for without
  it keeps today's shape). Everything IMP-5 lists as
  not seen is stated as it is today.

### Proof

- **PROOF-1** A test builds an answer of more than 500 affected places in which the closest places
  sort last by IMP-3's order, and shows the cut keeps every place at length 1, drops the farthest, and
  lists what it keeps in IMP-3's order (NEAR-2).
- **PROOF-2** A test shows an uncertain place at length 1 is dropped before a certain place at length 2
  when the limit allows only one of them.
- **PROOF-3** A test of the text of a cut answer shows the total of TOTAL-1 and the notice of TOTAL-2;
  a test of an answer that is not cut shows the total equal to what is listed; and tests show the
  notice does not name `--direct` when only places that may be affected were cut, nor in an answer
  asked for with `--direct`.
- **PROOF-3a** A test shows that when the affected places take fewer than 500, the places that may be
  affected fill the room left, in IMP-3's order (NEAR-3).
- **PROOF-4** A test of `--direct` on an answer of more than 500 direct uses, with deeper places too,
  shows every direct use, no deeper place, no cut of the affected places, the marking of DIRECT-2, and
  DIRECT-4's statement. Among its places are one reached by an uncertain chain of length 1 and a
  certain chain of length 2, which is listed, marked ambiguous; a reader of a destructured object that
  holds the member asked about (IMP-8), which is listed; and another project's use of the package
  through the package-as-a-whole fallback, which is listed.
- **PROOF-5** A test of `--direct` shows the places that may be affected are those that may reach a
  changed place, cut at 500 of their own whatever the number of direct uses (DIRECT-3); and a test of
  the JSON of an answer asked for without `--direct` shows no DIRECT-4 key.

## Alternatives considered

- **Re-sort the whole answer by chain length.** It puts the closest places at the top, but changes
  IMP-3's display order: the text's grouping by project and file would repeat headings, and the JSON
  order callers read would change. Rejected for NEAR-2: rank chooses, IMP-3 displays.
- **An option that turns the cut off for the whole answer (`--all`).** `--all` already means "list
  every one" on `complexity` and `duplication`, so the name would fit. But the whole answer is every
  dependent at any depth: for a rename, thousands of places that need no edit, with nothing marking the
  ones that do, and no bound on size, which the Python reader spec relies on for candidates
  (`docs/specs/2026-12-06-yak-graph-python-reader-design.md`, Risks). Rejected by the owner in favor of
  the direct uses only.
- **Raise the limit.** It moves the problem: a larger front end drops direct uses again, and every
  answer gets larger for every caller. Rejected.
- **Paging through a cut answer.** It lets a caller reach everything, but adds state across calls and
  still sends an editing agent every deeper place. Rejected as more than the need.
- **Rank by chain length alone, certain and uncertain together.** It would keep an uncertain place at
  length 1 over a certain one at length 2. Rejected by the owner.

## Risks

- **A change with a very large number of direct uses floods `--direct`.** A widely used constant or a
  common method name read as candidates (the Python reader's PYF-7) can have thousands of direct uses,
  and `--direct` never cuts its affected places, so it drops the bound the Python reader spec relies on (see Also amends).
  Accepted (owner: the agent needs every direct use): the caller asked for every one, because each may
  need an edit; uncertain ones are marked so the agent checks them by hand; the default answer keeps
  its cut, so only a caller that asks loses the bound. The yakshaver follow-up decides when the agent
  asks for it.
- **A place needing an edit at length 2.** An override of a renamed member, or a class implementing a
  renamed interface member, is reached in one step (`How::Implements`, `How::Through`), so it is a
  direct use. Code reading an object that holds the changed member (IMP-8) is at length 1, because the
  member-to-holder step is not counted. Another repository's import of an export lands on the export
  when the link can map it (the first slice's LINK-4, `src/linking/packages.rs`), a plain link at
  length 1; only an import it cannot map lands on the package as a whole. Because the publication step
  is not counted, every such fallback use of a package is a direct use of any change in that package,
  even a private helper's. Each of these lists more than must be edited, never fewer, which the owner
  prefers to a missed break: uses through a renamed re-export (`export { FOO as BAR }`) are listed
  although only the re-export needs an edit; and reading `Uri` is listed for any change under it.
  Accepted. If an edit is found two counted steps away, it is a gap in which steps are counted, fixed by
  amending the length term.
- **Callers that read the text's `Affected:` number.** TOTAL-1 changes what that number means once an
  answer is cut. Only people read the text; yakshaver reads the JSON, which only gains keys (VERS-1).
- **Cost.** Ranking sorts the affected places once more before the cut; `--direct` walks only until
  length 1, past the uncounted steps. Neither adds a read or a link.

## Left to the builder

- The name of DIRECT-4's JSON key, and the exact wording of the text lines;
  the examples above show intent, not text.
- How the walk produces direct uses for `--direct`, as long as DIRECT-2 holds: a filter of the
  answer's shown chains to length 1 does not, since a place's shown chain is its shortest certain one.
- How the ranking of NEAR-1 is carried out, such as sorting a copy before the cut and re-sorting what
  is kept into IMP-3's order.
- Updating the `impact` usage line in `src/cli.rs`, and `CONTRIBUTING.md`'s `impact` command line and
  its paragraph on what interface version 1 covers, to name `--direct`.
- The yakshaver follow-up pins the analyzer release that adds `--direct`, as yakshaver pins every
  release it runs.

# Record a TypeScript re-export statement as a use of what it re-exports

**Status:** draft.

**Work item:** `2026-12-12-reader-reexport-statement-reference`. It answers no issue. It was split out
of `2026-12-05-impact-cut-by-closeness`, whose spec's amendment "The re-export statement moves to its
own work item" names it (LATER-1).

**Amends:** `docs/specs/2026-12-11-impact-cut-by-closeness-design.md` (**the impact spec** below), its
amendment of 2026-12-11: LATER-1 (the reader now records a re-export statement, in the forms OUT-1
names), LATER-2 (`--direct` no longer says it leaves re-exports out, and is no longer short of the whole
truth for that reason) and PROOF-7 (its expected text and JSON). VERS-1 of
`docs/specs/2026-11-30-yak-graph-first-slice-design.md` (**the first slice** below) holds: the JSON
document keeps every key it has.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository, as the first slice does. **Covers:** no requirement ID of the design
spec: `impact` and its facts are the first slice's own (the first slice's Builds from).

How to read the marks: a choice marked **owner** is one the owner made in the item's brainstorm; one
marked **session's call** is one the Claude session that wrote this spec made, which the owner rules
on by approving the spec. The brainstorm record (`yak work brainstorm-show --item
2026-12-12-reader-reexport-statement-reference`) holds each question, answer and decision.

## Intent

`yak-analyzer impact --direct` lists every direct use of a changed file or symbol (the impact spec,
DIRECT-1). Its user is yakshaver's agent tool: an AI coding agent about to make an edit such as
renaming a constant asks it for every place that uses the constant, so it misses none in the rename.
Nothing calls `--direct` yet; it was added by the impact work, now merged.

Terms, as the first slice and the code use them:

- **A re-export statement** is a TypeScript or JavaScript statement in one file (**the re-exporting
  file**, often an `index.ts`) that offers a name another file declares, without declaring it:
  `export { FOO } from './foo'`, `export * from './foo'`, or an imported binding exported again
  (`import { FOO } from './foo'; export { FOO }`).
- **A use** is a reference fact (the first slice, FACT-1): a place that references a symbol. An
  `impact` answer lists the places that hold uses. A place is a symbol at its declaration's line, or,
  for code outside every symbol, the whole file at line 0, which the text prints as `the whole file`
  (`at()` in `src/impact.rs`, `grouped()` in `src/impact_command/text.rs`).
- **The built-in reader** is the TypeScript and JavaScript reader compiled into the analyzer
  (`src/readers/built_in.rs`); other languages are read by external readers (`src/readers/external.rs`).

Today the built-in reader records no use for a re-export statement in any of its three forms
(`file()` in `src/readers/built_in.rs` builds references only from reads in code and from exports' and
members' own dependencies; `offered()` in `src/imports.rs` records a name passed on against its import
and records no use). Linking does follow re-exports: a file that imports `FOO` from the index is a use
of `FOO` in `foo.ts` (`Landing` in `src/uses.rs`). So `--direct` lists every importer of `FOO` but not
the index file, whose `export { FOO } from './foo'` a rename must also edit. Until this work, `--direct`
says so (LATER-2's line and `notListed: ["reExports"]`), and is counted short of the whole truth
(`Report::short` in `src/impact_command.rs`), so it never says "Nothing else depends on it."

## Goals, non-goals and anti-goals

**Goals:**

- An agent renaming an export finds, in `--direct`'s list, every re-exporting file whose text names that
  export.
- With that gap closed, `--direct` stops saying it leaves re-exports out, and an empty `--direct`
  answer with nothing else missed says "Nothing else depends on it."

**Non-goals:**

- The line of the re-export statement inside the re-exporting file. The file is listed as `the whole
  file`; the agent searches it for the name. Showing the line a use is made on, for every reader, is
  the queued work item `2026-12-12-impact-reference-line-on-step` (owner).
- `export * from` and `export * as ns from`: they name no single export, and a rename never edits them
  (owner).
- Re-exports in other languages, such as a Python `__init__.py` that imports a name to pass it on: that
  is each external reader's own facts.
- Dead-code findings, `uses`, and package linking: they are computed from the reader's reading, not from
  the reference facts this work adds, and do not change.
- yakshaver's agent tool, which is to pass `--direct` for a rename and pass `notListed` on to the agent:
  that is yakshaver's own work, with no item yet.

**Anti-goals,** failures even if it technically works:

- An `export *` that makes every user of the index file affected, or a re-export use that makes the
  index's own exports and their importers affected: the over-count the impact spec's LATER-1 chose a
  whole-file holder to avoid.
- A dead-code finding, a `uses` answer, or a package link that changes because of this work.
- A JSON key removed or renamed (VERS-1).

## Requirements

### Reader

- **REX-1** The built-in reader records a use for each named re-export statement, of the symbol the
  name passes on: `export { X } from 'm'`, `export { X as Y } from 'm'`, `export type { T } from 'm'`,
  `export { default as X } from 'm'`, and an imported binding exported again (`import { X } from 'm';
  export { X }`, and `export { X as Y }` of it). The symbol is the one an import of that name from `m`
  lands on, renames followed, as any other use of an imported name is resolved (`targets` in
  `src/readers/built_in.rs`); a name from a package that was not read is recorded as such a use of an
  imported name is today. Session's call, from the idea review: the forms are named by meaning, not by
  whether the line's text spells the final name.
- **REX-2** The use is held by the re-exporting file as a whole: in an answer it is the file's line-0
  place, `the whole file` in text, as code outside every symbol is (owner, from LATER-1). It is held by
  neither the re-exported name nor the file's `*`, so it adds no use to the index's own exports or to
  what depends on its `*` (anti-goals). A file with several re-export statements of the same symbol is
  listed once.
- **REX-3** `export * from 'm'` and `export * as ns from 'm'` add no use (owner).
- **REX-4** The use is added to the reader's facts only (`file()` in `src/readers/built_in.rs`), not to
  the reading the dead-code findings, `uses` and pages read (`Read::refers`, `exporting()` in
  `src/imports.rs`), so none of those change (session's call, from the idea review).

### `--direct`

- **OUT-1** An answer asked for with `--direct` no longer states LATER-2's line under its `Direct uses:`
  heading. Its JSON key `notListed` stays, present only with `--direct`, and holds `[]` (owner). Without
  `--direct` there is still no `notListed` key.
- **OUT-2** Asking for `--direct` no longer makes an answer short of the whole truth: `Report::short`
  is true only for what IMP-5 of the first slice lists (a reading that missed something, an unmatched
  call end, a place that may be affected, a cut). So an empty `--direct` answer with none of those says
  "Nothing else depends on it." This holds for every reader's projects, not only the built-in reader's
  (owner, on the session's lean).

### Proof

- **PROOF-1** A built-in reader test shows, for each form of REX-1, a use of the re-exported symbol held
  by the re-exporting file; for each form of REX-3, no use; and for a file that re-exports the same
  symbol twice, one place.
- **PROOF-2** An `impact --direct` test on a symbol that one file re-exports by name, another by
  `export *`, and a third imports and uses, lists the first file as `the whole file`, the third at its
  symbol, and not the second. The same question without `--direct` lists no more files than that plus
  what depends on the third's symbol: neither the `*` file nor the index's other exports' users.
- **PROOF-3** PROOF-7 of the impact spec changes to match OUT-1 and OUT-2: the text of a `--direct`
  answer has no LATER-2 line; its JSON has `notListed: []`; a `--direct` answer with no direct uses and
  nothing else short says "Nothing else depends on it"; an answer without `--direct` has no `notListed`
  key. (The tests are `the_direct_uses_are_counted_say_what_they_leave_out_and_never_point_to_direct`
  in `src/impact_command/text/tests.rs` and
  `says_the_direct_uses_were_asked_for_and_what_they_leave_out` in
  `src/impact_command/document/tests.rs`.)
- **PROOF-4** The existing dead-code, `uses` and package-linking tests pass unchanged (REX-4). Proof
  fixtures whose facts gain a re-export use (`tests/proof.rs`) are updated, each change being one
  line-0 use per re-exporting file.

## Alternatives considered

- **List the re-export's line, not the whole file.** Rejected for this item (owner): an answer's place
  for code outside every symbol is line 0 (`at()`), and a chain step does not carry the line a reference
  is made on (`How::Reference` in `src/impact.rs`). Keeping the line in `at()` would split a file into
  one entry per top-level use and change every reader's output; carrying the line on each step is the
  separate item `2026-12-12-impact-reference-line-on-step`.
- **Hold the use by the re-exported name in the index.** Rejected (session's call): the index declares
  no symbol for a name it passes on (`offered()` records it on the import), so this would add symbols
  to the reader's model, and every importer of the index's name would gain a chain through it.
- **Also record `export *` lines.** Rejected (owner): a rename never edits them, and holding a `*` use
  risks the over-count in the anti-goals. Keeping a `notListed: ["starReExports"]` note for them was
  also rejected (owner): `--direct` is for edits, and a `*` line needs none.
- **Make the change in `src/imports.rs`** (count a re-export as a use in the reading). Rejected
  (session's call): it would shift `uses` and dead-code findings, which read that reading.
- **Lift OUT-2 only for the built-in reader's projects.** Rejected (owner, on the session's lean): it
  would keep `notListed` alive per reader, and LATER-2's note only ever described TypeScript syntax.

## Risks

- **An external reader's re-exports are still missed, and `--direct` now says "Nothing else depends on
  it" there.** The Python reader's spec (`docs/specs/2026-12-06-yak-graph-python-reader-design.md`)
  says nothing either way about a name imported into an `__init__.py` and passed on. Accepted (owner):
  that is a gap of that reader's facts, the same for every `impact` answer, not one `--direct` adds.
- **A renamed export reached through `export *` alone.** A rename does not edit the `*` line, and each
  importer through it is already listed (linking follows `export *`), so nothing a rename needs is
  missed. Handled by PROOF-2.
- **The agent edits the wrong line in a large index file**, because it is told only the file. Accepted
  for this item: the agent searches the file for the export's name; the line comes with
  `2026-12-12-impact-reference-line-on-step`.
- **A full (non-`--direct`) answer grows.** Each re-exporting file of the symbol becomes one more
  affected place. Accepted: the index does need the edit; REX-2 keeps it to one leaf place per file,
  and PROOF-2 shows nothing more is pulled in.
- **An unresolved re-export.** A re-export from a module the reader cannot resolve is recorded as any
  unresolved use of an imported name is today (FACT-3), so it counts against the reading exactly as an
  unresolved import already does. Handled by REX-1's reuse of `targets`.

## Left to the builder

- How the file-level holder is passed to `References::add` (an optional holder, or the file's place),
  as long as REX-2's observable result holds.
- How the reader collects the named re-export statements from the parse (from the import's `exported`
  names `offered()` already records, or from the statements directly).
- The names of new tests and fixtures.

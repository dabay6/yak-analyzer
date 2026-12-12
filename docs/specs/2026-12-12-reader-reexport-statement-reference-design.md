# Record a TypeScript re-export statement as a use of what it re-exports

**Status:** draft.

**Work item:** `2026-12-12-reader-reexport-statement-reference`. It answers no issue. It was split out
of `2026-12-05-impact-cut-by-closeness`, whose spec's amendment "The re-export statement moves to its
own work item" names it (LATER-1).

**Amends:** `docs/specs/2026-12-11-impact-cut-by-closeness-design.md` (**the impact spec** below), its
amendment of 2026-12-11: LATER-1 (the reader now records a re-export statement, in the forms REX-1
names, and not those of REX-3), LATER-2 (`--direct` no longer says it leaves re-exports out, and is no longer short of the whole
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
  `impact` answer lists the places that hold uses. A place is the symbol that holds the use, at its
  declaration's line, or, for a use with no holder, the whole file at line 0, which the text prints as
  `the whole file` (`at()` in `src/impact.rs`, `grouped()` in `src/impact_command/text.rs`). The
  built-in reader gives its top-level code a holder, the file's `*` (a symbol declared at line 1).
- **The built-in reader** is the TypeScript and JavaScript reader compiled into the analyzer
  (`src/readers/built_in.rs`); other languages are read by external readers (`src/readers/external.rs`).
- **The reading** is what the analyzer makes of a project's scripts before any facts are built: each
  file's parse (`Read` in `src/imports.rs`), its imports' resolutions, and from them **the uses list**
  (`src/uses.rs`: which export of which file is used, and from where), which the dead-code findings and
  the `graph` document's `uses` key are made from. The built-in reader's facts (`file()`) are built from
  the reading; nothing in the reading is built from the facts.
- **The linker** (`src/linking/`) joins facts across projects and through rules after they are read: a
  package link, a dispatch link. It is a later stage than the reader's own resolution of an import.

Today the built-in reader records no use for a re-export statement in any of its three forms
(`file()` in `src/readers/built_in.rs` builds references only from reads in code and from exports' and
members' own dependencies). The reading notes each name a file passes on in its import's
`Name.exported` list (`src/imports.rs`: `visit_export_from_declaration` and `brings()` for
`export … from`, `offered()` for an imported binding exported again), and records no use for it. The
reader does follow re-exports when it resolves an import (`Landing` in `src/uses.rs`): a file that
imports `FOO` from the index is a use of `FOO` in `foo.ts`. So `--direct` lists every importer of `FOO`
but not the index file, whose `export { FOO } from './foo'` a rename must also edit. Until this work,
`--direct` says so (LATER-2's line, "Re-export statements (`export ... from`, `export * from`, an
import exported again) are not listed; an edit such as a rename may need them too.", and
`notListed: ["reExports"]`), and is counted short of the whole truth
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
- Dead-code findings and the uses list: they are computed from the reader's reading, not from the reference
  facts this work adds, and do not change. (Links built from reference facts do change, correctly:
  REX-5.)
- yakshaver's agent tool, which is to pass `--direct` for a rename and pass `notListed` on to the agent:
  that is yakshaver's own work, with no item yet.

**Anti-goals,** failures even if it technically works:

- An `export *` that makes every user of the index file affected, or a re-export use that makes the
  index's own exports and their importers affected: the over-count the impact spec's LATER-1 chose a
  whole-file holder to avoid.
- A dead-code finding or an entry of the uses list that changes because of this work.
- A JSON key removed or renamed (VERS-1).

## Requirements

### Reader

- **REX-1** The built-in reader records a use for each named re-export statement, of the symbol the
  name passes on: `export { X } from 'm'`, `export { X as Y } from 'm'`, `export type { T } from 'm'`,
  `export { default as X } from 'm'`, and an imported binding exported again (`import { X } from 'm';
  export { X }`, `export { X as Y }` of it, and `export default X` of it, all of which `offered()` in
  `src/imports.rs` records as passed on). The symbol is the one an import of that name from `m` lands
  on, as any other use of an imported name is resolved (`targets` in `src/readers/built_in.rs`): through
  any chain of re-exports, including renaming ones (`export { A as B } from`), to the file that
  declares it. So in a chain `c.ts: export { B } from './b'`, `b.ts: export { A as B } from './a'`, the
  line in `c.ts` is a use of `A` in `a.ts`, though its text never spells `A`; a rename of `A` lists
  `b.ts` and `c.ts`, and the agent finds the edit only `b.ts` needs (session's call, from the idea
  review). Through such a chain `targets` also gives the `*` of each file the name passes through
  (`b.ts`'s `*` above), as it does for any import of that name today; the re-export records those too,
  each held as REX-2 says, so it is resolved exactly as an import of the name would be (session's call,
  from the spec's critic review). The forms apply wherever the built-in reader reads a script's
  statements: plain scripts, and the scripts inside Vue components and MDX documents (`src/pages.rs`),
  except where `offered()` already does not pass a name on (a Vue component's `export default`, which
  stays the component's own export). An HTML page's scripts are not read for statements
  (`pages::html()`), so they are not covered.
- **REX-1a** A re-export adds a use only for a target `targets` gives that names a symbol of a file the
  reader read (its `full` is set, including the file's `*` that `targets` falls back to when the file
  neither declares nor passes on the name) or a package the project lists (its `package` is set). A
  Node built-in gives no target, so it adds no use. Any other target adds no use: a package the project does not list, a module outside the project (above its root,
  in another repository, through a link, or ignored), and a module not resolved at all. Such a line
  names no symbol the analyzer knows, so a rename it can see never edits it; and recording it would
  count as an unresolved name (`unresolved()` in `src/store_reading.rs`), making every answer about that
  project short under IMP-5 of the first slice, where today an import no code reads counts nothing
  (session's call, from the spec's second zoom-out and comprehension reviews).
- **REX-2** The use is held by the re-exporting file as a whole: the reference fact has no holder
  (`within: None`, which FACT-1 allows and `at()` in `src/impact.rs` turns into the file's line-0
  place, `the whole file` in text) (owner, from LATER-1). The built-in reader has never recorded a
  reference with no holder; its top-level code is held by the file's `*`. It is held by neither the
  re-exported name nor the file's `*`, so it adds no use to the index's own exports or to what depends
  on its `*` (anti-goals). A file with several re-export statements of the same symbol is listed once.
  A file that both re-exports an imported binding and reads it in its top-level code is listed twice,
  once at its `*` (the read, as today) and once as `the whole file` (the re-export): both are lines an
  edit may need, and merging them is not worth a special case (session's call). A re-export never
  records a use of a symbol of the re-exporting file itself (as a cycle of re-exports could give it):
  the reader's guard against a symbol using itself keys on the holder, which these uses lack, so such a
  target is dropped (session's call, from the spec's second critic review).
- **REX-2a** The reference fact's line is the line of the specifier, inside the `export` statement, that
  names the export (`X`, or `X as Y`): for `export { X } from 'm'` the line it is written on, and for
  `import { X } from 'm'; export { X }` its line in the `export` statement, never the import's. Either
  name's span gives it; they differ only when one specifier is split across lines, and then either is
  right (session's call). (A statement on one line has one line either way.) In a Vue component or an MDX document, the line is
  counted from the top of the whole file, as `src/pages.rs` already does for each export's line.
  An answer shows line 0 for it today (REX-2), but the fact keeps the true line so that
  `2026-12-12-impact-reference-line-on-step` can show it (session's call, from the spec's second
  zoom-out review). A file that re-exports the same symbol on two lines keeps both facts; the answer
  still lists the file once (REX-2).
- **REX-3** No use is added for a statement that passes on a whole module rather than a name:
  `export * from 'm'` (owner), `export * as ns from 'm'`, a namespace import exported again
  (`import * as ns from 'm'; export { ns }`), and a TypeScript `import X = require('m')` exported again
  (session's call, from the spec's zoom-out and critic reviews). Nor for the part of a named re-export
  whose name lands on a namespace further down a chain (`export { ns } from './b'`, where `b.ts` has
  `export * as ns from './a'`): a landing on a whole file (in `Landing`'s terms in `src/uses.rs`, a
  reached file with no single export) adds no use, while each landing on a single export, and the `*`
  of each file the name passes through on the way (REX-1), is still recorded. So a name that lands both
  on a whole file and on single exports records only the single exports and the pass-through `*`s.
  The rule is by what the name lands on, not only by the statement's syntax; how the builder tells the
  landings apart (from `Landing` before `targets` merges them, or otherwise) is theirs (session's call,
  from the spec's critic reviews). A rename never edits these
  lines, since an importer's `ns.FOO` is already its own use; and recording them would make the file a
  use of every export of `m` (anti-goals).
- **REX-4** The use is added to the reader's facts only (`file()` in `src/readers/built_in.rs`), not to
  the reading the dead-code findings and the uses list are computed from (`Read::refers`, `exporting()` in
  `src/imports.rs`, which `src/pages.rs` also uses to read the scripts inside Vue and MDX files),
  so none of those change (session's call, from the idea review). The reading may gain what REX-2a
  needs and does not keep today, the position of each passed-on name's specifier (`offered()` and
  `brings()` drop it), as long as nothing the uses list or the findings read changes.
- **REX-5** Links the linker builds from reference facts follow the new uses, as they follow any other
  reference: a re-export of a name from another project's package links the re-exporting file to that
  package's export (`src/linking/packages.rs`), which is correct: a rename in the other project must
  edit that file. A dispatch rule that names no send call treats every reference to a message type as a
  send (`src/linking/dispatch.rs`), so a file that re-exports a message type becomes a sender reaching
  that type's handlers, and a change to a handler lists it, which no edit of the handler needs. That is
  accepted rather than special-cased in the linker (see Risks), because the linker cannot tell a
  re-export use from another use with no holder that an external reader may report (session's call,
  from the spec's second zoom-out and comprehension reviews).

### `--direct`

- **OUT-1** An answer asked for with `--direct` no longer states LATER-2's line under its `Direct uses:`
  heading. Its JSON key `notListed` stays, present only with `--direct`, and holds `[]` (owner). Without
  `--direct` there is still no `notListed` key.
- **OUT-2** Asking for `--direct` no longer makes an answer short of the whole truth: `Report::short`
  is true only for what it checked before `--direct` was added: a reading that missed something or a
  call end that matched nothing (IMP-5 of the first slice), a place that may be affected (IMP-4), or a
  cut (IMP-6). So an empty `--direct` answer with none of those says
  "Nothing else depends on it." This holds for every reader's projects, not only the built-in reader's
  (owner, on the session's lean).

### Proof

- **PROOF-1** A built-in reader test shows, for each form of REX-1, a use of the re-exported symbol held
  by the re-exporting file; for each form of REX-3, no use; and for a file that re-exports the same
  symbol twice, one place. It also shows that no re-export use is held by the file's `*`, that each
  use's fact carries its specifier's line (REX-2a), counted from the top of the file in a Vue component
  and in an MDX document; that in the renaming chain of REX-1 the line in `c.ts` is a use of `A` in
  `a.ts` and of `b.ts`'s `*`, each with no holder; that a cycle of re-exports records no use of the
  re-exporting file's own symbols (REX-2);
  that a re-export from an unresolved module, an unlisted package or a Node built-in adds no use
  (REX-1a); that a named re-export landing on a namespace further down a chain adds no use (REX-3); and
  that a file that both re-exports an imported binding and reads it at top level has both facts, one
  held by its `*` and one with no holder (REX-2).
- **PROOF-2** An `impact --direct` test on a symbol that one file re-exports by name, another by
  `export *`, and a third imports and uses, lists the first file as `the whole file`, the third at its
  symbol, and not the second. The same question without `--direct` lists exactly those two places and
  whatever depends on the third file's symbol; it lists neither the file with `export *` nor any user
  of the re-exporting file's other exports.
- **PROOF-3** PROOF-7 of the impact spec changes to match OUT-1 and OUT-2: the text of a `--direct`
  answer has no LATER-2 line; its JSON has `notListed: []`; a `--direct` answer with no direct uses and
  nothing else short says "Nothing else depends on it"; an answer without `--direct` has no `notListed`
  key. (The tests are `the_direct_uses_are_counted_say_what_they_leave_out_and_never_point_to_direct`
  and `never_says_nothing_else_depends_on_a_place_for_the_direct_uses` in
  `src/impact_command/text/tests.rs`, and
  `says_the_direct_uses_were_asked_for_and_what_they_leave_out` in
  `src/impact_command/document/tests.rs`; each is renamed to say what it now shows, as the builder
  chooses.)
- **PROOF-4** The existing dead-code and uses-list tests pass unchanged (REX-4). Proof fixtures and
  linking tests whose facts gain a re-export use (`tests/proof.rs`, the linking tests) are updated, each
  change being a re-export use of REX-1 or a link of REX-5 that follows from one.
- **PROOF-5** A linking test shows a file that re-exports a name from another project's package linked
  to that package's export; and one shows, under a dispatch rule with no send call, a file that
  re-exports a message type linked as a sender to its handler, the accepted cost REX-5 names.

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
  (session's call): it would shift the uses list and dead-code findings, which read that reading.
- **Lift OUT-2 only for the built-in reader's projects.** Rejected (owner, on the session's lean): it
  would keep `notListed` alive per reader, and LATER-2's note only ever described TypeScript syntax.

## Risks

- **An external reader's re-exports are still missed, and `--direct` now says "Nothing else depends on
  it" there.** The Python reader's spec (`docs/specs/2026-12-06-yak-graph-python-reader-design.md`)
  says nothing either way about a name imported into an `__init__.py` and passed on. Accepted (owner):
  that is a gap of that reader's facts, the same for every `impact` answer, not one `--direct` adds.
- **A renamed export reached through `export *` alone.** A rename does not edit the `*` line, and each
  importer through it is already listed (the reader resolves an import through `export *`), so nothing a rename needs is
  missed. Handled by PROOF-2.
- **The agent edits the wrong line in a large index file**, because it is told only the file. Accepted
  for this item: the agent searches the file for the export's name; the line comes with
  `2026-12-12-impact-reference-line-on-step`.
- **A full (non-`--direct`) answer grows.** Each re-exporting file of the symbol becomes one more
  affected place. Accepted: the index does need the edit; REX-2 keeps it to one leaf place per file,
  and PROOF-2 shows nothing more is pulled in.
- **An unresolved re-export.** Today an import that no code reads counts nothing against the reading;
  recording its re-export as an unresolved use would make every answer about that project short.
  Handled by REX-1a: a re-export whose target names no read symbol and no listed package adds no use, so
  the count is as today.
  What is lost is nothing a rename needs: such a line could name no symbol the analyzer knows.
- **New links across projects.** A re-export of another project's package name now links the two
  (REX-5), so an answer about that package's export can reach a project it did not before. Accepted:
  the re-exporting file does need the edit; PROOF-5 shows the link.
- **A re-exported message type becomes a dispatch sender.** Under a dispatch rule with no send call
  (REX-5), a file that re-exports a message type is listed when one of its handlers changes, though no
  edit of the handler needs it. Accepted (session's call): dispatch rules describe a message bus, most
  often in C#; a TypeScript project with such a rule and a barrel re-exporting its message types is
  rare, and the cost is one extra `the whole file` place, never a missed one.

## Left to the builder

- How the reader records a reference with no holder: today `References::add` in
  `src/readers/built_in.rs` always sets one, and `holders()` gives the file's `*` to code outside every
  export, so it needs an optional holder or a second method, as long as REX-2's result holds.
- How the reader collects the named re-export statements, with their lines (REX-2a). An import's
  `Name.exported` list says which names are passed on but holds no position, so the line comes from the
  `export` statement's specifier; the whole-module forms of REX-3 are left out. In a Vue component or an
  MDX document, the specifier's line is moved to the whole file's numbering the way `src/pages.rs`
  moves each export's line today (`moved()`, `placed()` and the MDX path); how is the builder's.
- The names of new tests and fixtures.

# Duplication inside statements: repeated pieces of expressions and JSX

**Status:** draft.

**Work item:** `2026-11-25-duplication-templates-and-expressions`. It answers part of issue #50; the
rest of that issue, Vue template markup and CSS, is the work item
`2026-11-30-duplication-vue-templates-and-css`.

**Amends:** `docs/specs/2026-11-23-duplication-findings-design.md` (**the duplication spec** below):

- COPY-1's session's call that an object literal's properties are never looked at: they are, as
  pieces (PIECE-1).
- SAME-2 and TUNE-4: `duplicationIgnore` loosens runs of statements only (EXACT-1).
- SAME-4 and QUIET-1: how a group of pieces and a group of statements hide one another (NEST-1 to
  NEST-3).
- DUP-2, DUP-3, DUP-4 and SHOW-2: a group says which kind of run it is (TELL-1 to TELL-4).
- Its Risks entry "Statement-level copies miss duplication fallow's mid-line runs find", which this
  item answers in part.

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository (**the design spec** below), its FIND-9, as the duplication spec's OWED-1
asked it amended. This item departs from it further, and the amendment is owed (DEBT-1).

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-11-25-duplication-templates-and-expressions`).
Everything else not taken from the duplication spec is the **session's call**: the session that wrote
this spec decided it. For most of these the owner has not ruled. Where the owner was asked and chose
to go with the session's suggestion, the mark says "owner, deferring to the session's suggestion", and
the record holds the exchange.

## Intent

The analyzer reports duplication as groups of copies, where a copy is always a run of whole
statements (the duplication spec's COPY-1). The comparison with fallow that set the duplication
defaults (the duplication spec's YARD-1 to YARD-7) found refactor candidates that rule can't reach,
because the repeated code sits inside statements that differ. The owner judged a sample of 71 groups
from that comparison, written in its judged list (the duplication spec's YARD-3 and YARD-7, kept in
that item's report folder); among those judged refactor candidates that the analyzer missed:

- the same two fields of a zod schema, with the same descriptions, in two input schemas whose other
  fields differ (S4);
- a schema close to another: of its five fields, one (`label`) is the same in both, and the others
  differ in a description's wording or an `.optional()` (S10; owner: "while host is obviously
  different the rest of the schema is basically identical");
- a block of JSX markup (a file name, its tooltip and a meta line) in two React components, where the
  meta line is the same in both, and the name differs in its attributes' order and in its id's text
  (S61).

Exact pieces (EXACT-1) find all of S4, but only the parts of S10 and S61 that are the same: the
`label` field, and the meta line, each where it reaches the minimums. The owner accepts these
partial finds (SAMPLE-2): finding the whole of either would take near-miss matching or loosened
strings, and near-miss matching, if it is wanted, is a later item of its own.

Two groups the owner judged no candidate as fallow cut them still point the same way: input schemas
sharing one `item` field (and, in one, a `plan` field) with the same description (S1, S2), where the
owner added that "the item and plan are duplicates and could have been inherited".

Two more candidates the analyzer missed are not inside statements, so pieces don't reach them: a loop
repeated inside two functions whose other code differs (a loop is a statement), and two functions the
same but for a variable's name (which the `names` loosening of runs of statements may be needed
for; the cause is not yet known).
SAMPLE-2a writes down why the analyzer missed them; a change to runs of statements is a work item of its own.

And among those the owner judged no candidate: JSX boxes with the same shape but different icons,
titles and content, and table entries that open alike but hold different data.

From those verdicts, the rule underneath (owner, confirming the session's playback): a finding points
at the piece itself that would be written once if extracted (a field, a block of markup), not at the
statement around it; and where only the shape is shared and the content differs, it is no copy.

This item adds such pieces to what the analyzer finds. It reads no new language and no new file: the
pieces are inside the TypeScript, JavaScript and JSX the analyzer already parses. Repeated Vue template
markup and CSS, the other half of issue #50, need new parsers and are a work item of their own
(owner: two items, this one first).

Terms:

- **Run**, **copy**, **group**, **token**, **name**, **statement list**, **test callee**, **the
  base**, **the swap**, **fallow**, **the judged list** and **the report folder** are as the
  duplication spec defines or uses them.
- **An item list** is one of these lists of syntax, wherever it appears in code the duplication spec's
  COPY-4 lets the analyzer look at:
  - an object literal's properties (spread properties, getters, setters and methods among them);
  - a JSX element's or fragment's children (elements, expression containers and texts; a JSX text
    that holds only white space is not a child, as in the duplication spec's SAME-1). An expression
    container that holds only a comment, `{/* … */}`, is a child as the reading writes it today, so
    such a comment can split a run of children. Session's call: leaving it out would change the form
    of every statement holding one, and with it the fingerprints of groups of statements found today.
    A child element is the whole element, its attributes and children included.

  These two are the lists the owner's verdicts call for (session's call: the zod fields are
  properties, the JSX block is children). Arrays' elements, calls' arguments and JSX attributes are
  not item lists (Non-goals).
- **A piece** is one item of an item list. **A run of pieces** is one or more pieces next to each
  other in one item list. Where this spec says **a run of statements**, it means a run as the
  duplication spec defines it.
- **The kind** of a run is which list it comes from: `statements`, `properties` or `children`.
- **The owner's sample** is the 71 groups of the duplication comparison the owner judged, each named
  by its number in the judged list (S1 to S71).

## Goals, non-goals and anti-goals

**Goals:**

- A group of copies of a run of pieces is found and reported as a `duplication` finding, as a group of
  statements is (owner).
- Pieces are the same only when their content is: strings, JSX text, names and numbers compared
  exactly, whatever `duplicationIgnore` says (owner deferring to the session's suggestion).
- Groups of statements found today are found as they are, with the same fingerprints and numbers of
  copies, so every accepted group stays accepted (session's call, from the owner's verdicts: the
  statement-level groups the owner agreed with keep being found).
- The owner's sample run again shows S4 found, the same parts of S10 and S61 found, and the
  non-candidates still unreported, and every new group on the comparison's roots is judged
  (SAMPLE-1 to SAMPLE-5).

**Non-goals:**

- Near-miss matching: a copy that differs by a changed, added or removed piece. The duplication
  spec's non-goal stands. A schema identical apart from one field is reported through the runs of
  identical pieces on either side of that field, where a run is big enough (owner: partial finds of
  S10 and S61 are accepted, and near-miss matching, if wanted, is a later item of its own).
- A piece that is not an item of an item list: an array's elements, a call's or `new` expression's
  arguments, a JSX element's attributes on their own, an operand, a condition, a chain of calls
  standing alone, a template literal's contents, a type's members, an enum's members, a
  destructuring pattern's properties, function parameters. A zod chain is reached as the value of
  the property it is in. Session's call: the owner's verdicts need no other list, and every further
  kind of list adds groups nobody judged and fingerprints that are hard to change after the swap. A
  later item can add a list where SAMPLE-3's judgments show a need.
- Vue templates, HTML, CSS, SCSS, Less and Tailwind class lists: the work item
  `2026-11-30-duplication-vue-templates-and-css` (owner). Angular templates: the work item
  `2026-11-26-angular-support` (owner).
- New keys. The minimums, the copies and the accepted list are the duplication spec's, and apply to
  pieces as to statements (session's call).
- Speed. What this item adds is measured (SAMPLE-4), with no bar, as the duplication spec's YARD-6.

**Anti-goals,** failures even if it technically works:

- A group of statements found today that this item changes, hides, or gives another fingerprint, so
  accepted groups and recorded reasons stop matching.
- A group of pieces whose copies differ in a string, a JSX text, a name or a number.
- A finding that carries the copied code (the duplication spec's anti-goal).
- A run of pieces that crosses from one item list into another, or from a piece into a statement
  around it.
- Any change to the other six kinds' findings, their fingerprints, or what `graph` prints.

## Requirements

### What a piece is

- **PIECE-1** Runs of pieces are looked for in every item list (Terms) at every depth, in the files
  and code where the duplication spec's COPY-4 looks for runs of statements, at the base as on the
  branch. An item list inside a statement is looked at whether or not the statement joins a run of
  statements. This replaces COPY-1's session's call that an object literal's properties are not
  looked at: with EXACT-1, only identical data matches, and the owner's verdicts called identical
  maps candidates and differing table entries not (session's call).
- **PIECE-2** A run of pieces is one or more pieces, never a part of one: it starts at the start of
  a piece and ends at the end of a piece of the same item list. One piece alone can be a run, such as
  one field whose value is a long zod chain. Session's call.
- **PIECE-3** The duplication spec's COPY-2 and COPY-3 hold for pieces: nothing inside an import or
  `export … from` declaration is a piece, and nothing inside a call to a test callee is looked at for
  pieces: not its arguments, not the arguments of any call in its callee chain, and not anything
  inside them, at any depth. So in `it.each([{ a: 1 }, { a: 1 }])("x", fn)` the table's objects are
  not looked at. An item list elsewhere in a statement that holds a test callee's call is looked at,
  as COPY-3 says of statement lists, such as an object literal in a `beforeEach` hook's callback.
  A piece that holds a call to a test callee anywhere inside it never joins a run of pieces, as
  COPY-3 says of a statement. Session's call: a test's table is that test's data, and test bodies
  don't count (the duplication spec's COPY-3, owner).
- **PIECE-4** Pieces are read in the same parse as runs of statements (the duplication spec's
  COPY-5); the file is not parsed again, and `graph` prints none of it. Session's call.

### When two runs of pieces are the same

- **EXACT-1** Two runs of pieces are the same when they are of the same kind, have the same number of
  pieces, and each pair of pieces is the same as the duplication spec's SAME-1 says, with nothing
  loosened: each name the same name, each string, template piece and JSX text the same value, each
  number the same value. `duplicationIgnore` loosens runs of statements only; the duplication spec's
  SAME-2 and TUNE-4 are read that way. Owner, deferring to the session's suggestion: the verdicts on
  the shared zod fields hinged on identical descriptions, and the JSX boxes judged no candidate
  differed in their titles, which a loosened `strings` would have matched.
- **EXACT-2** Runs of different kinds are never the same: a run of properties, a run of JSX children
  and a run of statements are three kinds, and a copy is only ever the same as a run of its own kind.
  Session's call: a copy's fix depends on where it sits.
- **EXACT-3** The duplication spec's SAME-3 holds for pieces: two copies of one group never overlap.

### How big a run of pieces must be

- **BIG-1** A run of pieces has tokens and lines as the duplication spec's SIZE-1 counts them for a
  run of statements. Its tokens are those of its pieces, plus each comma between two pieces of the
  run; the comma after the run's last piece is not counted, whether it is a trailing comma (which a
  formatter may add or drop) or one followed by a piece outside the run. JSX children have no
  separator between them, so a run of children has only its children's tokens. Its lines are the lines,
  from its first piece's first line to its last piece's last line, that hold one of its tokens, so a
  blank or comment line doesn't count. A group's tokens and lines are the fewest of its copies. A run
  inside one line has one line.
- **BIG-2** A group of pieces is reported under the same minimums as a group of statements:
  `duplicationMinimum`, `duplicationMinimumLines` where declared, and `duplicationCopies` (the
  duplication spec's SIZE-2). Session's call: no verdict asks for another size, and SAMPLE-3 judges
  what these minimums let through.

### Which groups are reported

- **NEST-1** Groups of statements are found and chosen exactly as the duplication spec's SAME-3,
  SAME-4, SIZE-2 and QUIET-1 say, as though no piece existed. No group of pieces hides, lengthens or
  changes a group of statements. **The chosen groups of statements** are the groups of statements
  `audit` keeps today before acceptance: those SAME-3, SAME-4 and SIZE-2 leave, with their copies in
  unreported files then removed as the ignoring spec's DUPE-1 says
  (`docs/specs/2026-11-27-ignoring-files-design.md`), accepted ones included. Session's call, from the
  goal that accepted groups stay accepted.

  The groups of pieces are then chosen in this order, each step on what the step before left:
  1. each group of pieces is made as large as NEST-2's first sentence says, the groups of pieces
     below the minimums (BIG-2) are dropped, and one is dropped where NEST-2's second sentence hides
     it behind another group of pieces, as groups of statements are chosen before the removal of
     unreported files today;
  2. each group of pieces loses its copies in unreported files, and one left with fewer copies than
     `duplicationCopies` is dropped, as DUPE-1 says of a group of statements;
  3. a group of pieces is dropped where NEST-3 or NEST-2's second sentence hides it behind a chosen
     group of statements;
  4. among the groups of pieces left, one is dropped where NEST-2's second sentence hides it behind
     another of them, as DUPE-1 runs SAME-4 again after the removal;
  5. what is left is reported, but for the accepted ones, which still hid others in steps 3 and 4. A
     group of pieces is accepted, as DUPE-1 says of a group of statements, when an entry of
     `duplicationAccepted` names its fingerprint with its number of copies either before or after
     step 2 (the duplication spec's QUIET-1).

  Groups of pieces count wherever groups of statements do: an entry of `duplicationAccepted` that
  matches a group of pieces, before or after step 2, is not named by the duplication spec's QUIET-2
  notice, and a group of pieces that step 2 drops is counted as left out by the unreported files in
  the ignoring spec's COUNT-2 and COUNT-4 notices, as a group of statements is.
- **NEST-2** A group of pieces is taken only with its largest runs: no group's run of pieces can be
  made longer by a piece next to it in the same item list, on the same side in every copy, and still
  have the same copies. A group of pieces whose every copy lies inside a distinct copy of a chosen
  group of statements, or of another group of pieces left by step 3 of NEST-1, with at least as many
  copies, is hidden. So a duplicated statement doesn't also report the object literal inside it, and
  an accepted group keeps the groups inside it from being reported, as the duplication spec's QUIET-1
  says. Session's call, as SAME-4.
- **NEST-3** A group of pieces whose run is one piece, a function (a method, or a property or JSX
  child whose value is a function), is hidden where, in every copy, the function's whole body is a
  distinct copy of one chosen group of statements with at least as many copies: the group of
  statements already points at the place. So a duplicated method or callback is reported once, as the
  group of its body. Any other group of pieces that holds a copy of a chosen group of statements, such
  as a run of several properties among which is a duplicated method, is reported, and shares lines
  with the group of statements. Session's call: the group of pieces can't hide the group of
  statements (NEST-1); reporting both for a lone function would report every duplicated method
  twice; and hiding a longer run for one body inside it would lose the rest of the run.

### The finding

- **TELL-1** A group of pieces is a `duplication` finding as the duplication spec's DUP-1 says, with
  its locations as DUP-2 says. Its message names the kind and counts the pieces: "2 copies of a run of
  2 properties, 8 lines (46 tokens): `src/a.ts` lines 26–33, `src/b.ts` lines 19–26." A run of JSX
  children says "of a run of 3 JSX children". A run of one piece says "of one property" or "of one
  JSX child". A group of statements keeps today's message. No message quotes code. Session's call.
- **TELL-2** The property bag of DUP-3 gains `kind`, one of the three words of Terms, on every group,
  `statements` among them, and `length`, the number of statements or pieces in each copy of the run.
  `kind` is an open set: a later item (such as the Vue templates and CSS item) may add words. How
  yakshaver reads a word it doesn't know is owed there (DEBT-1). Like the rest of the bag, the names
  are a draft until the swap. Session's call.
- **TELL-3** A group of pieces is fingerprinted as the duplication spec's DUP-4 and DUP-5 say, under
  the scheme `yakAnalyzer/v1`, from **EXACT-1's form** of its run: the word of its kind (Terms),
  then each piece written in the duplication spec's exact form (its FRESH-1: SAME-1's form with
  nothing loosened). The kind's word is written so that no form of a run of statements, and no form
  of another kind, can begin the same way, and so a group of pieces never shares a fingerprint with a
  group of statements or a group of another kind; a fixture checks a run of statements and a run of
  pieces of the same code give two fingerprints. A group of statements keeps today's fingerprint: its form is
  not changed to hold its kind. How the word and the pieces are written into the digest is the
  builder's (Left to the builder). Session's call.
- **TELL-4** `yak-analyzer duplication` lists groups of pieces with the others, sorted as the
  duplication spec's SHOW-2 says, each with `kind` and `length` (TELL-2). Its `settings` don't change.
- **TELL-5** The duplication spec's FRESH-1 to FRESH-4 hold for groups of pieces, with EXACT-1's form
  as both the fingerprint's form and the exact form, and with the base's groups of pieces as NEST-1's
  steps 1 to 4 leave them, accepted ones included, where FRESH-1 names the base's groups as SAME-3,
  SAME-4 and SIZE-2 leave them. Session's call: since both trees are read by the
  same binary, a group of pieces that both the base and the branch hold is `unchanged`, so taking this
  version holds no branch for pieces it didn't touch.
- **TELL-6** The interface version stays 1: a property is added to the property bag, groups of a new
  kind are added under the existing rule, and nothing that existed changes (design IF-6). In
  `CONTRIBUTING.md`, the paragraph on the interface version that lists the `duplication` property
  bag's names adds `kind` and `length`, and says that a copy can be a run of statements or a run of
  pieces and that `duplicationIgnore` loosens runs of statements only; the description of the
  `yak-analyzer duplication` command under "The commands" says its groups carry their kind. The
  module comments of `src/forms.rs` and `src/duplication.rs`, which say what the reading keeps and
  what a copy is, say the same. `scripts/contributing.test.mjs` changes to match.

### Fixtures

- **TRY-1** Each requirement above has a made-up project in `tests/` with its expected output written
  in the test (CONTRIBUTING.md, "Fixtures"). These are at least:
  - a run of properties and a run of JSX children, each found; one property with a long value as a
    run of one; repeated arrays' elements, calls' arguments and JSX attribute sets alone, not found;
  - two input schemas sharing two fields with the same descriptions and differing in the others,
    found; the same with one description changed, not found, also with `duplicationIgnore` listing
    `strings`, `names` and `numbers`;
  - two objects identical apart from one property in the middle, giving the runs on either side where
    each reaches the minimums, and nothing where neither does;
  - JSX blocks of the same shape with different texts, not found; the same blocks re-indented and
    rewrapped, found as one group with one fingerprint;
  - a duplicated statement holding a duplicated object literal, giving only the statement's group;
    an accepted group hiding a group of pieces inside it; a duplicated method whose body is a group of
    statements, giving only the body's group; a group of pieces with one copy holding such a body,
    giving both (NEST-1 to NEST-3);
  - a project with groups of statements only, whose groups, fingerprints and messages are the same
    as before this item, apart from the bag's new `kind` and `length`;
  - a test file whose test callee's arguments repeat, not found, and a hook's object literal that
    repeats, found;
  - an import's specifiers, not found; data, generated and `.d.ts` files, not found;
  - each case of FRESH-1 for a group of pieces: a copy pasted, a copy edited, a copy removed;
  - a group of pieces with a copy in an unreported file, losing it, and dropped when too few copies
    are left; an accepted entry naming its count before the removal (the ignoring spec's DUPE-1);
  - JSX children split by a comment-only expression container; an object holding a test callee's
    call, kept out of runs;
  - the same project with CRLF and with LF line endings, giving the same fingerprints;
  - the command listing groups of both kinds.
- **TRY-2** No fixture copies code from fallow or from the repositories of the duplication
  comparison (CONTRIBUTING.md).

### The sample run again

- **SAMPLE-1** The analyzer is run again on the duplication comparison's pinned commits and roots,
  with the defaults that comparison chose and no accepted groups, as the duplication spec's YARD-1
  runs it, before and after this item's change. The commits, roots, hand-off files and chosen
  defaults are in that comparison's judged list and its working files, in the report folder of the
  work item `2026-11-23-duplication-findings` (`<git common dir>/yak-reports/2026-11-23-duplication-findings/cmp/`,
  where `<git common dir>` is what `git rev-parse --git-common-dir` prints).
- **SAMPLE-2** Of the owner's sample, these are found after the change, each by a group sharing lines
  with the sample group's copies as the duplication spec's YARD-2 matches them: S4 (the shared zod
  fields). S10 and S61 are found only in their parts that are the same (Intent), where those reach
  the minimums, and the owner accepts that; the judged list says, for each, what was found and what
  was not. S1 and S2 (one or two shared fields) are neither required nor ruled out: what the change
  finds there is judged in SAMPLE-3, and shows whether pieces need a lower minimum, which would be a
  later item (owner). Where S4 is not found, it is written in the judged list with why, and the owner
  decides: a fix in this item within EXACT-1, with a failing fixture of its shape first, or left as it
  is with the owner's reason (the duplication spec's YARD-5). Session's call for the list: the sample's candidates of script code that sit inside
  statements.
- **SAMPLE-2a** S9 (two functions the same but for a variable's name) and S41 (a loop inside
  differing code) are runs of statements, which this item doesn't change. The judged list says why
  the analyzer misses each (a minimum, `names` not loosened by the chosen defaults, or another
  cause), from a run of the analyzer with `names` loosened as the duplication spec's YARD-4 tried it. A change to how runs of
  statements are found is not made here: where the owner wants one, it is a work item of its own.
  Writing down why is all this item owes them. Session's call.
- **SAMPLE-3** Every group the change adds on those roots is judged as
  the duplication spec's YARD-3 judges: a refactor candidate or not, with a reason. The owner judges a
  sample of at least ten per root, or all where there are fewer. A shape of group the owner judges no
  candidate is handled as SAMPLE-2 handles a candidate not found. Among the owner's sample's
  fallow-only groups judged no candidate, those of script code (S26, S46, S62 and S63 among them)
  are not reported today; a group of pieces the change finds sharing lines with one of them is a
  fault unless the owner, judging it, calls it a candidate. A no-candidate group the analyzer reports
  today as a group of statements (such as S14) stays as it is (NEST-1). The
  groups of statements before and after are compared: one removed or changed (its fingerprint, copies
  or size) is a fault, since NEST-1 allows none.
- **SAMPLE-4** The time and memory `audit --base` takes on the root with the most files is measured
  before and after the change, as the duplication spec's YARD-6 measures it, with the number of groups
  found before any is chosen, of statements and of pieces, since choosing compares groups in pairs. No
  bar is set.
- **SAMPLE-5** The judged list of this item, in its report folder, holds the commits, the settings,
  the counts before and after per root, each judgment, the owner's sample, SAMPLE-2's outcome for each
  group, SAMPLE-4's measurements and each fix with its fixture. The owner reads it before the item
  closes.

### Owed to yakshaver

- **DEBT-1** These go to yakshaver through the work item
  `2026-11-18-analyzer-design-spec-stage-2-amendments`, or its successor if it has closed, and not in
  this repository:
  - an amendment to design FIND-9 beyond the duplication spec's OWED-1: a copy can be a run of
    pieces of an item list, compared with nothing loosened (PIECE-1, EXACT-1);
  - for the engine: a `duplication` result can now be a group of pieces, and `properties.duplication`
    gains `kind` and `length` (TELL-2); `kind` is an open set of words, and a reader that meets a
    word it doesn't know treats the group as any other duplication group.

  The item closes only once each is filed there, or written in the judged list as still owed.
  Session's call, as the duplication spec's OWED-1.

## Alternatives considered

- **Near-miss matching,** so a schema differing in one field is one group. It is a different
  algorithm the duplication spec ruled out, and the runs on either side catch most such schemas.
  Rejected (owner, taking the session's recommendation; a later item of its own if it turns out to be
  wanted). Its cost: a differing field in the middle can
  leave both runs under the minimums, and report nothing.
- **Letting `duplicationIgnore` loosen pieces too.** One rule for sameness, but with `strings`
  loosened, the default the pack is expected to declare, the zod fields with different descriptions
  and the JSX boxes with different titles would be copies, against the owner's verdicts. Rejected
  (owner, deferring to the session's suggestion).
- **Token runs that start and end anywhere, as fallow's.** They find every mid-line repeat, but cut
  through pieces as they cut through statements, which the owner rejected for the duplication spec.
  A run of pieces keeps the whole-syntax rule one level down. Rejected (session's call).
- **The largest group across both levels, a group of pieces hiding the group of statements inside
  it.** It reports one group where NEST-3 reports two, but changes groups found today, and so
  accepted groups and reasons. Rejected (session's call).
- **Minimums of their own for pieces, as new keys.** Pieces may well need a lower minimum, but no
  verdict says so, and a key added is a key the pack must set and yakshaver must pass. Rejected until
  SAMPLE-3 shows a need (owner, taking the session's recommendation).
- **Any sub-expression as a piece** (an operand, a condition, a chain of calls). It finds more, but
  every expression would be a candidate, and the noise is unjudged. Rejected for the two item lists
  (session's call).
- **Arrays' elements, calls' arguments and JSX attributes as item lists too.** They would find
  repeated argument lists and attribute sets, but no verdict of the owner's asks for them, each adds
  unjudged groups, and their fingerprints are hard to change after the swap. Rejected for now; a later
  item can add one SAMPLE-3 shows a need for (session's call).
- **One item with Vue templates and CSS.** The two halves differ in cost: this one reads nothing new.
  Split (owner).

## Risks

- **Pieces bring groups nobody would refactor,** such as repeated option objects or JSX wrappers. EXACT-1 keeps differing content apart, the minimums apply, NEST-2 hides pieces
  inside reported groups, and SAMPLE-3 judges every group the change adds; a shape judged no candidate
  is fixed or written down before the item closes.
- **A group found today changes,** voiding accepted groups and recorded reasons. NEST-1 and TELL-3
  keep groups of statements as they are, and a fixture and SAMPLE-3 compare them before and after.
- **Two groups for one place** (NEST-3): a run of several pieces holding a duplicated function body,
  reported beside the group of that body. SAMPLE-3 counts how often it happens; if it is common, a
  further amendment decides.
- **A piece holding a test is kept out of runs,** where a piece holding a test callee's call is kept out of runs
  (PIECE-3): an object with a test inside it is not found. Test bodies don't count by the owner's
  rule, so this is the rule working, and SAMPLE-3 would show a candidate it costs.
- **More work and memory at each audit,** since every item list at every depth is kept on both
  trees. Reading stays inside the one parse (PIECE-4), and SAMPLE-4 measures the cost; a cost found
  too high goes to a work item of its own on speed, not this one.
- **The new groups appear at once on every project that takes this version.** A branch is not held
  by them, since the base holds them too (TELL-5), but `audit` with no base and the command list them.
  The release notes of the version say so; a person accepts a group as the duplication spec's QUIET-1
  says.
- **The fingerprint's form for pieces is hard to change after the swap,** as the duplication spec's
  DUP-4 warns; it is a draft until then, and SAMPLE-1 exercises it first.
- **Work owed outside this repository is forgotten.** DEBT-1 makes the item's close wait for it.

## Left to the builder

- How item lists are kept in the reading and fed to the grouping, within PIECE-4; whether the
  grouping of statements is extended or a second pass of the same algorithm runs. The reading's
  lists and items (`List` and `Item` in `src/forms.rs`) and the grouping's text (`Text` in
  `src/duplication.rs`) may serve pieces as they serve statements, so long as groups of pieces stay
  out of the choice of groups of statements (`widest` and `outermost`), as NEST-1 requires. NEST-2's
  and NEST-3's containment tests are SAME-4's, which `outermost` makes today, but applied in NEST-1's
  order and against the chosen groups only, where `outermost` today tests against every group found.
- The form of a run of pieces written into the fingerprint's digest, within TELL-3.
- The exact wording of messages, within TELL-1.
- The order of keys in the command's JSON and the property bag.
- Which made-up shapes the fixtures use, within TRY-1 and TRY-2.

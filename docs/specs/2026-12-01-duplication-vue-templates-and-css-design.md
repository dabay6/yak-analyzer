# Duplication in Vue template markup and CSS

**Status:** draft.

**Work item:** `2026-11-30-duplication-vue-templates-and-css`. It answers the rest of issue #50, whose
first part, expressions inside statements and JSX, was the work item
`2026-11-25-duplication-templates-and-expressions`.

**Amends:**

- `docs/specs/2026-11-23-duplication-findings-design.md` (**the duplication spec** below): COPY-4,
  under which a Vue component's template and style blocks hold no copy (READ-1 to READ-4); SAME-1 and
  SAME-2, for what makes two runs of markup or rules the same (MARK-1 to MARK-5, RULE-1 to RULE-5);
  SIZE-1, for how markup and CSS are counted (BIG-1, BIG-2); and its Risks entry "Statement-level
  copies miss duplication fallow's mid-line runs find", which this item answers for markup and CSS.
- `docs/specs/2026-11-29-duplication-inside-statements-design.md` (**the pieces spec** below): its
  Terms, which name the three kinds of run, and TELL-2, whose open set of kinds gains two words
  (TELL-1).
- `docs/specs/2026-11-11-reading-a-project-design.md` (**the reading spec** below): LIST-6, whose
  file kinds gain one for stylesheets, and under which CSS, as a file of the kind "other", is never
  read (READ-1); RES-3, under which a path that leads to a file of the kind "other" resolves to it
  and nothing is followed from it, which holds for the kind `style` too (READ-1); and PARSE-2 and
  PARSE-3, for template and style blocks and stylesheets (READ-3, READ-4).

**Builds from:** the analyzer's design spec, `docs/specs/2026-11-10-in-house-code-analyzer-design.md`
in the yakshaver repository (**the design spec** below): FIND-9 (duplication), FIND-10 (data and
generated files) and IF-6 (what raises the interface version). This item departs from FIND-9 as the
duplication spec and the pieces spec left it, and from AN-3, which the reading spec cites for never
reading CSS; the amendments are owed (DEBT-1).

How to read the marks: **owner** marks what the owner decided in this item's brainstorm, which is on
the work item's record (`yak work brainstorm-show --item 2026-11-30-duplication-vue-templates-and-css`).
Everything else not taken from an earlier spec is the **session's call**: the session that wrote this
spec decided it, and the owner has not ruled on it.

## Intent

The analyzer finds duplication only in code it parses as TypeScript or JavaScript: runs of statements
(the duplication spec) and runs of pieces of object literals and JSX (the pieces spec). A Vue
component's `<template>` and `<style>` blocks, and `.css` files, hold no copy for it (the duplication
spec's COPY-4; a `.css` file is a file of the kind `other`, never read). fallow reads them, and the
comparison that set the duplication defaults found refactor candidates there that the analyzer
misses. The owner judged a sample of 71 groups from that comparison (**the owner's sample**, each
group named S1 to S71, in the judged list of the work item `2026-11-23-duplication-findings`); among
the candidates fallow alone found:

- **S21:** two Vue views repeat the markup of a section with a title and a count: a `<section>`
  repeated with `v-for` and keyed with `:key`, holding a heading with the section's title and its
  formatted count, and after the heading a paragraph whose `v-if` differs. Every `class` and
  `data-test` value differs between the two, each view prefixing them with its own name; the element
  names, the directives and the `{{ }}` content are the same (owner: "definitely refactor candidate";
  the owner looked at the `<section>` through the end of its heading).
- **S29:** two rules, one for a note and one for the icon inside it, copied word for word into the
  `<style>` blocks of two Vue components.
- **S66:** two rules for a search box repeated in one `.css` file, differing only in where their
  lines break.

And among those the owner judged no candidate:

- **S22:** two views using the same shared components, each with its own labels, sizes and bindings.
- **S69:** two button rules that share some declarations but differ in height, padding and hover.

Looking for S21's styles in the same project found its CSS twin (**S21's CSS twin** below): the four
rules for each view's section, its title, its count and its note, the same declarations in both
views under selectors with each view's prefix. The owner called that a copy too: "at that point the selectors can be combined,
like `h1, h2, h3 { display: flex; }`, instead of three classes that do exactly the same thing".

The owner plans to replace fallow with the analyzer in yakshaver (**the swap**), and this item is the
last analyzer gap the owner counts as needed before it: the Vue code of one of the comparison's
projects is where fallow still finds what the analyzer doesn't. The owner wants none of fallow's
Vue and CSS candidates lost.

The rule underneath, from the owner's verdicts: in markup, the structure, the bindings and the text
make a copy, and the names a view gives its classes, ids and test hooks don't; in CSS, the
declarations make a copy, and the selectors don't, since rules with the same declarations can be
merged under one selector list.

Terms:

- **Run**, **copy**, **group**, **token**, **test callee**, **the base**, **the judged list** and
  **the report folder** are as the duplication spec defines or uses them. **fallow** is the outside
  analyzer yakshaver runs today, whose duplication findings the comparison matched against the
  analyzer's. **The idea review** is the review of this item's idea by three fresh readers during its
  brainstorm, whose findings are on the work item's record. **An item list**, **a
  piece**, **a run of pieces** and **the kind** of a run are as the pieces spec defines them, and this
  spec adds two item lists (below).
- **A template** is a Vue component's top-level `<template>` block with no `lang` attribute or
  `lang="html"`. **A style block** is a Vue component's top-level `<style>` block with no `lang`
  attribute or `lang="css"`, whatever its other attributes (`scoped`, `module`). **A stylesheet** is a
  file whose name ends in `.css`. **Plain CSS** is the text of a style block or a stylesheet.
- **A markup list** is one of these lists in a template:
  - the template's top-level nodes;
  - for each element in a template, at every depth, its start tag followed by its child nodes.

  A node is an element (its start tag, its children and its end tag, as one whole), a text, or an
  interpolation (`{{ … }}`). A comment is no node. A text that holds only white space is no node.
  `<template>` elements inside a template (`<template v-if>`, `<template #slot>`) are elements.
  The end tag is no item of the element's own list: it is part of the element where the element is
  an item of its parent's list. So a run that takes an element's whole list (its start tag and every
  child) lies inside the element as an item of its parent's list, which BIG-4 then reports in its
  place where both are groups. Session's call: the start tag as the first item lets a run take an
  element's opening and its first children, which S21 needs, since its paragraph after the heading
  differs.
- **A grouping at-rule** is an `@media`, `@supports`, `@container`, `@layer`, `@scope` or
  `@starting-style` rule with a block: the at-rules whose block holds style rules.
- **A rule list** is one of these lists in plain CSS:
  - the top-level rules of a style block or a stylesheet;
  - the rules inside one grouping at-rule's block, at every depth.

  An item of a rule list is **a rule**: a style rule (a selector list and its block) or an at-rule
  (`@media (…) { … }`, `@font-face { … }`, `@keyframes fade { … }`, `@import …;`), each whole. An
  at-rule has an **at-keyword** (`@media`, `@keyframes`), a **prelude** (the text between the
  at-keyword and its block or `;`, such as `(max-width: 600px)` or `fade`), and a block or none. Only
  a grouping at-rule's block is a rule list; the block of any other at-rule, `@keyframes` among them,
  is compared whole (RULE-4) and no run is looked for in it. An `@import`, `@charset` or `@namespace`
  rule never joins a run, as the duplication spec's COPY-2 keeps imports out: a run stops before it
  and starts after it. Session's call.
- **A run of markup** is one or more items next to each other in one markup list; **a run of rules**
  is one or more rules next to each other in one rule list. Both are runs of pieces, of the kinds
  `markup` and `rules` (TELL-1).
- **The context** of a rule is the chain of grouping at-rules whose blocks hold it, from the
  outermost: each one's at-keyword and prelude, such as `@media (max-width: 600px)`.
- **A free attribute** is a static attribute named `class` or `id`, or whose name begins with
  `data-` (owner). A static attribute is one written as `name="value"`, `name='value'`, `name=value`
  or `name` alone, not a Vue directive.
- **A directive** is an attribute Vue binds: `v-…`, `:…` (`v-bind`), `@…` (`v-on`) or `#…`
  (`v-slot`). Its **expression** is its value's text.
- **Collapsed** text is text with each run of white space replaced by one space, and with the white
  space at its two ends removed.

## Goals, non-goals and anti-goals

**Goals:**

- A group of copies of a run of markup in Vue templates, or of a run of rules in plain CSS, is found
  and reported as a `duplication` finding, as a group of statements is (owner).
- In markup, element names, directives, text and interpolations are compared exactly, and the values
  of free attributes may differ (owner). In CSS, declarations are compared exactly and selectors may
  differ (owner).
- A template or style block the analyzer can't read drops out of duplication with a notice; the run
  goes on, and the component's other findings stay (owner).
- Groups found today are found as they are, with the same fingerprints and numbers of copies, so
  every accepted group stays accepted (session's call, as the pieces spec's goal).
- The owner's sample run again shows S21, S29, S66 and S21's CSS twin found, and S22 and S69 still
  unreported (owner); every new group on the comparison's roots is judged (SAMPLE-1 to SAMPLE-5).

**Non-goals:**

- SCSS, Less, Sass, Stylus and PostCSS syntax: `.scss`, `.less`, `.sass` and `.styl` files are not
  read, and a style block in such a language is named in a notice (READ-3). The survey of the owner's
  repositories found them only in projects not worked on now. A later item (owner).
- Templates in a language other than HTML, such as Pug (READ-3). Session's call.
- Angular templates and plain HTML pages: the work item `2026-11-26-angular-support` (owner). An HTML
  page stays a page, read only for its imports.
- Near-miss matching: a copy that differs by an added, removed or changed item. The duplication
  spec's non-goal stands (owner, in the pieces spec's brainstorm).
- Making any other static attribute free, such as `name`, `for`, `ref`, `aria-controls`, `type`,
  `href` or `placeholder`. A later item can widen the list (owner).
- Matching markup with JSX children, or plain CSS with CSS in a script (`css` tagged templates, style
  objects). Session's call: each kind's fix sits in its own language.
- Runs inside a style rule's block with native CSS nesting: a style rule's nested rules are part of
  that rule (RULE-3). Session's call.
- New keys. The minimums, the copies and the accepted list apply to markup and rules as they are
  (session's call, BIG-2).
- Speed. What this item adds is measured (SAMPLE-4) with no bar, as the duplication spec's YARD-6.

**Anti-goals,** failures even if it technically works:

- A group found today that this item changes, hides, or gives another fingerprint.
- A template, style block or stylesheet that can't be read stopping the run, or losing any finding
  other than its own duplication.
- A group of markup whose copies differ in an element name, a non-free attribute or its value, a
  directive or its expression, a text, or an interpolation.
- A group of rules whose copies differ in a declaration, the order of declarations, an at-rule's
  prelude, or a rule's context.
- A finding that carries the copied markup or CSS (the duplication spec's anti-goal).
- Reading something that is not read now in a way that changes what `graph` prints about imports,
  entries, reached files or uses; the one change `graph` shows is a stylesheet's kind (READ-1).

## Requirements

### What is read

- **READ-1** A file whose name ends in `.css` is a file of a new kind, `style`, where it was `other`
  (the reading spec's LIST-6). A stylesheet is read for duplication only. Everything else about it
  stays as it is for a file of the kind `other` today: none of its text is read for imports, exports
  or uses (its `@import` rules lead nowhere); a path that leads to it resolves to it and nothing is
  followed from it, as the reading spec's RES-3 says of a file of the kind "other", which this item
  amends to name the kind `style` too; it is reached, and listed in `graph`'s `reachable`, wherever
  it is today, as any file an import leads to is; and no dead-code finding is reported in it, as
  none is today (the dead-code spec's KIND-1, `docs/specs/2026-11-13-dead-code-findings-design.md`,
  reports unused files among scripts and Vue components only). The one change `graph` shows is its
  kind, `style` in place of `other`. Session's call: a kind of its own keeps
  the rule that a file of the kind `other` is never read, and names in `graph` what is read.
- **READ-2** Runs of markup are looked for in every template, and runs of rules in every style block
  and stylesheet, in the files the duplication spec's COPY-4 lets the analyzer look at: never in a
  file declared data or generated (design FIND-10), and a file matched by `unreported` is read and
  its groups handled as the ignoring spec's DUPE-1 says (`docs/specs/2026-11-27-ignoring-files-design.md`).
  The same holds at the base. So a vendored or built stylesheet is kept out by declaring it data or
  generated, as a script is. Session's call.
- **READ-3** A `<template>` block with another `lang`, or a `<style>` block with a `lang` other than
  `css`, is not read, and a notice of the kind `vue-block-not-read` names it, its line and its
  language, as the reading spec's PARSE-3 notice does for a script block: "The style block on line
  40 is in the language `scss`, which the analyzer does not read, so it is not looked at for
  duplication." `.scss`, `.less`, `.sass` and `.styl` files stay of the kind `other` and get no
  notice, as today. Session's call: the owner chose to skip SCSS and Less; the notice keeps "not
  read" from looking like "no duplication", as the owner chose for an unreadable block (READ-4).
  A `<template>` or `<style>` block with a `src` attribute holds no markup or rules of its own and
  gets no notice; a stylesheet its `src` names is read as any stylesheet is. READ-3's and READ-4's
  notices are given only where duplication is looked for (`audit` and `duplication` with a
  `duplicationMinimum`), never by `graph`.
- **READ-4** A template, style block or stylesheet the analyzer can't read as markup or plain CSS
  gets a notice of the kind `duplication-block-not-read`, naming the file, the block's line (for a
  stylesheet, none) and the line where reading failed where there is one, and holds no copy; nothing
  else changes. So does a stylesheet that is not valid UTF-8, or can't be read from the tree or the
  disk, tracked or not, where a script would stop the run under the reading spec's PARSE-2; it stays
  in the file list as it is today. The run goes on, the
  component's script block is read as today, and its dead-code, complexity and script duplication
  findings stay (owner). Unlike a broken script block in a tracked file, which stops the run (the
  reading spec's PARSE-2), it never stops the run, at the base or on the branch. The markup reader
  takes what Vue's template compiler takes: a void element (`<br>`, `<img>`, `<input>`) written
  without `/>`, and any element closed by its end tag or by `/>`; an element Vue's compiler reports as
  missing its end tag makes the template unreadable. The CSS reader skips what CSS's own error
  recovery skips (an unknown at-rule is kept as an at-rule; a declaration it can't parse is kept as
  its text), and refuses only what leaves it unable to tell where a rule ends, such as a block never
  closed. Session's call for which input counts as unreadable.
- **READ-5** A component's markup and rules are read in the one read of the component that finds its
  imports, so it is not read twice, and `graph` prints none of it (the duplication spec's COPY-5). A
  stylesheet is read once, for its rules only, at the base as on the branch, and only where
  duplication is looked for; one declared data or generated is not read at all (READ-2 looks for no
  run in it), so it costs nothing, gives no READ-4 notice, and never counts under TELL-4. It is read by a path of its own, not by joining the kinds
  `scripts::reads` names (`src/scripts.rs`), which also decide which folders tsconfigs are looked for
  in (the reading spec's CFG-4) and which kinds the `kinds-not-reported` notice counts (the dead-code
  spec's ENTRY-9): so neither changes, and a stylesheet gone by the time it is read gets READ-4's
  notice and stays in `graph`'s files. A template's reading for uses (the dead-code spec's USE-4)
  doesn't change. Session's call.
- **READ-6** The readers limit how deep they go: past a depth of 256 nested elements or blocks, the
  block is unreadable (READ-4), so no input can exhaust the stack. Session's call.

### When two runs of markup are the same

- **MARK-1** Two runs of markup are the same when they have the same number of items and each pair
  of items is the same by MARK-2 to MARK-4. Nothing `duplicationIgnore` says loosens them; only free
  attributes are loosened (owner). White space between items, and indentation, are never compared.
- **MARK-2** Two start tags are the same when they have the same tag name, written as it is (so
  `<AppPaging>` and `<app-paging>` differ), the same attributes in the same order, each with the same
  name, and each attribute's value the same by MARK-3. A self-closing tag (`<x />`) and a tag with an
  empty end tag (`<x></x>`) are the same element, and so are a void element written with and without
  `/>`. Session's call for the order and the name's spelling, as the pieces spec compares JSX
  attributes.
- **MARK-3** A free attribute's value matches any value, but the attribute must be there in both
  (owner). Any other static attribute's value is compared exactly, as written once its quotes are
  removed (owner). Character references (`&amp;`, `&#38;`) are not decoded, in attribute values or
  texts: two values are compared as written (session's call: it needs no table of names, and the
  same component's copies are written alike). Everything compared and every form (TELL-2, TELL-3) is
  read with each CRLF and lone CR as LF, so a checkout's line endings change nothing (the duplication
  spec's DUP-5). A directive's name, argument and modifiers are compared exactly (`:key`,
  `@click.stop`), and its expression is compared collapsed. A bound `:class` or `:id` is a
  directive, not a free attribute. Session's call for comparing expressions as collapsed text: it
  needs no second parse, never fails, and two expressions a formatter wrote alike match.
- **MARK-4** Two texts are the same when they are the same once collapsed, except inside a `<pre>`
  or `<textarea>`, where white space is kept and texts are compared as written. The content of a
  `<textarea>`, `<title>`, `<script>` or `<style>` element inside a template, and of an element with
  `v-pre`, is one text, read as written with no elements, interpolations or directives inside it. Two interpolations are the
  same when their expressions are the same once collapsed. Two elements are the same when their start
  tags, their children (as runs of markup, item for item) and their tag names are the same. Session's
  call, as the duplication spec's SAME-1 compares JSX text.
- **MARK-5** A run of markup and a run of another kind are never the same (the pieces spec's
  EXACT-2). Templates in different components are compared with each other, as scripts in different
  files are.

### When two runs of rules are the same

- **RULE-1** Two runs of rules are the same when they have the same number of rules, each pair of
  rules is the same by RULE-2 to RULE-4, and the two runs have the same context, each grouping
  at-rule's at-keyword and prelude the same once collapsed (session's call: rules can be merged only under the same
  conditions). Nothing `duplicationIgnore` says loosens them. Comments and white space are never
  compared.
- **RULE-2** Two style rules are the same when their blocks hold the same declarations in the same
  order; their selector lists may differ in any way (owner). A declaration is the same when its
  property name is the same, its value the same once collapsed and with the white space next to a
  comma, `(` or `)` removed, and its `!important` the same. A string in a value, and an unquoted
  `url(…)`'s contents, are compared as written, never collapsed (with line endings read as MARK-3
  says). Property names are compared in lower case,
  since CSS reads them so; custom properties (`--name`) as written. Session's call for the order:
  within a rule, a later declaration can override an earlier one.
- **RULE-3** A style rule's block that holds nested rules (native CSS nesting) is compared whole: its
  declarations and its nested rules, in order, each nested rule's selector compared collapsed and
  exactly. Runs are not looked for inside a style rule's block. Session's call: merging two rules
  under one selector list keeps their nested rules only where those are the same.
- **RULE-4** Two at-rules are the same when they have the same at-keyword, the same prelude once
  collapsed, and the same block: a block of declarations (`@font-face`, `@page`) by RULE-2's rule for
  declarations, and a block of rules item for item by RULE-2 to RULE-4. One exception: two
  `@keyframes` rules are the same whatever their preludes (the animation's name), which are free as a
  selector is, when their blocks hold the same keyframes in the same order, each keyframe's selector
  (`from`, `to`, `40%`) compared exactly and its declarations by RULE-2. A `@keyframes` rule is an
  item, never a context, so this exception doesn't touch RULE-1's rule for contexts. An at-rule the
  reader doesn't know (such as a framework's `@apply` or `@theme`) is compared by its at-keyword, its
  prelude and its block's tokens, each collapsed and exactly, with no free part; a declaration the
  reader kept as its text (READ-4) is compared as that text collapsed. Session's call: two
  animations alike but for their names can be one, and what the reader doesn't understand is only the
  same when it is written the same.
- **RULE-5** A run of rules in a style block and one in a stylesheet can be the same (session's call:
  the fix is the same shared stylesheet). A run of rules and a run of another kind are never the
  same.

### Groups, sizes and what is reported

- **BIG-1** A run of markup or rules has tokens and lines as the duplication spec's SIZE-1 counts them
  for a run of statements, and a group's tokens and lines are the fewest of its copies. The tokens of
  markup are: each `<`, `</`, `>` and `/>`; each tag name; each attribute name, each `=`, and each
  attribute value as one token; each token of a directive's expression or an interpolation's, as a
  JavaScript lexer splits its text into names, literals and punctuators (lexing only splits the text
  and never fails; nothing is parsed, MARK-3); each `{{` and `}}`; and each word of a text, a word
  being what lies between runs of white space. A directive's name, with its argument and modifiers
  (`@click.stop`), is one token, as an attribute name is; quotes around a value are no token. The tokens
  of CSS are every token the CSS syntax's tokenizer (CSS Syntax Module Level 3) gives, white space and
  comments left out, selectors included: so `.note svg { flex: none; }` is 9 tokens: `.`, `note`,
  `svg`, `{`, `flex`, `:`, `none`, `;` and `}`. Each copy's selectors count in that copy's tokens, so the group's tokens, the fewest
  of its copies, can come from its copy with the shortest selectors. Lines are the lines from
  the run's first token to its last that hold a token. Session's call.
- **BIG-2** A group of markup or rules is reported under the same minimums as every group:
  `duplicationMinimum`, `duplicationMinimumLines` where declared, and `duplicationCopies` (the
  duplication spec's SIZE-2). Session's call, from the idea review: new keys would need a change to
  yakshaver's schema before any need is shown, and SAMPLE-3 shows whether one is.
- **BIG-3** The pieces spec's PIECE-2 and EXACT-3 hold for runs of markup and rules: a run is one or
  more whole items, never part of one, and two copies of a group never overlap.
- **BIG-4** Groups of markup and rules are chosen as the pieces spec's NEST-1 and NEST-2 choose groups
  of pieces, in the same steps and with the groups of pieces: each is made as large as it can be, a
  group whose every copy lies inside a distinct copy of another chosen group with at least as many
  copies is hidden, copies in unreported files are removed, and accepted groups hide others but are
  not reported. No group of markup or rules hides or changes a group of statements or of pieces, since
  none can lie inside one (MARK-5, RULE-5). Session's call.

### The finding

- **TELL-1** The pieces spec's TELL-2 set of kinds gains `markup` and `rules`; `length` counts the
  items of each copy's run, a start tag counted as one. The message names the kind as the pieces
  spec's TELL-1 does: "2 copies of a run of 3 markup items, 13 lines (61 tokens): …", "2 copies of a
  run of 4 CSS rules, …", "… of one markup item", "… of one CSS rule". No message quotes markup or
  CSS. Session's call.
- **TELL-2** Each copy of a run of markup or rules has an **exact form**, which the duplication
  spec's FRESH-1 compares: the word of its kind, then everything MARK-1 to MARK-4 and RULE-1 to
  RULE-4 compare and, besides, the values of free attributes, the selectors and the names of
  `@keyframes` rules, collapsed. A group's
  copies can differ in their exact forms. Session's call: with the free parts in the exact form,
  FRESH-1 tells a copy whose classes, selectors or animation names were edited from one left as it
  was.
- **TELL-3** A group of markup or rules is fingerprinted as the pieces spec's TELL-3 fingerprints a
  group of pieces, under the scheme `yakAnalyzer/v1`, from the word of its kind followed by the form
  MARK-1 to MARK-4 and RULE-1 to RULE-4 compare, in which each free part is replaced by one mark that
  stands for any value, as the duplication spec's DUP-4 writes a loosened name or string: a free
  attribute keeps its name and has the mark for its value, and each style rule's selector list and
  each `@keyframes` name is the mark. Only the selector list of a style rule that is itself an item
  of a rule list is free; the selectors of rules nested in a style rule's block (RULE-3) are written
  as they are compared, exactly. The kind's word is written
  so that no other kind's form can begin the same way, so a group of markup or rules never shares a
  fingerprint with a group of another kind. Editing a class name or a selector in one copy keeps the
  group's fingerprint, and an accepted group stays accepted. Session's call, as the
  duplication spec's DUP-4 makes a loosened group's fingerprint from its loosened form.
- **TELL-4** The duplication spec's FRESH-1 to FRESH-4 hold for groups of markup and rules, with
  TELL-2's exact form, as the pieces spec's TELL-5 says of groups of pieces. A block unreadable at the
  base or on the branch (READ-4) holds no copy there. At the base, it is treated as the duplication
  spec's FRESH-4 treats a script skipped at the base: where the branch changed or removed the file
  that holds it, every group of markup and rules is new, and the notice says why and names the file;
  where the branch left that file as it was, groups are compared as FRESH-1 says. Session's call, as
  FRESH-4.
- **TELL-5** `yak-analyzer duplication` lists groups of markup and rules with the others, each with
  its `kind` and `length`. Its `settings` don't change.
- **TELL-6** The interface version stays 1: two words are added to the open set of `kind`, and
  nothing that existed changes (design IF-6). What `graph` prints, the stylesheet's kind among it,
  and a notice's kind are not part of the interface (CONTRIBUTING.md). `CONTRIBUTING.md`'s paragraph
  on the `duplication` property bag names the two new kinds and says a copy can be a run of markup or
  of CSS rules; the README's "TypeScript and JavaScript only" line says that duplication also reads
  Vue template markup and plain CSS; the module comments of `src/forms.rs` and `src/duplication.rs`,
  and of the modules this item adds for markup and CSS, which say what a copy is, say
  the same. `scripts/contributing.test.mjs` changes to match.

### Fixtures

- **TRY-1** Each requirement above has a made-up project in `tests/` with its expected output
  written in the test (CONTRIBUTING.md, "Fixtures"). These are at least:
  - two components whose sections share element names, directives and interpolations and differ in
    every `class`, `id` and `data-test` value, found as one group; the same with a `type`, `href` or
    `icon` value differing, not found; with a directive's expression differing, not found; with a
    text differing, not found; with a free attribute present in one copy only, not found;
  - a run that takes an element's start tag and its first children while its later children differ;
  - the same markup re-indented and rewrapped, found with one fingerprint;
  - shared components used with different labels and bindings (S22's shape), not found;
  - two runs of rules with the same declarations and different selectors, found; the same with one
    declaration's value, its order or its `!important` differing, not found; rules sharing some
    declarations and differing in others (S69's shape), not found;
  - the same rules in `@media` with different preludes, not found; in the same `@media`, found; one
    at top level and one inside `@media`, not found;
  - a style block and a stylesheet holding the same rules, found; the same rules written on one line
    and across lines, found with one fingerprint;
  - nested rules compared whole (RULE-3); `@keyframes` with different names and the same frames,
    found;
  - a `<style lang="scss">` and a `<template lang="pug">`, each named in a notice and not read; a
    `.scss` file, not read and named in no notice;
  - an unreadable template and an unreadable style block, each named in a notice, with the
    component's script duplication and dead-code findings unchanged and the run not stopped, on the
    branch and at the base;
  - markup nested deeper than READ-6's limit, named in a notice;
  - the same templates and stylesheets with CRLF and with LF line endings, giving the same groups and
    fingerprints;
  - a `<style src>` and a `<template src>`, giving no notice; `graph` on a project with an unreadable
    style block, giving no READ-3 or READ-4 notice and the same output as before but the kind;
  - a stylesheet declared data or generated, not looked at; one matched by `unreported`, its copies
    removed as DUPE-1 says;
  - a project with script code only, whose groups, fingerprints and messages are the same as before;
  - each case of FRESH-1 for a group of markup and of rules, among them a copy whose class names or
    selectors were edited, and an accepted group that stays accepted after such an edit;
  - `graph` listing a stylesheet with the kind `style`;
  - the command listing groups of all kinds.
- **TRY-2** No fixture copies code from fallow or from the repositories of the duplication
  comparison (CONTRIBUTING.md).

### The sample run again

- **SAMPLE-1** The analyzer is run again on the duplication comparison's pinned commits and roots,
  with the defaults that comparison chose and no accepted groups, as the pieces spec's SAMPLE-1 runs
  it, before and after this item's change. The commits, roots, hand-off files and chosen defaults are
  in the report folder of the work item `2026-11-23-duplication-findings`
  (`<git common dir>/yak-reports/2026-11-23-duplication-findings/cmp/`, where `<git common dir>` is
  what `git rev-parse --git-common-dir` prints).
- **SAMPLE-2** After the change, these are found, each by a group sharing lines with the sample
  group's copies as the duplication spec's YARD-2 matches them: S21 (its `<section>` through its
  heading), S29 and S66; and S21's CSS twin (its four rules in each copy). Where one is not found, it
  is written in the judged list with why, and the owner decides: a fix in this item within MARK-1 to
  RULE-5, with a failing fixture of its shape first, or left as it is with the owner's reason (the
  duplication spec's YARD-5). A minimum too high for one of them is such a case. Owner, for the list.
- **SAMPLE-3** Every group the change adds on those roots is judged as the duplication spec's YARD-3
  judges, a refactor candidate or not with a reason, and the owner judges a sample of at least ten per
  root, or all where there are fewer. S22 and S69 stay unreported: a group sharing lines with either
  is a fault unless the owner, judging it, calls it a candidate. A shape of group the owner judges no
  candidate is handled as SAMPLE-2 handles a candidate not found. The groups of statements and of
  pieces before and after are compared: one removed or changed is a fault.
- **SAMPLE-4** The time and memory `audit --base` takes on the root with the most files is measured
  before and after the change, as the pieces spec's SAMPLE-4 measures it, with the number of groups of
  each kind found before any is chosen. No bar is set.
- **SAMPLE-5** The judged list of this item, in its report folder, holds the commits, the settings,
  the counts before and after per root, each judgment, SAMPLE-2's outcome for each group, the notices
  READ-3 and READ-4 gave on each root, SAMPLE-4's measurements, and each fix with its fixture. The
  owner reads it before the item closes.

### Owed to yakshaver

- **DEBT-1** These go to yakshaver through the work item
  `2026-11-18-analyzer-design-spec-stage-2-amendments`, or its successor if it has closed, and not in
  this repository:
  - an amendment to design FIND-9: duplication also reads Vue template markup and plain CSS, with free
    attributes and free selectors (MARK-3, RULE-2); and to design AN-3: CSS is read, for duplication
    only (READ-1);
  - for the engine: `properties.duplication.kind` can be `markup` or `rules` (TELL-1). Notice kinds
    are not part of the interface (TELL-6), so READ-3's and READ-4's notices owe nothing there.

  The item closes only once each is filed there, or written in the judged list as still owed.
  Session's call, as the pieces spec's DEBT-1.

## Alternatives considered

- **Comparing markup and CSS exactly, as pieces are.** One rule for sameness, but S21 differs in every
  class and test hook and would never be found, and neither would S21's CSS twin. Rejected (owner).
- **Every static attribute free.** It finds more, but `type="submit"` against `type="button"`, or two
  different `href`s or icons, change what the markup does. Rejected for class, id and data-* only;
  a later item can widen the list (owner).
- **Declarations as the items of a run,** across rule boundaries. A run could then join the end of one
  rule and the start of the next, which can't be merged, and S69's rules share eight declarations in
  a row while S29's share nine, so the minimum alone would decide between a candidate and a
  non-candidate. Rejected for whole rules (session's call, from the idea review).
- **A broken template or style stopping the run,** as a broken script does. One rule for broken
  input, but the readers are new and may refuse markup Vue accepts, and a stop would block the whole
  audit on code that works. Rejected (owner).
- **Skipping SCSS and Less with no notice.** Quieter, but "not read" would look like "no duplication",
  and today's script blocks in other languages get a notice. Rejected (session's call; the owner chose
  to skip SCSS and Less, and the notice keeps that visible).
- **Reading SCSS and Less now.** Found in projects not worked on now only; each needs its own reader.
  Rejected for a later item (owner).
- **Minimums of their own for markup and CSS, as new keys.** Markup and CSS may need other minimums,
  but no verdict says so, and a key added is one the pack must set and yakshaver must pass. Rejected
  until SAMPLE-3 shows a need (session's call, from the idea review).
- **Token runs that start and end anywhere, as fallow's.** They find every repeat but cut through
  elements and rules, which the owner rejected for the duplication spec. Rejected (session's call).
- **Comparing directive expressions by parsing them as script.** It would match `'a'` with `"a"`, but
  it needs a second parse per expression (BIG-1's count only lexes them), fails on Vue's own forms (`v-for="a in b"`, slot props), and
  matches what a formatter writes alike anyway. Rejected for collapsed text (session's call).
- **A `.css` file read by its path, with no new kind.** It changes nothing in `graph`, but breaks the
  rule that a file of the kind `other` is never read, and hides from `graph` what is read. Rejected
  (session's call).

## Risks

- **Generic markup or common declarations match across unrelated places,** such as a wrapper `div`
  with classes around a slot, or `display: flex; flex-direction: column; gap: …`. Whole items, exact
  directives and declarations, the context and the minimums keep most apart; SAMPLE-3 judges every
  group the change adds, and a shape judged no candidate is fixed or written down before the item
  closes.
- **A candidate falls under the minimums.** Markup and CSS count tokens differently from script, and
  S29's two rules are near the minimum of 50 tokens the comparison chose for that project. SAMPLE-2 names each candidate not found and
  why, and the owner decides; a separate minimum would be a later item (BIG-2).
- **The readers refuse markup or CSS that works.** The block drops out of duplication with a notice
  (READ-4), nothing else is lost, and SAMPLE-5 lists every such notice on the comparison's roots, so
  a reader too strict is seen before the item closes.
- **A copy appears or vanishes with a block that stops or starts being readable,** so an accepted
  group reports `accepted-group-not-found` (the duplication spec's QUIET-2) or a branch is held by a
  group it didn't touch. The notice names the block, so the cause is visible. The owner accepted this
  cost.
- **A group found today changes.** Markup and rules never lie inside a script group, and BIG-4 lets
  none hide or change one; a fixture and SAMPLE-3 compare groups before and after.
- **Large stylesheets cost time and memory,** since none was read before: a framework's built CSS
  checked in, for one. READ-2 lets a project declare it data or generated; SAMPLE-4 measures the cost,
  and a cost found too high goes to a work item on speed.
- **Hostile or very deep input** could exhaust the stack: READ-6 caps the depth.
- **The new groups appear at once** on every project that takes this version. The base holds them too,
  so no branch is held by them (TELL-4); the release notes say so, and a person accepts a group as the
  duplication spec's QUIET-1 says.
- **The fingerprint forms for markup and CSS are hard to change after the swap,** as the duplication
  spec's DUP-4 warns; they are a draft until then, and SAMPLE-1 exercises them first.
- **Work owed outside this repository is forgotten.** DEBT-1 makes the item's close wait for it.

## Left to the builder

- Which readers read markup and CSS: extending the component reader in `src/pages.rs`, which already
  splits a component into blocks and reads tags and attributes, or a crate, pinned to an exact version
  as CONTRIBUTING.md requires, so long as READ-4 and READ-6 hold and nothing runs the project's code.
- How markup and rules are kept in the reading and fed to the grouping: the reading's `List` and
  `Item` (`src/forms.rs`) and the grouping's text (`src/duplication.rs`) may serve them as they serve
  pieces, with a loosened form (TELL-3) and an exact form (TELL-2) for each item.
- The forms written into the digest, within TELL-2 and TELL-3.
- The order of the work within the item: CSS can land before markup.
- The exact wording of messages and notices, within TELL-1, READ-3 and READ-4.
- Which made-up shapes the fixtures use, within TRY-1 and TRY-2.

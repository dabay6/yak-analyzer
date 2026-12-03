# Duplication in Vue template markup and CSS, plan 2: markup and the sample run: implementation plan

**Goal:** Find groups of copied markup in Vue components' templates and report them as `duplication`
findings of the new kind `markup`; then run the duplication comparison's roots again, judge what the
item adds, and file what is owed to yakshaver.

**Architecture:** A new module, `src/markup.rs`, reads a template's text into markup lists of the
`forms::List` and `forms::Item` shapes, as `src/styles.rs` reads CSS into rule lists, so
`duplication::groups` finds runs of markup with the suffix array it already uses and chooses their
groups with the groups of pieces and rules. A Vue component's template is read in the same one read
that reads its style blocks, where duplication is looked for; what duplication says about a template it
passed over goes where plan 1 put a style block's, so `graph` never prints it. The form writer plan 1
built for CSS moves to `src/forms.rs`, unchanged, and serves both. The sample run uses the script the
pieces item wrote, which this plan teaches to compare groups of pieces and to count markup and rules.

**Spec:** docs/specs/2026-12-01-duplication-vue-templates-and-css-design.md

**Implements:** READ-2 to READ-6, MARK-1 to MARK-5, BIG-1 to BIG-4, TELL-1 to TELL-6, TRY-1, TRY-2, SAMPLE-1 to SAMPLE-5, DEBT-1

Plan 1 implemented the CSS half of READ-3, READ-4, READ-6, TELL-1, TELL-6 and TRY-1; this plan
implements their markup half, with MARK-1 to MARK-5, the markup cases of READ-2, READ-5, BIG-1 to
BIG-4, TELL-2 to TELL-5 and TRY-2, SAMPLE-1 to SAMPLE-5 and DEBT-1.

## Global constraints

- The interface version stays 1: the open set of `kind` gains `markup`, and nothing that existed
  changes (TELL-1, TELL-6). No key is added: groups of markup are reported under `duplicationMinimum`
  (tokens), `duplicationMinimumLines` where declared, and `duplicationCopies` (BIG-2).
- Every group found today is found as it is, with the same fingerprint, copies and message: groups of
  statements, of pieces and of rules (the spec's anti-goals). Moving the form writer changes no byte
  of a CSS form, so `tests/stylesheets.rs`, `tests/style-blocks.rs` and `tests/rules-base.rs` keep
  passing unchanged, and so does the `pieces` test that pins the fingerprint
  `6ab566bb63a2aaa73ee7b6c0ce57423f`.
- A template that can't be read never stops the run, at the base or on the branch: it gets a notice
  of the kind `duplication-block-not-read` and holds no copy (READ-4). A template in another
  language gets a notice of the kind `vue-block-not-read` (READ-3); one with a `src` gets none. Both
  notices are given only where duplication is looked for, never by `graph` (READ-3, READ-5).
- Past a depth of 256 nested elements, a template can't be read (READ-6).
- A component declared data or generated is never read for duplication, and its templates are named
  in no notice (READ-2).
- Only the static `class`, `id` and `data-*` attributes are free; every other static value is
  compared as written, and a directive's expression collapsed (MARK-3).
- Each CRLF and lone CR is read as LF in everything compared (MARK-3).
- A message names the kind and never quotes markup: "2 copies of one markup item, 7 lines (77
  tokens): …", "2 copies of a run of 2 markup items, …" (TELL-1).
- The sample runs use the comparison's pinned roots and chosen defaults, with no accepted groups
  (SAMPLE-1). Nothing in the report folders is committed, and no committed file names the
  comparison's roots or their files (TRY-2; CONTRIBUTING.md, "No private names").

## The decisions this plan makes

These are the builder's calls the spec leaves open, each this plan's:

1. **The reader is the analyzer's own,** in `src/markup.rs`, and small: no crate, and nothing runs
   the project's code. It keeps the elements it is inside on a stack of its own and never recurses,
   so the depth limit is READ-6's, not the main thread's stack.
2. **The form writer is shared.** Plan 1's `Form` (signs, parts written after their length and `:`,
   and the mark `*` for a free part) moves from `src/styles.rs` to `src/forms.rs` unchanged, and
   `forms::fed` becomes public, so the markup reader writes its forms as the CSS reader does and no
   CSS form changes.
3. **What a node is.** An element, a text or an interpolation. A comment and a text of white space
   only are none, and a `<!…>` or `<?…>` other than a comment is passed over, as HTML passes one over.
   A `<` before anything but a letter, `/`, `!` or `?` is text.
4. **How a node's form is written.** A start tag is `<`, its name as written, each attribute in
   order, and `>`: a directive (a name beginning `v-`, `:`, `@` or `#`) as `d`, its name and its
   expression collapsed; a free attribute as `f`, its name and the mark, its value collapsed in the
   exact form; any other as `a`, its name and its value as written. An attribute with no value is
   written with `.` in place of one, so `disabled` and `disabled=""` differ, except for a free
   attribute, whose value is never compared. A text is `t` and its text, collapsed or, inside a `<pre>`
   or a `<textarea>`, as written; an interpolation is `i` and its expression collapsed; an element is
   `E`, its start tag, its children's forms, and `/`. So `<x />` and `<x></x>` are one element, and
   a void element with and without `/>` too (MARK-2).
5. **Tokens (BIG-1).** Each of `<`, `</`, `>` and `/>` is a token, and so are each tag name, each
   attribute name, each `=` and each static or free value, whole. A directive's and an
   interpolation's expression is split as JavaScript's lexer splits it: names, numbers, strings, a
   template literal whole, and punctuators by longest match, with comments left out; `{{` and `}}`
   are a token each. Each word of a text is a token. The analyzer splits expressions with a lexer of
   its own, because `oxc_parser`'s lexer is public only under its `benchmarking` feature. The lexer
   only counts: a regular expression it reads as punctuators changes a count, never whether two
   copies are the same.
6. **A node's place and lines** run from its first token to its last, a text's from its first word to
   its last; its lines are those that hold a token, counted as `styles` counts a rule's.
7. **What is one text (MARK-4).** The content of a `<textarea>`, `<title>`, `<script>` or `<style>`
   element runs to the first end tag of its name, in any case; an element with `v-pre` runs to its
   own end tag, past as many end tags of its name as start tags of its name not ended with `/>` come
   first.
8. **End tags.** An end tag ends the innermost element where their names match in any case, as Vue's
   compiler matches them. A void element's end tag is passed over. One that matches an element further
   out makes the template unreadable at the innermost element's line, since that one was never closed;
   one that matches none, at its own line.
9. **An interpolation runs to the next `}}`,** past a `<`, as Vue's compiler reads one; a `{{` with no
   `}}` after it is text.
10. **The notices' sentences,** within READ-3 and READ-4, as plan 1 built them for style blocks with
    the block's name `template`: "The template block on line 1 is in the language `pug`, which the
    analyzer does not read, so it is not looked at for duplication." and "The template block on line
    1 can't be read from line 3, where an element is opened and never closed, so it is not looked at
    for duplication." The other reasons are "an end tag closes no element", "a tag is opened and
    never ended", "a comment is opened and never closed" and "elements nest more than 256 deep".
    `<template lang="html">` and `<template lang="">` are plain markup.
11. **One function reads both kinds of block.** `pages::looked` takes a template or a style block,
    in the order the component holds them, and picks the reader and the plain language by its name;
    `pages::styled` goes.
12. **TELL-4 holds for markup as for rules.** Where the branch changed or removed a file with a
    block the base could not read, every group of markup is new too. Plan 1's notice already names
    templates ("a template or style block") and "markup or rules", so it doesn't change.
13. **The sample runs.** The before binary is `main` at `3a6a2fc`, where this item's branches leave
    it; the after binary is this branch's head, which holds plans 1 and 2. Both run the comparison's
    `start` set, its defaults with no accepted groups, and the after binary runs its `probe` set too,
    whose lower minimums say whether a candidate missed is missed by a minimum. The report folder is
    `<git common dir>/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample/`, and the
    comparison's worktrees and binaries are in `$TEMP/yak-cmp-6`, as the pieces item's sample left
    them. S21's CSS twin is no sample group of the comparison, so it is checked by hand against the
    files and lines the item's record names.
14. **The sample script counts every group that is not of statements as one of pieces,** of markup
    and rules too, as it does today; `diff` now names each group of pieces before that is gone or
    changed after, which SAMPLE-3 makes a fault, and counts groups of markup and of rules beside
    properties and children.
15. **Judging and faults,** as the pieces item's sample: every group added is judged by a fresh
    reader, in chunks of at most 25, with the owner's rule from the spec's Intent; the owner judges
    the sample `pick` writes. A fault is fixed with a failing fixture of its shape first, in
    `tests/templates.rs` or `tests/stylesheets.rs`, each as an amendment with a ruling, or written in
    the judged list as left with the owner's reason (SAMPLE-2).

## Review focus

- **Templates Vue accepts that the reader refuses.** The reader refuses what Vue's compiler refuses
  (an element never closed, an end tag closing none), but HTML's implied end tags (`<li>`, `<p>`)
  are not read, as Vue's compiler doesn't read them. No fixture runs a real project's templates;
  SAMPLE-5 lists every READ-4 notice on the comparison's roots, so a reader too strict is seen before
  the item closes.
- **Slot templates.** A `<template #header>` inside a component's template is an element to the
  markup reader; the component reader already ends the outer block past nested `<template>`s. No
  fixture holds one; the sample run's components do.
- **An interpolation that swallows markup.** A text with `{{` and a `}}` only after later tags reads
  the tags as part of the interpolation, as Vue does.
  `reads_an_interpolation_to_its_closing_braces_and_a_lone_opening_as_text` in
  `src/markup/tests.rs` pins the reading.
- **Characters past ASCII.** The reader slices the text only at ASCII bytes it found (`<`, `>`,
  quotes, `=`, white space) and through `str::get`, and the lexer reads a byte past ASCII as part of
  a name, so no token ends inside a character; tokens are only places. No test holds a template with
  such characters.
- **Cost of lone `{{`.** Each `{{` with no `}}` after it searches the rest of the text, so a template
  full of them reads in quadratic time. Templates are small; SAMPLE-4 measures the whole run.
- **A group of markup beside a group of pieces or statements.** Markup never lies inside a script's
  bytes, so no group of markup can hide one (BIG-4). The existing `pieces` and `duplication` tests
  pin that those groups don't change, and SAMPLE-3 compares them on the comparison's roots.

### Task 1: Read Vue template markup, and find groups of markup

**Implements:** READ-2 to READ-6, MARK-1 to MARK-5, BIG-1 to BIG-4, TELL-1 to TELL-3, TELL-5, TRY-1, TRY-2

**Test:** `cargo test --release --locked --no-fail-fast --test templates --bins`

**Files:**
- Create: `src/markup.rs`, `src/markup/tests.rs`, `tests/templates.rs`
- Modify: `src/forms.rs`, `src/styles.rs`, `src/main.rs`, `src/pages.rs`, `src/duplication.rs`,
  `Cargo.toml`

**Interfaces:**
- Consumes: `forms::{List, Item, Held, digest, append}`, `imports::Lines`, `styles::{lists, Unreadable}`,
  `pages::{Block, Skipped, line_at}`, `duplication::groups`, and plan 1's `Skipped::Block` and
  `Skipped::Unreadable` notices.
- Produces:
  - `forms::ListKind::Markup`: word `markup`, one `markup item`, many `markup items`.
  - `forms::Form { loose, exact }` with `sign`, `part`, `free` and `append`, moved from `styles`; and
    `forms::fed`, now public.
  - `markup::lists(text: &str) -> Result<Vec<List>, Unreadable>`, with each element's list before the
    list that holds it and the top level last.
  - `pages::looked`, in place of `pages::styled`, reading a component's templates and style blocks.

- [ ] **Step 1: Write the failing tests**

The reader's unit tests, which the binary's tests run once `src/markup.rs` declares them:

```rust path=src/markup/tests.rs
//! The markup reader: which nodes it reads into which lists, which nodes it holds the same and which
//! apart, their sizes and places, and what it can't read (duplication in Vue templates and CSS spec
//! READ-4, READ-6, MARK-1 to MARK-4, BIG-1, TELL-2, TELL-3).

use super::{COMMENT, DEEP, STRAY, UNCLOSED, UNENDED, lists};
use crate::forms::{Held, Item, List, ListKind};
use crate::styles::Unreadable;

/// The lists of a text the reader can read.
fn read(text: &str) -> Vec<List> {
    lists(text).expect("the text can be read")
}

/// The nodes of a text's top level, which is its last list.
fn top(text: &str) -> Vec<Item> {
    read(text).pop().expect("a top level").items
}

/// The one node of a text's top level.
fn one(text: &str) -> Item {
    let nodes = top(text);

    assert_eq!(nodes.len(), 1, "{text}");

    nodes[0]
}

/// Whether two texts' one nodes are the same with what is free loosened, and whether they are the same
/// exactly.
fn compared(first: &str, second: &str) -> (bool, bool) {
    let (first, second) = (one(first), one(second));

    (first.digest == second.digest, first.exact == second.exact)
}

/// Why a text can't be read, as its line and its reason.
fn refused(text: &str) -> (usize, &'static str) {
    let Unreadable { line, why } = lists(text).expect_err("the text can't be read");

    (line, why)
}

#[test]
fn reads_each_elements_list_with_its_start_tag_first_and_the_top_level_last() {
    let lists = read("<div class=\"a\">\n  <p>One</p>\n  {{ two }}\n</div>\n<br>\n");

    assert!(lists.iter().all(|list| list.kind == ListKind::Markup));
    // The `<p>`'s list, the `<div>`'s, the `<br>`'s, then the top level (spec MARK-1).
    assert_eq!(
        lists.iter().map(|list| list.items.len()).collect::<Vec<usize>>(),
        [2, 3, 1, 2]
    );
    // The `<div>`'s list: its start tag, the `<p>` element whole, and the interpolation.
    let div = &lists[1].items;

    assert_eq!((div[0].line, div[0].end_line), (1, 1));
    assert_eq!((div[1].line, div[1].end_line), (2, 2));
    assert_eq!((div[2].line, div[2].end_line), (3, 3));
    assert_eq!((lists[3].items[0].line, lists[3].items[0].end_line), (1, 4));
}

#[test]
fn reads_no_node_for_a_comment_or_a_text_of_white_space() {
    assert_eq!(top("\n  <!-- a note -->\n  <hr />\n  \n").len(), 1);
}

#[test]
fn counts_tags_names_values_words_and_the_tokens_of_expressions() {
    // `<`, `a`, `href`, `=`, its value, `@click.stop`, `=`, `go`, `(`, `1`, `)`, `>`, `Read`, `more`,
    // `{{`, `n`, `+`, `1`, `}}`, `</`, `a` and `>` (spec BIG-1).
    assert_eq!(
        one("<a href=\"/x\" @click.stop=\"go(1)\">Read more {{ n + 1 }}</a>").tokens,
        22
    );
    // A value with no quotes is one token, and so is an empty one; `/>` is one.
    assert_eq!(one("<img alt=x title=\"\" />").tokens, 9);
    // A string, a template literal and `?.` are one token each, and a comment is none.
    assert_eq!(one("<b :t=\"`a ${b}` + 'c d' /* e */ ?? f?.g\" />").tokens, 12);
}

#[test]
fn places_a_node_from_its_first_token_to_its_last_with_the_lines_that_hold_a_token() {
    let nodes = top("\n<p>\n  One\n\n  two\n</p>\nThree words here\n");

    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes[0].start, nodes[0].end), (1, 22));
    assert_eq!((nodes[0].line, nodes[0].end_line), (2, 6));
    assert_eq!(
        nodes[0].lines,
        Some(Held {
            first: 2,
            last: 6,
            count: 4
        })
    );
    // A text is placed from its first word to its last.
    assert_eq!((nodes[1].start, nodes[1].end), (23, 39));
    assert_eq!((nodes[1].line, nodes[1].end_line), (7, 7));
}

#[test]
fn holds_free_attributes_values_free_and_every_other_part_exact() {
    // `class`, `id` and `data-…` values are free, but in the exact form (spec MARK-3, TELL-2, TELL-3).
    assert_eq!(
        compared(
            "<li class=\"a\" id=\"b\" data-test=\"c\">x</li>",
            "<li class=\"d e\" id=\"f\" data-test=\"g\">x</li>"
        ),
        (true, false)
    );
    // A free attribute must be in both.
    assert_eq!(compared("<li class=\"a\">x</li>", "<li>x</li>"), (false, false));
    // Any other static value is compared as written, its quotes taken off, references not decoded.
    assert_eq!(compared("<a href=\"/a\">x</a>", "<a href='/a'>x</a>"), (true, true));
    assert_eq!(compared("<a href=\"/a\">x</a>", "<a href=\"/b\">x</a>"), (false, false));
    assert_eq!(
        compared("<a title=\"&amp;\">x</a>", "<a title=\"&\">x</a>"),
        (false, false)
    );
    // A bound `:class` is a directive, and its expression is compared.
    assert_eq!(
        compared("<li :class=\"a\">x</li>", "<li :class=\"b\">x</li>"),
        (false, false)
    );
    // An attribute with no value differs from one with an empty value, unless it is free.
    assert_eq!(compared("<input disabled>", "<input disabled=\"\">"), (false, false));
    assert_eq!(compared("<i id></i>", "<i id=\"\"></i>"), (true, true));
}

#[test]
fn compares_names_and_attributes_in_order_as_written() {
    // A tag's name is compared as written (spec MARK-2).
    assert_eq!(compared("<AppPaging />", "<app-paging />"), (false, false));
    // Attributes in another order differ.
    assert_eq!(
        compared("<a href=\"/a\" title=\"t\">x</a>", "<a title=\"t\" href=\"/a\">x</a>"),
        (false, false)
    );
    // A directive's name, argument and modifiers are compared exactly.
    assert_eq!(
        compared("<b @click.stop=\"go\" />", "<b @click=\"go\" />"),
        (false, false)
    );
}

#[test]
fn holds_an_element_closed_by_slash_and_by_its_end_tag_and_a_void_element_either_way_the_same() {
    // `<x />` and `<x></x>` are one element, and so are `<br>` and `<br/>` (spec MARK-2).
    assert_eq!(compared("<x a=\"1\" />", "<x a=\"1\"></x>"), (true, true));
    assert_eq!(compared("<br>", "<br/>"), (true, true));
    // A void element's end tag is passed over.
    assert_eq!(top("<br></br>").len(), 1);
}

#[test]
fn compares_expressions_and_texts_collapsed_and_keeps_white_space_inside_pre_and_textarea() {
    // A directive's expression and an interpolation's are collapsed; quotes inside are kept (spec
    // MARK-3, MARK-4).
    assert_eq!(
        compared(
            "<b v-if=\"a  &&\n b\">{{ c(d) }}</b>",
            "<b v-if=\" a && b \">{{c(d)}}</b>"
        ),
        (true, true)
    );
    assert_eq!(compared("<b :t=\"'a'\" />", "<b :t='\"a\"' />"), (false, false));
    // A text is collapsed, and re-indented or rewrapped it is the same.
    assert_eq!(
        compared("<p>\n  Two words\n</p>", "<p>Two\n      words</p>"),
        (true, true)
    );
    assert_eq!(compared("<p>Two words</p>", "<p>Two  more</p>"), (false, false));
    // Inside a `<pre>` or a `<textarea>`, white space is kept.
    assert_eq!(
        compared("<pre><b>a  b</b></pre>", "<pre><b>a b</b></pre>"),
        (false, false)
    );
    assert_eq!(
        compared("<textarea>a  b</textarea>", "<textarea>a b</textarea>"),
        (false, false)
    );
}

#[test]
fn reads_the_content_of_raw_text_elements_and_of_v_pre_as_one_text() {
    // The content of a `<textarea>`, `<title>`, `<script>` or `<style>` element is one text, with no
    // element or interpolation in it (spec MARK-4).
    let lists = read("<script>if (a < b) { c(\"</p>\"); }</script>");

    assert_eq!(lists.len(), 2);
    assert_eq!(lists[0].items.len(), 2);
    // An element with `v-pre` holds one text, its own elements of its name counted.
    let lists = read("<div v-pre><div>{{ a }}</div> b</div>\n<p>c</p>");

    assert_eq!(lists[0].items.len(), 2);
    assert_eq!(lists.last().expect("a top level").items.len(), 2);
}

#[test]
fn reads_crlf_and_lf_alike() {
    // Line endings change no form (spec MARK-3).
    assert_eq!(
        compared("<a title=\"a\r\nb\">\r\n  c\r\n</a>", "<a title=\"a\nb\">\n  c\n</a>"),
        (true, true)
    );
    assert_eq!(compared("<pre>a\r\nb</pre>", "<pre>a\nb</pre>"), (true, true));
}

#[test]
fn reads_an_interpolation_to_its_closing_braces_and_a_lone_opening_as_text() {
    // An interpolation runs to the next `}}`, past a `<` (spec MARK-4).
    assert_eq!(top("{{ a<b }} c").len(), 2);
    // A `{{` with no `}}` after it is text.
    assert_eq!(top("a {{ b").len(), 1);
}

#[test]
fn says_why_a_template_cant_be_read() {
    // An element whose end tag never comes, or that an outer element's end tag ends, makes the template
    // unreadable, at its start tag's line (spec READ-4).
    assert_eq!(refused("<div>\n  <span>\n</div>\n"), (2, UNCLOSED));
    assert_eq!(refused("<div>\n  <p>a</p>\n"), (1, UNCLOSED));
    assert_eq!(refused("<textarea>\na"), (1, UNCLOSED));
    // So does an end tag that ends no element, a tag never ended and a comment never closed.
    assert_eq!(refused("<p>a</p>\n</span>\n"), (2, STRAY));
    assert_eq!(refused("<p>\n<a href=\"x>y</a></p>"), (2, UNENDED));
    assert_eq!(refused("<p>a</p>\n<!-- b"), (2, COMMENT));
}

#[test]
fn reads_elements_nested_as_deep_as_the_limit_and_refuses_one_deeper() {
    let nested = |depth: usize| format!("{}{}", "<div>\n".repeat(depth), "</div>\n".repeat(depth));

    // Past a depth of 256, the template can't be read (spec READ-6).
    assert_eq!(read(&nested(256)).len(), 257);
    assert_eq!(refused(&nested(257)), (257, DEEP));
}
```

The built binary's tests, on made-up components. `section` is lines 2 to 8 of a component, 77 tokens;
its start tag and heading are 53 tokens on lines 2 to 6:

```rust path=tests/templates.rs
//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with Vue components,
//! and checks the groups of markup their templates hold, and what is said of a template that is not read
//! (duplication in Vue templates and CSS spec READ-2 to READ-6, MARK-1 to MARK-5, BIG-1 to BIG-4, TELL-1,
//! TELL-3, TELL-5, TRY-1, TRY-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph` with no hand-off file, and reading a stopped run or a document's paths, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, notices, printed};

/// A hand-off file for the checkout, with one stack whose project declares what is given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn declaring(project: &Project, declared: Value) -> String {
    project.hand_off(
        &project.root,
        &["."],
        json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": declared }]),
    )
}

/// The document `duplication` prints with a hand-off file whose project declares what is given.
fn looking(project: &Project, declared: Value) -> Value {
    let hand_off = declaring(project, declared);

    printed(&project.start("duplication", |binary| {
        binary.args(["--hand-off", &hand_off]);
    }))
}

/// The one run of the report `audit` prints with the options given.
fn audited(project: &Project, options: &[&str]) -> Value {
    let report = printed(&project.start("audit", |binary| {
        binary.args(options);
    }));

    report["runs"][0].clone()
}

/// A copy of a group: its file, with its first and last lines.
type Copy<'d> = (&'d str, u64, u64);

/// The groups a document lists, in its order: each one's kind and length, and its copies.
fn groups(document: &Value) -> Vec<(&str, u64, Vec<Copy<'_>>)> {
    document["groups"]
        .as_array()
        .expect("a list of groups")
        .iter()
        .map(|group| {
            (
                group["kind"].as_str().expect("a kind"),
                group["length"].as_u64().expect("a length"),
                group["copies"]
                    .as_array()
                    .expect("a list of copies")
                    .iter()
                    .map(|copy| {
                        (
                            copy["path"].as_str().expect("a path"),
                            copy["startLine"].as_u64().expect("a line"),
                            copy["endLine"].as_u64().expect("a line"),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// The fingerprint of a document's first group.
fn fingerprint(document: &Value) -> String {
    document["groups"][0]["fingerprint"]
        .as_str()
        .expect("a fingerprint")
        .to_owned()
}

/// The notices of a document `duplication` printed of a kind given: each one's file and sentence.
fn said<'d>(document: &'d Value, kind: &str) -> Vec<(&'d str, &'d str)> {
    document["notices"]
        .as_array()
        .expect("a list of notices")
        .iter()
        .filter(|notice| notice["kind"] == json!(kind))
        .map(|notice| {
            (
                notice["file"].as_str().unwrap_or_default(),
                notice["sentence"].as_str().expect("a sentence"),
            )
        })
        .collect()
}

/// The results of a run, in its order: each one's rule and message.
fn results(run: &Value) -> Vec<(&str, &str)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| {
            (
                result["ruleId"].as_str().expect("a rule"),
                result["message"]["text"].as_str().expect("a message"),
            )
        })
        .collect()
}

/// The notices of a run of a kind given, as `audit` prints them: each one's file and sentence.
fn notified<'r>(run: &'r Value, kind: &str) -> Vec<(&'r str, &'r str)> {
    run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .filter(|notice| notice["descriptor"]["id"] == json!(kind))
        .map(|notice| {
            (
                notice["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    .as_str()
                    .unwrap_or_default(),
                notice["message"]["text"].as_str().expect("a sentence"),
            )
        })
        .collect()
}

/// A Vue component whose template holds the markup given, from line 2.
fn component(markup: &str) -> String {
    format!("<template>\n{markup}</template>\n")
}

/// A section of the view given, lines 2 to 8 of a component: one element of 77 tokens, whose classes, id
/// and test hook carry the view's name. Its start tag and heading are 53 tokens on lines 2 to 6.
fn section(view: &str) -> String {
    format!(
        "  <section v-for=\"group in groups\" :key=\"group.id\" class=\"{view}-section\" id=\"{view}\">\n    \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">\n      {{{{ group.title }}}}\n      \
         <span class=\"{view}-count\">{{{{ format(group.count) }}}}</span>\n    </h2>\n    \
         <p v-if=\"group.late\" class=\"{view}-note\"><app-icon icon=\"clock\" /> Late</p>\n  </section>\n"
    )
}

/// The section of the view given, re-indented and rewrapped, lines 2 to 14 of a component.
fn rewrapped(view: &str) -> String {
    format!(
        "      <section\n        v-for=\"group  in  groups\"\n        :key=\"group.id\"\n        \
         class=\"{view}-section\"\n        id=\"{view}\"\n      >\n        \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">{{{{group.title}}}}\n          \
         <span class=\"{view}-count\">{{{{format(group.count)}}}}</span></h2>\n        \
         <p v-if=\"group.late\" class=\"{view}-note\">\n          <app-icon icon=\"clock\"/>\n          Late\n        \
         </p>\n      </section>\n"
    )
}

#[test]
fn finds_sections_that_differ_only_in_free_attributes_as_one_group() {
    let project = Project::new("templates-found");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 60 }));

    // Classes, ids and test hooks may differ; the element is one item of the top level, and the runs
    // inside it are hidden behind it (spec MARK-1 to MARK-3, BIG-1, BIG-4, TELL-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 60 }))),
        [(
            "markup",
            1,
            vec![("src/ExtrasView.vue", 2, 8), ("src/SetsView.vue", 2, 8)]
        )]
    );
    assert_eq!(
        results(&audited(&project, &["--hand-off", &hand_off]))
            .into_iter()
            .filter(|(rule, _)| *rule == "duplication")
            .collect::<Vec<(&str, &str)>>(),
        [(
            "duplication",
            "2 copies of one markup item, 7 lines (77 tokens): `src/ExtrasView.vue` lines 2–8, `src/SetsView.vue` \
             lines 2–8."
        )]
    );
}

#[test]
fn finds_no_sections_that_differ_in_anything_but_free_attributes() {
    let project = Project::new("templates-not-found");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write(
            "src/IconView.vue",
            &component(&section("icon").replace("icon=\"clock\"", "icon=\"bell\"")),
        )
        .write(
            "src/BoundView.vue",
            &component(&section("bound").replace("group.late", "group.early")),
        )
        .write(
            "src/TextView.vue",
            &component(&section("text").replace("Late", "Early")),
        )
        .write(
            "src/ShownView.vue",
            &component(&section("shown").replace("format(group.count)", "group.count")),
        )
        .write(
            "src/BareView.vue",
            &component(&section("bare").replace(" id=\"bare\"", "")),
        )
        .commit();

    // A static value that is not free, a directive's expression, a text, an interpolation, or a free
    // attribute in one copy only, each tells the sections apart (spec MARK-2 to MARK-4).
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 60 }))), []);
}

#[test]
fn finds_a_run_of_a_start_tag_and_its_first_children_where_a_later_child_differs() {
    let project = Project::new("templates-run");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write(
            "src/ExtrasView.vue",
            &component(&section("extras").replace("Late", "Early")),
        )
        .commit();

    // The section's start tag and its heading are a run of its list, though its paragraph differs (spec
    // MARK-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 50 }))),
        [(
            "markup",
            2,
            vec![("src/ExtrasView.vue", 2, 6), ("src/SetsView.vue", 2, 6)]
        )]
    );
}

#[test]
fn finds_the_same_markup_reindented_and_rewrapped_with_one_fingerprint() {
    let alike = Project::new("templates-alike");
    let rewrapped_project = Project::new("templates-rewrapped");

    alike
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();
    rewrapped_project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&rewrapped("extras")))
        .commit();

    let document = looking(&rewrapped_project, json!({ "duplicationMinimum": 60 }));

    // White space between nodes, indentation and line breaks are not compared (spec MARK-1, MARK-3,
    // MARK-4, TELL-3).
    assert_eq!(
        groups(&document),
        [(
            "markup",
            1,
            vec![("src/ExtrasView.vue", 2, 14), ("src/SetsView.vue", 2, 8)]
        )]
    );
    assert_eq!(
        fingerprint(&document),
        fingerprint(&looking(&alike, json!({ "duplicationMinimum": 60 })))
    );
}

#[test]
fn finds_no_group_in_shared_components_used_with_their_own_labels_and_bindings() {
    let project = Project::new("templates-shared-components");

    project
        .write(
            "src/ProfileForm.vue",
            &component(
                "  <form class=\"profile-form\" @submit.prevent=\"save\">\n    \
                 <app-field label=\"Name\" v-model=\"form.name\" :size=\"12\" />\n    \
                 <app-field label=\"Email\" v-model=\"form.email\" :size=\"24\" />\n    \
                 <app-field label=\"Phone\" v-model=\"form.phone\" :size=\"16\" />\n  </form>\n",
            ),
        )
        .write(
            "src/AccountForm.vue",
            &component(
                "  <form class=\"account-form\" @submit.prevent=\"save\">\n    \
                 <app-field label=\"Login\" v-model=\"form.login\" :size=\"10\" />\n    \
                 <app-field label=\"Password\" v-model=\"form.password\" :size=\"20\" />\n    \
                 <app-field label=\"Recovery\" v-model=\"form.recovery\" :size=\"30\" />\n  </form>\n",
            ),
        )
        .commit();

    // The same components with their own labels and bindings are no copy (spec MARK-3).
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 20 }))), []);
}

#[test]
fn names_a_template_in_another_language_and_passes_over_one_with_a_src() {
    let project = Project::new("templates-languages");

    project
        .write(
            "src/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/Linked.vue", "<template src=\"./linked.html\"></template>\n")
        .write(
            "src/Html.vue",
            &format!("<template lang=\"html\">\n{}</template>\n", section("html")),
        )
        .write("src/Plain.vue", &component(&section("plain")))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 60 }));

    // The `pug` template is named and not read; the one with a `src` gets no notice; one in `html` is
    // read as plain markup (spec READ-3).
    assert_eq!(
        said(&document, "vue-block-not-read"),
        [(
            "src/Pug.vue",
            "The template block on line 1 is in the language `pug`, which the analyzer does not read, so it is \
             not looked at for duplication."
        )]
    );
    assert_eq!(
        groups(&document),
        [("markup", 1, vec![("src/Html.vue", 2, 8), ("src/Plain.vue", 2, 8)])]
    );
}

#[test]
fn names_a_template_it_cannot_read_and_keeps_the_components_other_findings() {
    let script = "<script lang=\"ts\">\nexport const unused = 1;\n\nexport function total(items: number[]) {\n  \
                  const sum = items.reduce((all, item) => all + item, 0);\n  const tax = sum * 0.2;\n  \
                  console.log(sum, tax);\n  return sum + tax;\n}\n</script>\n";
    let broken = format!("<template>\n  <div>\n    <span>\n  </div>\n</template>\n\n{script}");
    let fixed = format!("<template>\n  <div>\n    <span></span>\n  </div>\n</template>\n\n{script}");
    let run = |name: &str, first: &str| {
        let project = Project::new(name);

        project
            .write("package.json", "{ \"name\": \"views\" }\n")
            .write("src/First.vue", first)
            .write("src/Second.vue", script)
            .commit();

        let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

        audited(&project, &["--hand-off", &hand_off])
    };
    let broken_run = run("templates-broken", &broken);
    let fixed_run = run("templates-fixed", &fixed);

    // The run goes on, and the component's dead-code and script duplication findings are what they are
    // with the template fixed (spec READ-4).
    assert_eq!(results(&broken_run), results(&fixed_run));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "duplication"));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "unused-file"));
    assert_eq!(
        notified(&broken_run, "duplication-block-not-read"),
        [(
            "src/First.vue",
            "The template block on line 1 can't be read from line 3, where an element is opened and never closed, \
             so it is not looked at for duplication."
        )]
    );
}

#[test]
fn names_no_template_in_graph_or_where_no_duplication_is_looked_for() {
    let project = Project::new("templates-graph");

    project
        .write(
            "src/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/Broken.vue", &component("  <div>\n"))
        .commit();

    let looked = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let not_looked = declaring(&project, json!({}));
    let graph = |hand_off: &str| {
        printed(&project.run(|binary| {
            binary.args(["--hand-off", hand_off]);
        }))
    };
    let looked_graph = graph(&looked);

    // `graph` prints the same with duplication looked for and without, and no notice of a template
    // (spec READ-3, READ-5).
    assert_eq!(looked_graph, graph(&not_looked));
    assert!(!notices(&looked_graph).contains(&"vue-block-not-read"));
    assert!(!notices(&looked_graph).contains(&"duplication-block-not-read"));

    // With no `duplicationMinimum`, no template is read or named.
    let run = audited(&project, &["--hand-off", &not_looked]);

    assert_eq!(notified(&run, "vue-block-not-read"), []);
    assert_eq!(notified(&run, "duplication-block-not-read"), []);
}

#[test]
fn names_a_template_nested_past_the_limit_and_reads_one_nested_to_it() {
    let project = Project::new("templates-deep");
    let nested = |depth: usize| component(&format!("{}{}", "<div>\n".repeat(depth), "</div>\n".repeat(depth)));

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .write("src/Deep.vue", &nested(257))
        .write("src/Deepest.vue", &nested(256))
        .commit();

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 60 }));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // The built binary reads elements nested as deep as the limit allows, names the one nested deeper,
    // and goes on (spec READ-4, READ-6).
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [(
            "src/Deep.vue",
            "The template block on line 1 can't be read from line 258, where elements nest more than 256 deep, so \
             it is not looked at for duplication."
        )]
    );
    assert_eq!(
        results(&run).iter().filter(|(rule, _)| *rule == "duplication").count(),
        1
    );
}

#[test]
fn finds_the_same_groups_in_templates_with_crlf_and_with_lf() {
    let lf = Project::new("templates-lf");
    let crlf = Project::new("templates-crlf");
    let first = component(&section("sets"));
    let second = component(&section("extras"));

    lf.write("src/SetsView.vue", &first)
        .write("src/ExtrasView.vue", &second)
        .commit();
    crlf.write("src/SetsView.vue", &first.replace('\n', "\r\n"))
        .write("src/ExtrasView.vue", &second.replace('\n', "\r\n"))
        .commit();

    let lf_document = looking(&lf, json!({ "duplicationMinimum": 60 }));
    let crlf_document = looking(&crlf, json!({ "duplicationMinimum": 60 }));

    // Line endings change neither the groups nor their fingerprints (spec MARK-3; duplication spec
    // DUP-5).
    assert_eq!(groups(&lf_document), groups(&crlf_document));
    assert_eq!(fingerprint(&lf_document), fingerprint(&crlf_document));
    assert_eq!(groups(&lf_document).len(), 1);
}

#[test]
fn reads_and_names_no_template_of_a_generated_component() {
    let project = Project::new("templates-generated");

    project
        .write(
            "src/generated/Pug.vue",
            "<template lang=\"pug\">\n  section.a {{ b }}\n</template>\n",
        )
        .write("src/generated/Broken.vue", &component("  <div>\n"))
        .write("src/generated/SetsView.vue", &component(&section("sets")))
        .write("src/generated/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let document = looking(
        &project,
        json!({ "duplicationMinimum": 60, "generated": ["src/generated/**"] }),
    );

    // Runs of markup are never looked for in a generated file, so its templates are neither named nor
    // copies (spec READ-2, READ-3).
    assert_eq!(said(&document, "vue-block-not-read"), []);
    assert_eq!(said(&document, "duplication-block-not-read"), []);
    assert_eq!(groups(&document), []);
}

#[test]
fn lists_groups_of_markup_with_groups_of_every_other_kind() {
    let project = Project::new("templates-all-kinds");
    let body = "  const total = items.reduce((sum, item) => sum + item.price, 0);\n  const tax = total * 0.2;\n  \
                console.log(total, tax);\n  return total + tax;\n";
    let settings = "  retries: 3,\n  timeout: 500,\n  backoff: \"linear\",\n";
    let rules = ".a {\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}\n";

    project
        .write("src/a.ts", &format!("export function a(items) {{\n{body}}}\n"))
        .write("src/b.ts", &format!("export function b(items) {{\n{body}}}\n"))
        .write(
            "src/c.ts",
            &format!("export const c = {{\n  name: \"c\",\n{settings}}};\n"),
        )
        .write("src/d.ts", &format!("export const d = {{\n  id: 4,\n{settings}}};\n"))
        .write("src/one.css", rules)
        .write("src/two.css", rules)
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let mut kinds: Vec<&str> = groups(&document).into_iter().map(|(kind, ..)| kind).collect();

    kinds.sort_unstable();
    kinds.dedup();

    // The command lists every kind, each with its kind and length (spec TELL-5).
    assert_eq!(kinds, ["markup", "properties", "rules", "statements"]);
}

#[test]
fn keeps_a_group_of_markup_accepted_when_a_copys_classes_change() {
    let project = Project::new("templates-accepted");
    let edited = Project::new("templates-accepted-edited");

    project
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("extras")))
        .commit();
    edited
        .write("src/SetsView.vue", &component(&section("sets")))
        .write("src/ExtrasView.vue", &component(&section("renamed")))
        .commit();

    let accepted = format!(
        "{}/2",
        fingerprint(&looking(&project, json!({ "duplicationMinimum": 60 })))
    );
    let document = looking(
        &edited,
        json!({ "duplicationMinimum": 60, "duplicationAccepted": [accepted] }),
    );

    // Free attributes' values are not in the fingerprint, so the group stays accepted, and is not listed
    // (spec TELL-3).
    assert_eq!(document["groups"], json!([]));
    assert!(!notices(&document).contains(&"accepted-group-not-found"));
}
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --no-fail-fast --test templates --bins
```

Expected: FAIL. `--test templates` names no target until `Cargo.toml` registers it; registered, no
group of markup is found and no template is named in a notice.

- [ ] **Step 3: Write the code**

Register the tests:

```toml edit path=Cargo.toml
<<<<<<< find
[[test]]
name = "rules-base"
path = "tests/rules-base.rs"
=======
[[test]]
name = "rules-base"
path = "tests/rules-base.rs"

[[test]]
name = "templates"
path = "tests/templates.rs"
>>>>>>> replace
```

The kind `markup`, and the form writer moved from `styles`, with `fed` made public for the reader:

```rust edit path=src/forms.rs
<<<<<<< find
    /// block (duplication in Vue templates and CSS spec RULE-1).
    Rules,
}

=======
    /// block (duplication in Vue templates and CSS spec RULE-1).
    Rules,
    /// A markup list of a Vue template: its top-level nodes, or an element's start tag and its child
    /// nodes (duplication in Vue templates and CSS spec MARK-1).
    Markup,
}

>>>>>>> replace
<<<<<<< find
            Self::Children => "children",
            Self::Rules => "rules",
        }
    }
=======
            Self::Children => "children",
            Self::Rules => "rules",
            Self::Markup => "markup",
        }
    }
>>>>>>> replace
<<<<<<< find
            Self::Children => "JSX child",
            Self::Rules => "CSS rule",
        }
    }
=======
            Self::Children => "JSX child",
            Self::Rules => "CSS rule",
            Self::Markup => "markup item",
        }
    }
>>>>>>> replace
<<<<<<< find
            Self::Children => "JSX children",
            Self::Rules => "CSS rules",
        }
    }
=======
            Self::Children => "JSX children",
            Self::Rules => "CSS rules",
            Self::Markup => "markup items",
        }
    }
>>>>>>> replace
<<<<<<< find

/// A text with every line ending a line feed, so a checkout's line endings change no form (spec DUP-5).
fn fed(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}
=======

/// A text with every line ending a line feed, so a checkout's line endings change no form (spec DUP-5).
pub fn fed(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}
>>>>>>> replace
<<<<<<< find

    digest(&text)
}

=======

    digest(&text)
}

/// What a form of markup or CSS holds in place of a free part (duplication in Vue templates and CSS spec
/// TELL-3).
const MARK: u8 = b'*';

/// A form of markup or CSS as it is written: with each free part as the mark, and exactly (duplication in
/// Vue templates and CSS spec TELL-2, TELL-3).
#[derive(Debug, Default)]
pub struct Form {
    /// The form with each free part as the mark, which the digest is made from.
    pub loose: Vec<u8>,
    /// The form with nothing loosened, which the exact digest is made from.
    pub exact: Vec<u8>,
}

impl Form {
    /// Writes a sign of the form's structure to both.
    pub fn sign(&mut self, sign: u8) {
        self.loose.push(sign);
        self.exact.push(sign);
    }

    /// Writes a part that is compared as it is to both.
    pub fn part(&mut self, part: &str) {
        write(&mut self.loose, part);
        write(&mut self.exact, part);
    }

    /// Writes a free part: the mark to the loose form, and the part to the exact.
    pub fn free(&mut self, part: &str) {
        self.loose.push(MARK);
        write(&mut self.exact, part);
    }

    /// Writes another form after this one.
    pub fn append(&mut self, other: &Self) {
        self.loose.extend_from_slice(&other.loose);
        self.exact.extend_from_slice(&other.exact);
    }
}

/// Writes a part of a form: its length in bytes, `:`, and its text. Signs and the mark are never
/// digits, so nothing written after a part can be read as part of it.
fn write(form: &mut Vec<u8>, part: &str) {
    form.extend_from_slice(part.len().to_string().as_bytes());
    form.push(b':');
    form.extend_from_slice(part.as_bytes());
}

>>>>>>> replace
```

`styles` takes the form writer from `forms`:

```rust edit path=src/styles.rs
<<<<<<< find
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
=======
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST, Form, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
>>>>>>> replace
<<<<<<< find
/// The at-rules that never join a run.
const ALONE: [&str; 3] = ["import", "charset", "namespace"];

/// What a form holds in place of a free part (spec TELL-3).
const MARK: u8 = b'*';

/// Why a block was never closed.
=======
/// The at-rules that never join a run.
const ALONE: [&str; 3] = ["import", "charset", "namespace"];

/// Why a block was never closed.
>>>>>>> replace
<<<<<<< find
}

/// A form as it is written: with each free part as the mark, and exactly.
#[derive(Debug, Default)]
struct Form {
    /// The form with each free part as the mark, which the digest is made from.
    loose: Vec<u8>,
    /// The form with nothing loosened, which the exact digest is made from.
    exact: Vec<u8>,
}

impl Form {
    /// Writes a sign of the form's structure to both.
    fn sign(&mut self, sign: u8) {
        self.loose.push(sign);
        self.exact.push(sign);
    }

    /// Writes a part that is compared as it is to both.
    fn part(&mut self, part: &str) {
        write(&mut self.loose, part);
        write(&mut self.exact, part);
    }

    /// Writes a free part: the mark to the loose form, and the part to the exact.
    fn free(&mut self, part: &str) {
        self.loose.push(MARK);
        write(&mut self.exact, part);
    }

    /// Writes another form after this one.
    fn append(&mut self, other: &Self) {
        self.loose.extend_from_slice(&other.loose);
        self.exact.extend_from_slice(&other.exact);
    }
}

/// Writes a part of a form: its length in bytes, `:`, and its text. Signs and the mark are never
/// digits, so nothing written after a part can be read as part of it.
fn write(form: &mut Vec<u8>, part: &str) {
    form.extend_from_slice(part.len().to_string().as_bytes());
    form.push(b':');
    form.extend_from_slice(part.as_bytes());
}

/// A rule as its list holds it: its form, whether it can join a run, and the place of its last token.
type Rule = (Form, bool, usize);
=======
}

/// A rule as its list holds it: its form, whether it can join a run, and the place of its last token.
type Rule = (Form, bool, usize);
>>>>>>> replace
```

The reader:

```rust path=src/markup.rs
//! Vue template markup, read for duplication: a template's text split into its markup lists, each node
//! with the digests of its form, its size and its place (duplication in Vue templates and CSS spec
//! READ-4, READ-6, MARK-1 to MARK-4, BIG-1, TELL-2, TELL-3).
//!
//! A copy is a run of markup of one markup list: a template's top-level nodes, or an element's start tag
//! followed by its child nodes. A node is an element, a text or an interpolation (`{{ … }}`); a comment,
//! and a text of white space only, are none. The reader is the analyzer's own and small, and reads what
//! Vue's template compiler reads: a void element with or without `/>`, and any element closed by its end
//! tag or by `/>`. An element never closed, an end tag that closes none, a tag or a comment never ended,
//! and elements nested past the limit make a template unreadable. It keeps the elements it is inside on a
//! stack of its own, and never recurses.
//!
//! A node's form is written as the reader meets it, as a stylesheet's rules are (`forms::Form`). The value
//! of a free attribute, `class`, `id` or one whose name begins with `data-`, is free: the digest holds a
//! mark in its place, and the exact form holds it collapsed (spec MARK-3, TELL-2, TELL-3).

use crate::forms::{self, Form, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::styles::Unreadable;

/// How deep elements may nest before a template can't be read (spec READ-6).
const DEPTH: usize = 256;

/// The elements that have no end tag, as Vue's compiler knows them.
const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
];

/// The elements whose content is one text, with no element, interpolation or directive in it (spec
/// MARK-4).
const RAW: [&str; 4] = ["textarea", "title", "script", "style"];

/// The elements inside which a text's white space is kept (spec MARK-4).
const KEPT: [&str; 2] = ["pre", "textarea"];

/// JavaScript's punctuators of more than one character, the longest first, as its lexer reads them (spec
/// BIG-1).
const PUNCTUATORS: [&str; 33] = [
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=", "<=", ">=", "&&",
    "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "**", "<<", ">>",
];

/// Why an element can't be read.
const UNCLOSED: &str = "an element is opened and never closed";

/// Why an end tag can't be read.
const STRAY: &str = "an end tag closes no element";

/// Why a tag can't be read.
const UNENDED: &str = "a tag is opened and never ended";

/// Why a comment can't be read.
const COMMENT: &str = "a comment is opened and never closed";

/// Why elements nest too deep.
const DEEP: &str = "elements nest more than 256 deep";

/// The markup lists of a template's text, each element's list before the list that holds it and the top
/// level last, each node with its digests, its size and its place; or why the text can't be read (spec
/// READ-4, READ-6, MARK-1 to MARK-4, BIG-1).
pub fn lists(text: &str) -> Result<Vec<List>, Unreadable> {
    let mut reader = Reader {
        text,
        at: 0,
        lines: Lines::of(text),
        tokens: Vec::new(),
        lists: Vec::new(),
        open: vec![Open::default()],
    };

    while reader.at < text.len() {
        reader.next()?;
    }

    if let [_, .., innermost] = reader.open.as_slice() {
        return Err(Unreadable {
            line: innermost.line,
            why: UNCLOSED,
        });
    }

    let top = reader.open.pop().unwrap_or_default();

    reader.lists.push(List {
        kind: ListKind::Markup,
        items: top.items,
    });

    Ok(reader.lists)
}

/// An element the reader is inside, with what it has read of it; the template's top level is the first.
#[derive(Debug, Default)]
struct Open {
    /// Its tag's name, as written.
    name: String,
    /// The line its start tag begins on.
    line: usize,
    /// The place of its first token, its start tag's `<`.
    first: usize,
    /// Its start tag's form.
    tag: Form,
    /// Its child nodes' forms, end to end.
    children: Form,
    /// Its list: its start tag, then its child nodes.
    items: Vec<Item>,
    /// Whether its texts' white space is kept: inside a `<pre>` or a `<textarea>`.
    kept: bool,
}

/// A start tag as the reader read it.
struct Tag {
    /// Its name, as written.
    name: String,
    /// Its form.
    form: Form,
    /// Whether it ends with `/>`.
    closed: bool,
    /// Whether it holds `v-pre`.
    verbatim: bool,
}

/// What the nodes of one template are read from.
struct Reader<'t> {
    /// The template's text.
    text: &'t str,
    /// The place it has read to.
    at: usize,
    /// Where its lines begin.
    lines: Lines<'t>,
    /// The first byte, and the byte after the last, of each token read so far (spec BIG-1).
    tokens: Vec<(usize, usize)>,
    /// The lists of the elements ended so far.
    lists: Vec<List>,
    /// The elements it is inside, the template's top level first.
    open: Vec<Open>,
}

impl Reader<'_> {
    /// Reads the comment, the tag or the text at the place.
    fn next(&mut self) -> Result<(), Unreadable> {
        let rest = &self.text.as_bytes()[self.at..];

        if rest.starts_with(b"<!--") {
            return self.comment();
        }

        if !self.tag_begins(self.at) {
            self.texts();

            return Ok(());
        }

        match rest.get(1) {
            Some(b'/') if rest.get(2).is_some_and(u8::is_ascii_alphabetic) => self.end_tag(),
            Some(byte) if byte.is_ascii_alphabetic() => self.start_tag(),
            // Any other `<!…>`, `<?…>` or `</…>` is passed over, as HTML passes one over.
            _ => {
                self.at = self.find(self.at, b">").map_or(self.text.len(), |end| end + 1);

                Ok(())
            }
        }
    }

    /// Whether a tag or a comment begins at a place: a `<` before a letter, `/`, `!` or `?`.
    fn tag_begins(&self, at: usize) -> bool {
        let bytes = self.text.as_bytes();

        bytes.get(at) == Some(&b'<')
            && bytes
                .get(at + 1)
                .is_some_and(|byte| byte.is_ascii_alphabetic() || b"/!?".contains(byte))
    }

    /// Where the bytes given next occur, at or after a place.
    fn find(&self, from: usize, needle: &[u8]) -> Option<usize> {
        self.text.as_bytes()[from.min(self.text.len())..]
            .windows(needle.len())
            .position(|window| window == needle)
            .map(|found| from + found)
    }

    /// The line a byte lies on, counted from one.
    fn line(&self, offset: usize) -> usize {
        self.lines.at(u32::try_from(offset).unwrap_or(u32::MAX))
    }

    /// Why the text can't be read, from the line of a byte.
    fn unreadable(&self, offset: usize, why: &'static str) -> Unreadable {
        Unreadable {
            line: self.line(offset),
            why,
        }
    }

    /// Passes over a comment, which is no node (spec MARK-1).
    fn comment(&mut self) -> Result<(), Unreadable> {
        let end = self
            .find(self.at + 4, b"-->")
            .ok_or_else(|| self.unreadable(self.at, COMMENT))?;

        self.at = end + 3;

        Ok(())
    }

    /// Reads the text up to the next tag or comment: its texts and its interpolations, each a node. An
    /// interpolation runs to the next `}}`, as Vue's compiler reads one; a `{{` with none after it is text
    /// (spec MARK-4).
    fn texts(&mut self) {
        let bytes = self.text.as_bytes();
        let mut from = self.at;
        let mut at = self.at;

        while at < bytes.len() && !self.tag_begins(at) {
            if bytes[at..].starts_with(b"{{")
                && let Some(close) = self.find(at + 2, b"}}")
            {
                self.text(from, at);
                self.interpolation(at, close);
                at = close + 2;
                from = at;
            } else {
                at += 1;
            }
        }

        self.text(from, at);
        self.at = at;
    }

    /// Reads the text from `from` up to `to` as a node, where it holds more than white space: compared
    /// collapsed, or as written inside a `<pre>` or a `<textarea>`, with a token for each word (spec
    /// MARK-4, BIG-1).
    fn text(&mut self, from: usize, to: usize) {
        let source = self.text;
        let text = source.get(from..to).unwrap_or_default();

        if text.trim_ascii().is_empty() {
            return;
        }

        let kept = self.open.last().is_some_and(|open| open.kept);
        let first = self.tokens.len();
        let mut form = Form::default();

        self.words(from, to);
        form.sign(b't');
        form.part(&if kept { forms::fed(text) } else { collapsed(text) });
        self.node(&form, first);
    }

    /// Reads the interpolation whose `{{` is at `open` and whose `}}` is at `close`: its expression,
    /// compared collapsed, with its tokens as a lexer splits them (spec MARK-4, BIG-1).
    fn interpolation(&mut self, open: usize, close: usize) {
        let source = self.text;
        let first = self.tokens.len();
        let mut form = Form::default();

        self.tokens.push((open, open + 2));
        self.lexed(open + 2, close);
        self.tokens.push((close, close + 2));
        form.sign(b'i');
        form.part(&collapsed(source.get(open + 2..close).unwrap_or_default()));
        self.node(&form, first);
    }

    /// Reads the start tag at the place, and the element it begins: one with no end tag is ended there,
    /// one whose content is one text is read to its end tag, and the reader goes inside any other (spec
    /// MARK-2 to MARK-4, READ-6).
    fn start_tag(&mut self) -> Result<(), Unreadable> {
        let start = self.at;
        let first = self.tokens.len();
        let tag = self.tag()?;
        let kept = self.open.last().is_some_and(|open| open.kept) || KEPT.contains(&tag.name.as_str());
        let mut open = Open {
            name: tag.name,
            line: self.line(start),
            first,
            tag: tag.form,
            kept,
            ..Open::default()
        };

        // The elements already open, and the template's top level.
        if self.open.len() > DEPTH {
            return Err(self.unreadable(start, DEEP));
        }

        // Its start tag is the first item of its list.
        open.items.push(self.item(&open.tag, first, self.tokens.len() - 1));

        if tag.closed || VOID.contains(&open.name.as_str()) {
            self.close(open);

            return Ok(());
        }

        if tag.verbatim || RAW.contains(&open.name.as_str()) {
            return self.raw(open, tag.verbatim);
        }

        self.open.push(open);

        Ok(())
    }

    /// Reads a start tag from its `<` to its `>` or `/>`, a token for each part, and writes its form.
    fn tag(&mut self) -> Result<Tag, Unreadable> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;
        let mut form = Form::default();
        let mut verbatim = false;

        self.tokens.push((start, start + 1));
        self.at += 1;

        let name = self.name();

        form.sign(b'<');
        form.part(&name);

        loop {
            while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                self.at += 1;
            }

            match bytes.get(self.at) {
                None => return Err(self.unreadable(start, UNENDED)),
                Some(b'>') => {
                    self.tokens.push((self.at, self.at + 1));
                    self.at += 1;
                    form.sign(b'>');

                    return Ok(Tag {
                        name,
                        form,
                        closed: false,
                        verbatim,
                    });
                }
                Some(b'/') if bytes.get(self.at + 1) == Some(&b'>') => {
                    self.tokens.push((self.at, self.at + 2));
                    self.at += 2;
                    form.sign(b'>');

                    return Ok(Tag {
                        name,
                        form,
                        closed: true,
                        verbatim,
                    });
                }
                Some(b'/') => self.at += 1,
                Some(_) => {
                    verbatim |= self
                        .attribute(&mut form)
                        .ok_or_else(|| self.unreadable(start, UNENDED))?;
                }
            }
        }
    }

    /// Reads a tag's name, up to white space, `/` or `>`, with its token, and gives it as written.
    fn name(&mut self) -> String {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>".contains(byte))
        {
            self.at += 1;
        }

        self.tokens.push((start, self.at));

        source.get(start..self.at).unwrap_or_default().to_owned()
    }

    /// Reads one attribute of a start tag, with its tokens, and writes it to the tag's form: a free
    /// attribute with its value free, a directive with its expression collapsed, and any other attribute
    /// as written. Gives whether it is `v-pre`; none where a quoted value is never closed (spec MARK-2,
    /// MARK-3, BIG-1).
    fn attribute(&mut self, form: &mut Form) -> Option<bool> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;

        // The name's first byte is its own, even an `=`, as HTML reads one.
        self.at += 1;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>=".contains(byte))
        {
            self.at += 1;
        }

        let name = source.get(start..self.at).unwrap_or_default();
        let mut after = self.at;

        self.tokens.push((start, self.at));

        while bytes.get(after).is_some_and(u8::is_ascii_whitespace) {
            after += 1;
        }

        let value = if bytes.get(after) == Some(&b'=') {
            self.tokens.push((after, after + 1));
            self.at = after + 1;

            while bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
                self.at += 1;
            }

            Some(self.value()?)
        } else {
            None
        };
        let written = value.map(|(from, to)| source.get(from..to).unwrap_or_default());

        if name.starts_with("v-") || name.starts_with([':', '@', '#']) {
            if let Some((from, to)) = value {
                self.lexed(from, to);
            }

            form.sign(b'd');
            form.part(name);

            match written {
                Some(expression) => {
                    form.sign(b'=');
                    form.part(&collapsed(expression));
                }
                None => form.sign(b'.'),
            }
        } else if name == "class" || name == "id" || name.starts_with("data-") {
            self.tokens.extend(value);
            form.sign(b'f');
            form.part(name);
            form.free(&collapsed(written.unwrap_or_default()));
        } else {
            self.tokens.extend(value);
            form.sign(b'a');
            form.part(name);

            match written {
                Some(value) => {
                    form.sign(b'=');
                    form.part(&forms::fed(value));
                }
                None => form.sign(b'.'),
            }
        }

        Some(name == "v-pre")
    }

    /// Reads an attribute's value, quoted or not, and gives where it lies, its quotes left out; none where
    /// a quote is never closed.
    fn value(&mut self) -> Option<(usize, usize)> {
        let bytes = self.text.as_bytes();

        if let Some(&quote @ (b'"' | b'\'')) = bytes.get(self.at) {
            let close = self.find(self.at + 1, &[quote])?;
            let span = (self.at + 1, close);

            self.at = close + 1;

            return Some(span);
        }

        let start = self.at;

        while bytes
            .get(self.at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && *byte != b'>')
        {
            self.at += 1;
        }

        Some((start, self.at))
    }

    /// Reads the content of an element that is one text, up to its end tag, and ends the element: a
    /// `<textarea>`, `<title>`, `<script>` or `<style>` element, or one with `v-pre`, in which elements of
    /// its own name are counted (spec MARK-4).
    fn raw(&mut self, open: Open, verbatim: bool) -> Result<(), Unreadable> {
        let end = self.end_of(&open.name, verbatim).ok_or(Unreadable {
            line: open.line,
            why: UNCLOSED,
        })?;
        let from = self.at;

        self.open.push(open);
        self.text(from, end);
        self.at = end;

        self.end_tag()
    }

    /// Where the end tag of the element of the name given begins, from the place on; with `nested`, past
    /// as many end tags of its name as start tags of its name not ended with `/>` come first.
    fn end_of(&self, name: &str, nested: bool) -> Option<usize> {
        let bytes = self.text.as_bytes();
        let named = |at: usize| {
            bytes
                .get(at..at + name.len())
                .is_some_and(|found| found.eq_ignore_ascii_case(name.as_bytes()))
                && bytes
                    .get(at + name.len())
                    .is_none_or(|byte| byte.is_ascii_whitespace() || b"/>".contains(byte))
        };
        let mut depth = 0_usize;
        let mut at = self.at;

        while let Some(found) = self.find(at, b"<") {
            if bytes.get(found + 1) == Some(&b'/') && named(found + 2) {
                if depth == 0 {
                    return Some(found);
                }

                depth -= 1;
            } else if nested && named(found + 1) && self.find(found, b">").is_some_and(|end| bytes[end - 1] != b'/') {
                depth += 1;
            }

            at = found + 1;
        }

        None
    }

    /// Reads the end tag at the place, which ends the innermost element where the names match in any case,
    /// as Vue's compiler matches them. A void element's end tag is passed over; one that ends an element
    /// outside the innermost, or none, makes the template unreadable (spec READ-4).
    fn end_tag(&mut self) -> Result<(), Unreadable> {
        let source = self.text;
        let bytes = source.as_bytes();
        let start = self.at;
        let mut at = start + 2;

        while bytes
            .get(at)
            .is_some_and(|byte| !byte.is_ascii_whitespace() && !b"/>".contains(byte))
        {
            at += 1;
        }

        let name = source.get(start + 2..at).unwrap_or_default();
        let close = self.find(at, b">").ok_or_else(|| self.unreadable(start, UNENDED))?;

        self.at = close + 1;

        if VOID.contains(&name) {
            return Ok(());
        }

        let innermost = self.open.len() - 1;

        match self
            .open
            .iter()
            .skip(1)
            .rposition(|open| open.name.eq_ignore_ascii_case(name))
        {
            Some(found) if found + 1 == innermost => {
                self.tokens.push((start, start + 2));
                self.tokens.push((start + 2, at));
                self.tokens.push((close, close + 1));

                if let Some(open) = self.open.pop() {
                    self.close(open);
                }

                Ok(())
            }
            Some(_) => Err(Unreadable {
                line: self.open[innermost].line,
                why: UNCLOSED,
            }),
            None => Err(self.unreadable(start, STRAY)),
        }
    }

    /// Ends an element whose tokens run from its first to the last read: its list is added, and it is a
    /// node of the element it is in (spec MARK-4).
    fn close(&mut self, open: Open) {
        let mut form = Form::default();

        form.sign(b'E');
        form.append(&open.tag);
        form.append(&open.children);
        form.sign(b'/');
        self.lists.push(List {
            kind: ListKind::Markup,
            items: open.items,
        });
        self.node(&form, open.first);
    }

    /// Adds the node whose tokens run from `first` to the last read to the list of the element it is in.
    fn node(&mut self, form: &Form, first: usize) {
        let item = self.item(form, first, self.tokens.len() - 1);

        if let Some(open) = self.open.last_mut() {
            open.items.push(item);
            open.children.append(form);
        }
    }

    /// Adds a token for each word of the text from `from` up to `to`, a word being what lies between runs
    /// of white space (spec BIG-1).
    fn words(&mut self, from: usize, to: usize) {
        let bytes = self.text.as_bytes();
        let mut at = from;

        while at < to {
            let start = at;

            while at < to && !bytes[at].is_ascii_whitespace() {
                at += 1;
            }

            if at > start {
                self.tokens.push((start, at));
            }

            while at < to && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
        }
    }

    /// Adds the tokens of a directive's or an interpolation's expression, from `from` up to `to`, as
    /// JavaScript's lexer splits them: names, numbers, strings, a template literal whole, and punctuators,
    /// white space and comments left out. It only splits the text, so it never fails (spec BIG-1).
    fn lexed(&mut self, from: usize, to: usize) {
        let source = self.text;
        let bytes = &source.as_bytes()[..to];
        let mut at = from;

        while at < to {
            let start = at;
            let byte = bytes[at];

            if byte.is_ascii_whitespace() {
                at += 1;

                continue;
            }

            if bytes[at..].starts_with(b"/*") {
                at = self
                    .find(at + 2, b"*/")
                    .filter(|&end| end + 2 <= to)
                    .map_or(to, |end| end + 2);

                continue;
            }

            if bytes[at..].starts_with(b"//") {
                at = self.find(at, b"\n").filter(|&end| end < to).map_or(to, |end| end + 1);

                continue;
            }

            at = match byte {
                b'"' | b'\'' => quoted(bytes, at, byte),
                b'`' => templated(bytes, at),
                b'0'..=b'9' => number(bytes, at),
                b'.' if bytes.get(at + 1).is_some_and(u8::is_ascii_digit) => number(bytes, at),
                _ if begins_name(byte) => named(bytes, at),
                _ => punctuator(bytes, at),
            };
            self.tokens.push((start, at));
        }
    }

    /// One node, or a start tag, whose tokens run from `first` to `last`, with its digests, its size and
    /// its place (spec BIG-1, TELL-2, TELL-3).
    fn item(&self, form: &Form, first: usize, last: usize) -> Item {
        let mut count = 0;
        let mut previous = None;

        for &(start, end) in &self.tokens[first..=last] {
            let on = self.line(start);
            let off = self.line(end.saturating_sub(1).max(start));

            count += u64::try_from(off - on).unwrap_or(u64::MAX) + u64::from(previous != Some(on));
            previous = Some(off);
        }

        let (start, _) = self.tokens[first];
        let (_, end) = self.tokens[last];
        let line = self.line(start);
        let end_line = self.line(end.saturating_sub(1).max(start));

        Item {
            digest: forms::digest(&form.loose),
            exact: forms::digest(&form.exact),
            joins: true,
            tokens: u64::try_from(last + 1 - first).unwrap_or(u64::MAX),
            lines: Some(Held {
                first: line,
                last: end_line,
                count,
            }),
            start: u32::try_from(start).unwrap_or(u32::MAX),
            end: u32::try_from(end).unwrap_or(u32::MAX),
            line,
            end_line,
            body: None,
        }
    }
}

/// A text collapsed: each run of white space one space, and none at its ends (spec MARK-3, MARK-4).
fn collapsed(text: &str) -> String {
    text.split_ascii_whitespace().collect::<Vec<&str>>().join(" ")
}

/// Whether a byte can begin a name in JavaScript: a letter, `_`, `$`, `\` or a byte of a character past
/// ASCII.
const fn begins_name(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'$' | b'\\') || byte >= 0x80
}

/// The place after the name that begins at a place.
fn named(bytes: &[u8], mut at: usize) -> usize {
    while let Some(&byte) = bytes.get(at) {
        if byte == b'\\' {
            at += 2;
        } else if begins_name(byte) || byte.is_ascii_digit() {
            at += 1;
        } else {
            break;
        }
    }

    at.min(bytes.len())
}

/// The place after the number that begins at a place: its digits, letters, `_` and `.`, and the sign
/// after its exponent's `e` where it is not hexadecimal.
fn number(bytes: &[u8], mut at: usize) -> usize {
    let start = at;
    let hex = bytes[at] == b'0' && matches!(bytes.get(at + 1), Some(b'x' | b'X'));

    while let Some(&byte) = bytes.get(at) {
        let signed = matches!(byte, b'+' | b'-') && !hex && at > start && matches!(bytes[at - 1], b'e' | b'E');

        if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.') || signed {
            at += 1;
        } else {
            break;
        }
    }

    at
}

/// The place after the string that begins at a place with the quote given: past its closing quote, or
/// at the end of its line or of the text where it has none.
fn quoted(bytes: &[u8], mut at: usize, quote: u8) -> usize {
    at += 1;

    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'\n' => return at,
            _ if byte == quote => return at + 1,
            _ => at += 1,
        }
    }

    bytes.len()
}

/// The place after the template literal that begins at a place, whole, its substitutions with it: past
/// the next backtick no `\` escapes, or at the end of the text.
fn templated(bytes: &[u8], mut at: usize) -> usize {
    at += 1;

    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'`' => return at + 1,
            _ => at += 1,
        }
    }

    bytes.len()
}

/// The place after the punctuator that begins at a place: the longest of JavaScript's there, or one
/// character.
fn punctuator(bytes: &[u8], at: usize) -> usize {
    PUNCTUATORS
        .iter()
        .find(|punctuator| bytes[at..].starts_with(punctuator.as_bytes()))
        .map_or(at + 1, |punctuator| at + punctuator.len())
}

#[cfg(test)]
mod tests;
```

```rust edit path=src/main.rs
<<<<<<< find
mod launcher;
mod marks;
mod notice;
mod packages;
=======
mod launcher;
mod marks;
mod markup;
mod notice;
mod packages;
>>>>>>> replace
```

A component's templates are read with its style blocks, where duplication is looked for:

```rust edit path=src/pages.rs
<<<<<<< find
//! Reading the files that hold scripts inside another format: a Vue component's script blocks, an MDX
//! document's `import` and `export … from` statements, and an HTML page's script elements (spec PARSE-3
//! to PARSE-5, IMP-1); and, where duplication is looked for, a Vue component's plain-CSS style blocks
//! (duplication in Vue templates and CSS spec READ-3 to READ-5).
//!
//! Each reader is the analyzer's own and small. It finds only what the analyzer needs from its format,
//! and the scripts it finds are parsed as any script is.
=======
//! Reading the files that hold scripts inside another format: a Vue component's script blocks, an MDX
//! document's `import` and `export … from` statements, and an HTML page's script elements (spec PARSE-3
//! to PARSE-5, IMP-1); and, where duplication is looked for, a Vue component's template and its plain-CSS
//! style blocks (duplication in Vue templates and CSS spec READ-3 to READ-5).
//!
//! Each reader is the analyzer's own and small. It finds only what the analyzer needs from its format,
//! and the scripts it finds are parsed as any script is.
>>>>>>> replace
<<<<<<< find
use std::ops::Range;

use crate::duplication::Lens;
use crate::forms;
use crate::functions;
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Read, Used};
use crate::styles;

/// The elements of an HTML page whose content is text a browser does not read as markup.
const RAW_TEXT: [&str; 9] = [
=======
use std::ops::Range;

use crate::duplication::Lens;
use crate::forms::{self, List};
use crate::functions;
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Read, Used};
use crate::markup;
use crate::styles::{self, Unreadable};

/// What reads the plain text of a template or a style block into its lists, or says why it can't.
type Reader = fn(&str) -> Result<Vec<List>, Unreadable>;

/// The elements of an HTML page whose content is text a browser does not read as markup.
const RAW_TEXT: [&str; 9] = [
>>>>>>> replace
<<<<<<< find
/// The script blocks of a Vue component: each block's `src` and the imports and names of its content,
/// in the language its `lang` names; a block in another language is passed over. A block that does not
/// parse makes the component not parse, at the block's line in the file (spec PARSE-3). With a lens,
/// its plain-CSS style blocks' rule lists too (duplication in Vue templates and CSS spec READ-5).
///
/// The component's default export is the component, which is never reported, so it is not among its
/// exports. A name its template holds uses the export of that name, and the binding of that name that
=======
/// The script blocks of a Vue component: each block's `src` and the imports and names of its content,
/// in the language its `lang` names; a block in another language is passed over. A block that does not
/// parse makes the component not parse, at the block's line in the file (spec PARSE-3). With a lens,
/// its template's markup lists and its plain-CSS style blocks' rule lists too (duplication in Vue
/// templates and CSS spec READ-5).
///
/// The component's default export is the component, which is never reported, so it is not among its
/// exports. A name its template holds uses the export of that name, and the binding of that name that
>>>>>>> replace
<<<<<<< find
    }

    if lens.is_some() {
        for block in blocks.iter().filter(|block| block.tag.name == "style") {
            styled(text, block, &mut read, &mut skipped);
        }
    }

=======
    }

    if lens.is_some() {
        for block in blocks
            .iter()
            .filter(|block| matches!(block.tag.name.as_str(), "template" | "style"))
        {
            looked(text, block, &mut read, &mut skipped);
        }
    }

>>>>>>> replace
<<<<<<< find
    Ok((read, skipped))
}

/// A style block's rule lists added to the component's, with their lines and bytes counted in the file,
/// where it is plain CSS; a block in another language, or one that can't be read, is passed over with
/// what a notice is due for. A block with a `src` holds no rules of its own, and is passed over with
/// none (duplication in Vue templates and CSS spec READ-3 to READ-5).
fn styled(text: &str, block: &Block, read: &mut Read, skipped: &mut Vec<Skipped>) {
    if block.tag.attribute("src").is_some() {
        return;
    }

    let line = line_at(text, block.start);
    // The lines of the file above the block's content.
    let above = line_at(text, block.content.start) - 1;

    match block.tag.attribute("lang") {
        None | Some("" | "css") => match styles::lists(&text[block.content.clone()]) {
            Ok(lists) => forms::append(
                &mut read.lists,
                lists,
=======
    Ok((read, skipped))
}

/// A template's markup lists or a style block's rule lists added to the component's, with their lines and
/// bytes counted in the file, where it is plain HTML or plain CSS; a block in another language, or one
/// that can't be read, is passed over with what a notice is due for. A block with a `src` holds no markup
/// or rules of its own, and is passed over with none (duplication in Vue templates and CSS spec READ-3 to
/// READ-5).
fn looked(text: &str, block: &Block, read: &mut Read, skipped: &mut Vec<Skipped>) {
    if block.tag.attribute("src").is_some() {
        return;
    }

    let (name, plain, reader): (&'static str, &str, Reader) = if block.tag.name == "template" {
        ("template", "html", markup::lists)
    } else {
        ("style", "css", styles::lists)
    };
    let line = line_at(text, block.start);
    // The lines of the file above the block's content.
    let above = line_at(text, block.content.start) - 1;

    match block.tag.attribute("lang") {
        Some(language) if !language.is_empty() && language != plain => skipped.push(Skipped::Block {
            name,
            line,
            language: language.to_owned(),
        }),
        _ => match reader(&text[block.content.clone()]) {
            Ok(lists) => forms::append(
                &mut read.lists,
                lists,
>>>>>>> replace
<<<<<<< find
                u32::try_from(block.content.start).unwrap_or(u32::MAX),
            ),
            Err(unreadable) => skipped.push(Skipped::Unreadable {
                name: "style",
                line,
                at: unreadable.line + above,
                why: unreadable.why,
            }),
        },
        Some(language) => skipped.push(Skipped::Block {
            name: "style",
            line,
            language: language.to_owned(),
        }),
    }
}

=======
                u32::try_from(block.content.start).unwrap_or(u32::MAX),
            ),
            Err(unreadable) => skipped.push(Skipped::Unreadable {
                name,
                line,
                at: unreadable.line + above,
                why: unreadable.why,
            }),
        },
    }
}

>>>>>>> replace
```

Groups of markup are found and chosen with the groups of pieces and rules:

```rust edit path=src/duplication.rs
<<<<<<< find
                found(ListKind::Children),
                found(ListKind::Rules),
            ]
            .concat(),
=======
                found(ListKind::Children),
                found(ListKind::Rules),
                found(ListKind::Markup),
            ]
            .concat(),
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --no-fail-fast --test templates --bins
```

Expected: PASS: the 13 tests of `tests/templates.rs`, and the reader's 13 among the binary's.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "feat(duplication): find groups of copied markup in Vue templates"
```

Expected: every gate passes, among them `tests/stylesheets.rs`, `tests/style-blocks.rs`,
`tests/rules-base.rs` and `tests/pieces.rs` unchanged, and one commit.

### Task 2: Compare groups of markup with the base

**Implements:** READ-4, TELL-2, TELL-4, TRY-1

**Test:** `cargo test --release --locked --test markup-base`

**Files:**
- Create: `tests/markup-base.rs`
- Modify: `src/inherit.rs`, `Cargo.toml`

**Interfaces:**
- Consumes: plan 1's blind files, the files with a block the base could not read that the branch
  changed or removed, in `inherit::duplicated`; Task 1's groups of markup.
- Produces: every group of markup marked new where a blind file exists, as every group of rules is.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/markup-base.rs
//! Runs the built binary's `audit --base` on made-up projects with Vue components, and checks how groups
//! of markup are marked against the base: by their copies' exact forms, and all new where the branch
//! changed a file with a template the base could not read (duplication in Vue templates and CSS spec
//! READ-4, TELL-2, TELL-4, TRY-1).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` and reading a stopped run or a document's paths and notice kinds, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, printed};

/// A hand-off file for the checkout, with one stack whose project declares what is given.
#[expect(
    clippy::needless_pass_by_value,
    reason = "taken by value so that each test passes its `json!` declarations as they are"
)]
fn declaring(project: &Project, declared: Value) -> String {
    project.hand_off(
        &project.root,
        &["."],
        json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": declared }]),
    )
}

/// The one run of the report `audit` prints against the branch `main`, looking for duplication.
fn compared(project: &Project) -> Value {
    let hand_off = declaring(project, json!({ "duplicationMinimum": 20 }));
    let report = printed(&project.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off, "--base", "main"]);
    }));

    report["runs"][0].clone()
}

/// The duplication results of a run, in its order: each with its message and whether it is new or
/// inherited.
fn results(run: &Value) -> Vec<(&str, &str)> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| {
            (
                result["message"]["text"].as_str().expect("a message"),
                result["baselineState"].as_str().expect("a state"),
            )
        })
        .collect()
}

/// The notices of a run of a kind given: each one's sentence, and whether the base's reading gave it.
fn notified<'r>(run: &'r Value, kind: &str) -> Vec<(&'r str, bool)> {
    run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .filter(|notice| notice["descriptor"]["id"] == json!(kind))
        .map(|notice| {
            (
                notice["message"]["text"].as_str().expect("a sentence"),
                notice["properties"]["base"] == json!(true),
            )
        })
        .collect()
}

/// A Vue component whose template holds the markup given, from line 2.
fn component(markup: &str) -> String {
    format!("<template>\n{markup}</template>\n")
}

/// A section of the view given, lines 2 to 8 of a component: one element of 77 tokens, whose classes, id
/// and test hook carry the view's name.
fn section(view: &str) -> String {
    format!(
        "  <section v-for=\"group in groups\" :key=\"group.id\" class=\"{view}-section\" id=\"{view}\">\n    \
         <h2 class=\"{view}-title\" data-test=\"{view}-title\">\n      {{{{ group.title }}}}\n      \
         <span class=\"{view}-count\">{{{{ format(group.count) }}}}</span>\n    </h2>\n    \
         <p v-if=\"group.late\" class=\"{view}-note\"><app-icon icon=\"clock\" /> Late</p>\n  </section>\n"
    )
}

/// A card of the view given, lines 2 to 6 of a component: one element of 47 tokens.
fn card(view: &str) -> String {
    format!(
        "  <article class=\"{view}-card\">\n    <img :src=\"item.image\" alt=\"\" />\n    \
         <h3>{{{{ item.name }}}}</h3>\n    <button type=\"button\" @click=\"open(item)\">Open</button>\n  \
         </article>\n"
    )
}

/// A template that can't be read: its `<span>`, on line 3, is never closed.
const BROKEN: &str = "<template>\n  <div>\n    <span>\n  </div>\n</template>\n";

#[test]
fn marks_a_group_of_markup_unchanged_or_new_by_its_copies_exact_forms() {
    let project = Project::new("markup-base-exact");

    project
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .write("src/edited-1.vue", &component(&section("c")))
        .write("src/edited-2.vue", &component(&section("d")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/edited-2.vue", &component(&section("renamed")))
        .commit();

    // A copy whose classes, id and test hook were edited keeps the group's fingerprint, and makes it new
    // with what changed, since its exact form holds them (spec TELL-2, TELL-4; duplication spec FRESH-1,
    // FRESH-3).
    assert_eq!(
        results(&compared(&project)),
        [
            (
                "2 copies of one markup item, 7 lines (77 tokens): `src/edited-1.vue` lines 2–8, `src/edited-2.vue` \
                 lines 2–8. New or changed since the base: `src/edited-2.vue` lines 2–8.",
                "new"
            ),
            (
                "2 copies of one markup item, 5 lines (47 tokens): `src/kept-1.vue` lines 2–6, `src/kept-2.vue` lines \
                 2–6.",
                "unchanged"
            ),
        ]
    );
}

#[test]
fn marks_every_group_of_markup_new_where_the_branch_changed_a_template_the_base_could_not_read() {
    let project = Project::new("markup-base-unreadable");

    project
        .write("src/Panel.vue", BROKEN)
        .write("src/Other.vue", &component(&section("other")))
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Panel.vue", &component(&section("panel"))).commit();

    let run = compared(&project);

    // A copy the branch took out of a template the base could not read cannot be seen there, so every
    // group of markup is new, and a notice says why; the base's notice is marked as the base's (spec
    // READ-4, TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["new", "new"]
    );
    assert_eq!(
        notified(&run, "duplication-not-compared"),
        [(
            "The branch changed or removed 1 file(s) with a template or style block the base could not read, where \
             a copy it took out cannot be seen, so every duplication finding of markup or rules is new: \
             `src/Panel.vue`.",
            false
        )]
    );
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [(
            "The template block on line 1 can't be read from line 3, where an element is opened and never closed, \
             so it is not looked at for duplication.",
            true
        )]
    );
}

#[test]
fn compares_groups_of_markup_where_the_branch_left_a_template_the_base_could_not_read_as_it_was() {
    let project = Project::new("markup-base-unreadable-kept");

    project
        .write("src/Panel.vue", BROKEN)
        .write("src/kept-1.vue", &component(&card("a")))
        .write("src/kept-2.vue", &component(&card("b")))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Other.vue", &component("  <hr />\n")).commit();

    let run = compared(&project);

    // The template the base could not read is as it was, so groups are compared as ever (spec TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(&run, "duplication-not-compared"), []);
}
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --test markup-base
```

Expected: FAIL. `--test markup-base` names no target; with it registered, a group of markup the
branch took out of a template the base could not read is marked unchanged.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
[[test]]
name = "templates"
path = "tests/templates.rs"
=======
[[test]]
name = "templates"
path = "tests/templates.rs"

[[test]]
name = "markup-base"
path = "tests/markup-base.rs"
>>>>>>> replace
```

```rust edit path=src/inherit.rs
<<<<<<< find
        };

        if !blind.is_empty() && group.kind == ListKind::Rules {
            finding.baseline = Some(Baseline::New);

=======
        };

        if !blind.is_empty() && matches!(group.kind, ListKind::Rules | ListKind::Markup) {
            finding.baseline = Some(Baseline::New);

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --test markup-base
```

Expected: PASS, 3 tests.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "feat(duplication): compare groups of markup with the base"
```

Expected: every gate passes, and one commit.

### Task 3: Say what a copy can be

**Implements:** TELL-6

**Test:** `node --test scripts/contributing.test.mjs scripts/readme.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`, `README.md`, `scripts/contributing.test.mjs`, `scripts/readme.test.mjs`,
  `src/duplication.rs`, `src/forms.rs`

**Interfaces:**
- Consumes: nothing.
- Produces: the guide's paragraph on the `duplication` property bag with the kind `markup`, the
  README's line on what the analyzer reads, and the module comments that say what a copy is.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
    '`kind`, `length` and `copies`',
    'A copy is a run of statements, a run of pieces',
    'or a run of CSS rules, in a stylesheet or a Vue component\'s plain-CSS',
    '`kind` says which: `statements`, `properties`, `children` or `rules`',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
=======
    '`kind`, `length` and `copies`',
    'A copy is a run of statements, a run of pieces',
    'a run of markup in a Vue component\'s template, or a run of CSS rules,',
    'in a stylesheet or a Vue component\'s plain-CSS style block, and `kind` says which: `statements`,',
    '`properties`, `children`, `markup` or `rules`, a set a later release may add words to',
    'counts the statements, pieces, markup items or rules in each copy.',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
>>>>>>> replace
```

```js edit path=scripts/readme.test.mjs
<<<<<<< find
});

test('it says that duplication reads plain CSS besides TypeScript and JavaScript (Vue templates and CSS spec TELL-6)', () => {
  assert.ok(readme.includes('**TypeScript and JavaScript,** and for duplication plain CSS too'));
  assert.ok(!readme.includes('TypeScript and JavaScript only'));
});
=======
});

test('it says that duplication reads Vue template markup and plain CSS besides TypeScript and JavaScript (Vue templates and CSS spec TELL-6)', () => {
  assert.ok(readme.includes('**TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS'));
  assert.ok(!readme.includes('TypeScript and JavaScript only'));
});
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: FAIL: the guide names no `markup` kind, and the README says nothing of template markup.

- [ ] **Step 3: Write the docs**

```md edit path=CONTRIBUTING.md
<<<<<<< find
finding's locations. A copy is a run of statements, a run of pieces, an object literal's properties
or a JSX element's children, or a run of CSS rules, in a stylesheet or a Vue component's plain-CSS
style block, and `kind` says which: `statements`, `properties`, `children` or `rules`, a set a later
release may add words to; `length` counts the statements, pieces or rules in each copy.
`duplicationIgnore` loosens runs of statements only.
=======
finding's locations. A copy is a run of statements, a run of pieces, an object literal's properties
or a JSX element's children, a run of markup in a Vue component's template, or a run of CSS rules,
in a stylesheet or a Vue component's plain-CSS style block, and `kind` says which: `statements`,
`properties`, `children`, `markup` or `rules`, a set a later release may add words to; `length`
counts the statements, pieces, markup items or rules in each copy.
`duplicationIgnore` loosens runs of statements only.
>>>>>>> replace
```

```md edit path=README.md
<<<<<<< find
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication plain CSS too: stylesheets and Vue components'
  plain-CSS style blocks. It reads syntax, scopes and imports; it is not type-aware.

=======
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication Vue template markup and plain CSS too: Vue
  components' templates, stylesheets, and Vue components' plain-CSS style blocks. It reads syntax,
  scopes and imports; it is not type-aware.

>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements, a run of pieces of one item list, or a run of rules of one CSS rule
//! list, which `styles` reads and whose groups are chosen with the groups of pieces;
//! `duplicationIgnore` loosens runs of statements only (inside statements spec EXACT-1; duplication in
//! Vue templates and CSS spec BIG-4, TELL-6).

use std::collections::{BTreeSet, HashMap};
=======
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements, a run of pieces of one item list, a run of rules of one CSS rule list,
//! which `styles` reads, or a run of markup of one markup list of a Vue template, which `markup` reads;
//! the groups of rules and of markup are chosen with the groups of pieces. `duplicationIgnore` loosens
//! runs of statements only (inside statements spec EXACT-1; duplication in Vue templates and CSS spec
//! BIG-4, TELL-6).

use std::collections::{BTreeSet, HashMap};
>>>>>>> replace
```

```rust edit path=src/forms.rs
<<<<<<< find
//! only: the lens loosens statements alone (inside statements spec EXACT-1).
//!
//! A run of CSS rules is a copy too: `styles` reads a stylesheet's or a style block's rule lists into
//! lists of the kind `Rules`, with items of the same shape (duplication in Vue templates and CSS spec
//! TELL-6).

use std::collections::BTreeSet;
=======
//! only: the lens loosens statements alone (inside statements spec EXACT-1).
//!
//! A run of CSS rules or of markup is a copy too: `styles` reads a stylesheet's or a style block's rule
//! lists into lists of the kind `Rules`, and `markup` a Vue template's markup lists into lists of the
//! kind `Markup`, with items of the same shape, each form written as a `Form` (duplication in Vue
//! templates and CSS spec TELL-6).

use std::collections::BTreeSet;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "docs: say that a copy can be a run of markup"
```

Expected: every gate passes, and one commit.

### Task 4: The sample script compares groups of pieces and counts markup and rules

**Implements:** SAMPLE-3

**Test:** `node --test scripts/duplication-sample.test.mjs`

**Files:**
- Modify: `scripts/lib/sample.mjs`, `scripts/duplication-sample.mjs`, `scripts/duplication-sample.test.mjs`

**Interfaces:**
- Consumes: `compare(before, after)` and `identity` in `scripts/lib/sample.mjs`.
- Produces: `compare` gives `gone`, the identity of each group of pieces before that is not there
  after; `diff` writes `pieces removed or changed`, `markup` and `rules` for each root.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/duplication-sample.test.mjs
<<<<<<< find
  ]);

  assert.deepEqual(compare([kept], [kept]), { added: [], beside: 0, pieces: [], removed: [], statements: 1 });
});

=======
  ]);

  assert.deepEqual(compare([kept], [kept]), {
    added: [],
    beside: 0,
    gone: [],
    pieces: [],
    removed: [],
    statements: 1,
  });
});

test('a group of pieces before that is gone or changed after is named, and groups of markup and rules are added (SAMPLE-3)', () => {
  const kept = group('properties', [
    ['src/a.ts', 2, 4],
    ['src/b.ts', 2, 4],
  ]);
  const gone = group('children', [
    ['src/c.tsx', 2, 4],
    ['src/d.tsx', 2, 4],
  ]);
  const grown = group('properties', [
    ['src/e.ts', 2, 4],
    ['src/f.ts', 2, 4],
  ]);
  const regrown = group(
    'properties',
    [
      ['src/e.ts', 2, 4],
      ['src/f.ts', 2, 4],
    ],
    70
  );
  const markup = group('markup', [
    ['src/A.vue', 2, 8],
    ['src/B.vue', 2, 8],
  ]);
  const rules = group('rules', [
    ['src/a.css', 1, 9],
    ['src/b.css', 1, 9],
  ]);

  const compared = compare([kept, gone, grown], [kept, regrown, markup, rules]);

  assert.deepEqual(compared.gone, [identity(gone), identity(grown)]);
  assert.deepEqual(compared.pieces, [regrown, markup, rules]);
  assert.deepEqual(compared.removed, []);
});

>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
node --test scripts/duplication-sample.test.mjs
```

Expected: FAIL: `compare` gives no `gone`.

- [ ] **Step 3: Write the code**

```js edit path=scripts/lib/sample.mjs
<<<<<<< find
 *
 * @typedef {object} Group
 * @property {string} kind - `statements`, `properties` or `children`; `statements` from a binary that names none.
 * @property {number | null} length - The number of statements or pieces in each copy; none from such a binary.
 * @property {number} tokens - Its size in tokens.
=======
 *
 * @typedef {object} Group
 * @property {string} kind - `statements`, `properties`, `children`, `rules` or `markup`; `statements` from a binary
 *   that names none.
 * @property {number | null} length - The number of statements or pieces in each copy; none from such a binary.
 * @property {number} tokens - Its size in tokens.
>>>>>>> replace
<<<<<<< find
/**
 * What two runs' groups say: the groups of statements removed or changed and those added, each by its identity,
 * the groups of pieces added, and how many groups of pieces match a group of statements.
 *
 * @typedef {object} Comparison
=======
/**
 * What two runs' groups say: the groups of statements removed or changed and those added, each by its identity,
 * the groups of pieces added and those removed or changed, and how many groups of pieces match a group of
 * statements. Every group that is not of statements is one of pieces here, of markup and of rules too.
 *
 * @typedef {object} Comparison
>>>>>>> replace
<<<<<<< find
 * @property {number} statements - How many groups of statements there are after.
 * @property {Group[]} pieces - The groups of pieces after that were not there before.
 * @property {number} beside - How many groups of pieces after match a group of statements (spec NEST-3's risk).
 */
=======
 * @property {number} statements - How many groups of statements there are after.
 * @property {Group[]} pieces - The groups of pieces after that were not there before.
 * @property {string[]} gone - The identity of each group of pieces before that is not there after.
 * @property {number} beside - How many groups of pieces after match a group of statements (spec NEST-3's risk).
 */
>>>>>>> replace
<<<<<<< find
      .map(identity)
  );

  return {
=======
      .map(identity)
  );
  const piecesNow = new Set(pieces.map(identity));

  return {
>>>>>>> replace
<<<<<<< find
      });
    }).length,
    pieces: pieces.filter((piece) => {
      return !piecesBefore.has(identity(piece));
=======
      });
    }).length,
    gone: [...piecesBefore].filter((id) => {
      return !piecesNow.has(id);
    }),
    pieces: pieces.filter((piece) => {
      return !piecesBefore.has(identity(piece));
>>>>>>> replace
```

```js edit path=scripts/duplication-sample.mjs
<<<<<<< find
 *   handoffs <set>...         copy the comparison's hand-off files of each set, `siblings` pointed at the copy
 *   run <binary> <set> <out>  run `duplication --all` with each hand-off file of the set, into `runs/<out>/`
 *   diff [<before> <after>]   compare each root's groups: groups of statements removed, changed or added, and the
 *                             groups of pieces added (`diff.json`, and `added.json` for the repository roots);
 *                             it refuses when a judged key would name another group
 *   owner                     match each group of the owner's sample against the groups added (`owner.json`)
 *   found <run> <S>...        the groups of one run that match the sample groups named (SAMPLE-2a)
=======
 *   handoffs <set>...         copy the comparison's hand-off files of each set, `siblings` pointed at the copy
 *   run <binary> <set> <out>  run `duplication --all` with each hand-off file of the set, into `runs/<out>/`
 *   diff [<before> <after>]   compare each root's groups: groups of statements removed, changed or added, groups
 *                             of pieces removed or changed, and the groups of every other kind added, counted by
 *                             kind (`diff.json`, and `added.json` for the repository roots); it refuses when a
 *                             judged key would name another group
 *   owner                     match each group of the owner's sample against the groups added (`owner.json`)
 *   found <run> <S>...        the groups of one run that match the sample groups named (SAMPLE-2a)
>>>>>>> replace
<<<<<<< find
      'beside a group of statements': compared.beside,
      children: count('children'),
      properties: count('properties'),
      'removed or changed': compared.removed,
      statements: compared.statements,
    };
=======
      'beside a group of statements': compared.beside,
      children: count('children'),
      markup: count('markup'),
      'pieces removed or changed': compared.gone,
      properties: count('properties'),
      'removed or changed': compared.removed,
      rules: count('rules'),
      statements: compared.statements,
    };
>>>>>>> replace
<<<<<<< find
      ...report[name],
      'added statements': compared.added.length,
      'removed or changed': compared.removed.length,
    };
=======
      ...report[name],
      'added statements': compared.added.length,
      'pieces removed or changed': compared.gone.length,
      'removed or changed': compared.removed.length,
    };
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
node --test scripts/duplication-sample.test.mjs
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked && node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "feat(scripts): compare groups of pieces in a duplication sample, and count markup and rules"
```

Expected: every gate passes, and one commit.

### Task 5: The runs before and after

**Implements:** SAMPLE-1

**Check:** the owner reads, in the judged list, the two commits and the binaries built from them, the
pinned commit of each root, and the settings each run used; and in the report folder's `runs/before/`,
`runs/after/` and `runs/probe/`, one run per root of each, each exiting 0.

**Files:**
- None in this repository: the report folder,
  `<git common dir>/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample/`, is committed
  nowhere.

**Interfaces:**
- Consumes: `main` at `3a6a2fc` and this branch's head; Task 4's script; the comparison's worktrees and
  hand-off files (decision 13).
- Produces: the copied hand-off files, and `runs/before/`, `runs/after/` and `runs/probe/`.

- [ ] **Step 1: Check the comparison's worktrees**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
for d in "$W"/analyzer/*/; do (cd "$d" && echo "$(basename "$d") $(git rev-parse --short=8 HEAD) $(git status --porcelain | wc -l)"); done
```

Expected: four worktrees, each at the pinned commit the comparison's `pinned.txt` names, with 0 changed
files. Where one moved or changed, it is made again at its pinned commit as the comparison's
`setup6.sh` makes it, before any run.

- [ ] **Step 2: Build the two binaries**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
git worktree add --detach "$W/before" 3a6a2fc
(cd "$W/before" && CARGO_TARGET_DIR="$W/before-target" cargo build --release --locked)
cp "$W/before-target/release/yak-analyzer.exe" "$W/bin/yak-analyzer-main-3a6a2fc.exe"
git worktree remove "$W/before"
cargo build --release --locked
cp target/release/yak-analyzer.exe "$W/bin/yak-analyzer-$(git rev-parse --short HEAD).exe"
ls "$W/bin"
```

Expected: both builds finish, and `bin/` holds `yak-analyzer-main-3a6a2fc.exe` and the binary named by
this branch's head.

- [ ] **Step 3: Copy the hand-off files, and run the binaries**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
W=$(cygpath -m "$TEMP")/yak-cmp-6
sample handoffs start probe
sample run "$W/bin/yak-analyzer-main-3a6a2fc.exe" start before
sample run "$W/bin/yak-analyzer-$(git rev-parse --short HEAD).exe" start after
sample run "$W/bin/yak-analyzer-$(git rev-parse --short HEAD).exe" probe probe
```

Expected: `handoffs` prints six lines per set and stops on none: no hand-off file states
`duplicationAccepted`. Each run prints six lines, every one ending in 0, and each root's `.err` is empty
or holds only notices; a run that fails is written in the judged list with its output, and fixed before
Task 6.

- [ ] **Step 4: List the notices of templates and style blocks not read**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
node - "$S/runs/after" <<'JS' | tee "$S/notices.txt"
const { readdirSync, readFileSync } = require('node:fs');
const { join } = require('node:path');
const folder = process.argv[2];
const kinds = ['vue-block-not-read', 'duplication-block-not-read'];
for (const file of readdirSync(folder).filter((name) => name.endsWith('.json')).sort()) {
  const notices = (JSON.parse(readFileSync(join(folder, file), 'utf8')).notices ?? []).filter((notice) => kinds.includes(notice.kind));
  console.log(file, notices.length);
  for (const notice of notices) console.log(' ', notice.kind, notice.file, notice.sentence);
}
JS
```

Expected: one line per root with its count of READ-3 and READ-4 notices, each notice under it, in
`notices.txt`. Each READ-4 notice is read against its file: a template or style block Vue or a browser
reads that the analyzer refuses is a fault (decision 15), settled in Task 6.

### Task 6: The owner's sample and the groups added

**Implements:** SAMPLE-2, SAMPLE-3

**Check:** the owner reads, in the judged list, per root the groups before and after and the groups of
markup and rules added, each with its judgment; that no group of statements or of pieces was removed or
changed; SAMPLE-2's outcome for S21, S29, S66 and S21's CSS twin; that no group shares lines with S22 or
S69, or the owner's judgment of each that does; the owner's sample of the groups added; and each fault
with its fix or the owner's reason.

**Files:**
- None in this repository, but for a fix decision 15 makes: `tests/templates.rs` or
  `tests/stylesheets.rs` first, then the source file the fix changes, each as an amendment with a
  ruling.

**Interfaces:**
- Consumes: Task 5's runs and Task 4's script; the comparison's catalog, judgments and owner's sample;
  the item's record, for S21's CSS twin.
- Produces: `diff.json`, `added.json`, `owner.json`, `judgments.json` and `sample-pieces.md` in the
  report folder, with the owner's answers.

- [ ] **Step 1: Compare the runs**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
sample diff
```

Expected: one line per root; on every root `removed or changed`, `added statements` and `pieces removed
or changed` are 0, and `markup` and `rules` count the groups added. Five groups of one root are read by
eye against both runs. Any group removed or changed is a fault (decision 15), settled before Step 4.

- [ ] **Step 2: Match the owner's sample**

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
sample owner
sample found after S21 S29 S66 S22 S69
```

Expected: `owner` prints one line per sample group, S1 to S71. `found` prints, for each of S21, S29 and
S66, at least one group of the after run sharing lines with it, S21's a group of markup over its
`<section>` through its heading; and `none` for S22 and S69. Each candidate not found is written in the
judged list with why, and `sample found probe …` says whether a lower minimum finds it (SAMPLE-2). A
group sharing lines with S22 or S69 is a fault unless the owner, judging it in Step 4, calls it a
candidate (SAMPLE-3).

- [ ] **Step 3: Check S21's CSS twin**

S21's CSS twin is no sample group of the comparison (decision 13). Read the item's record for its file
and its two runs of four rules, and look for a group of rules in `runs/after/` whose copies share lines
with both:

```bash
yak work brainstorm-show | grep -i "twin"
```

Expected: the record names the stylesheet and the lines of each run, and one group of the kind `rules`
in that root's `runs/after/` document has a copy sharing lines with each run; the judged list names the
group's key and lines. Where none does, it is handled as a candidate not found (Step 2).

- [ ] **Step 4: Judge every group added, and take the owner's sample**

Write the evidence, in chunks of at most 25 groups, and give each chunk to a fresh reader with the
owner's rule from the spec's Intent: a finding points at markup or CSS that would be written once if
extracted, and where only the shape is shared and the content differs, it is no copy. Each reader writes
one line per group to `judge/answers-<n>.jsonl`. Then take the answers and pick the owner's sample.

```bash
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
C=$G/yak-reports/2026-11-23-duplication-findings/cmp
sample() { node scripts/duplication-sample.mjs --report "$S" --comparison "$C" "$@"; }
N=$(node -e "console.log(Math.max(1, Math.ceil(require(process.argv[1]).length / 25)))" "$S/added.json")
sample evidence "$N"
sample take "$S"/judge/answers-*.jsonl
sample pick
```

Expected: `take` prints every group added as judged; `pick` writes `sample-pieces.md` with at least ten
groups per root, or all where fewer. The owner answers each, and judges each group of Step 2 that
shares lines with S22 or S69; the answers go into `judgments.json` as `owner`, with the owner's words.
Where the owner judges a shape no candidate, it is handled as a candidate not found (SAMPLE-3).

- [ ] **Step 5: Fix or leave each fault**

For each fault (decision 15), write a fixture of its shape in `tests/templates.rs` or
`tests/stylesheets.rs` that fails, then the fix, each as an amendment with a ruling; or write it in the
judged list as left, with the owner's reason. Where any fix was made, build the after binary again, and
run Task 5's Steps 3 and 4 after and probe runs and this task's Steps 1 to 3 again.

```bash
cargo test --release --locked
```

Expected: each fix's fixture failed before its code and passes after, and every test passes; or no
fault was found, and nothing was changed.

### Task 7: What the change costs

**Implements:** SAMPLE-4

**Check:** the owner reads, in the judged list, `audit --base`'s median time and peak working set on the
root with the most files with each binary, each run's figures, and the number of groups of each kind
found there before any is chosen.

**Files:**
- None in this repository: the measuring build is a scratch worktree, deleted after.

**Interfaces:**
- Consumes: Task 5's binaries and the starting set's hand-off files.
- Produces: `times.txt` and `found.txt` in the report folder.

- [ ] **Step 1: Count the groups found before choosing**

```bash
W=$(cygpath -u "$TEMP")/yak-cmp-6
G=$(git rev-parse --path-format=absolute --git-common-dir)
S=$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample
git worktree add --detach "$W/count" HEAD
node - "$W/count/src/duplication.rs" <<'JS'
const { readFileSync, writeFileSync } = require('node:fs');
const path = process.argv[2];
const text = readFileSync(path, 'utf8');
const old = `        text.repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect()
    };`;
const counted = `        let groups: Vec<Group> = text
            .repeats()
            .into_iter()
            .filter_map(|(length, at)| text.group(length, at, settings, minimum))
            .collect();
        eprintln!("found {kind:?} {}", groups.len());
        groups
    };`;
if (text.split(old).length !== 2) throw new Error('the grouping is not where it was');
writeFileSync(path, text.replace(old, counted));
JS
(cd "$W/count" && CARGO_TARGET_DIR="$W/count-target" cargo build --release --locked)
(cd "$W/analyzer/yakshaver" && "$W/count-target/release/yak-analyzer.exe" duplication --hand-off "$S/hand-off/start/yakshaver.json" --all 2>&1 >/dev/null | grep '^found' | tee "$S/found.txt")
git worktree remove --force "$W/count"
```

Expected: five lines, `found Statements <n>`, `found Properties <n>`, `found Children <n>`, `found Rules
<n>` and `found Markup <n>`, in `found.txt`; the scratch worktree is removed, and nothing in this
checkout changed.

- [ ] **Step 2: Measure `audit --base`**

```powershell
$G = git rev-parse --path-format=absolute --git-common-dir
$S = "$G/yak-reports/2026-11-30-duplication-vue-templates-and-css/sample"
$W = Join-Path $env:TEMP 'yak-cmp-6'
$head = git rev-parse --short HEAD
$hand = "$S/hand-off/start/yakshaver.json"
Push-Location (Join-Path $W 'analyzer/yakshaver')
$base = git rev-parse 'HEAD^1'
Set-Content "$S/times.txt" "audit --base $base on the root with the most files; five warm runs after one warm-up"
foreach ($bin in 'yak-analyzer-main-3a6a2fc.exe', "yak-analyzer-$head.exe") {
  $exe = Join-Path $W "bin/$bin"
  & $exe audit --hand-off $hand --base $base > "$S/runs/time-$bin.sarif" 2> "$S/runs/time-$bin.err"
  $ms = @(); $mb = @()
  foreach ($i in 1..5) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $run = Start-Process -FilePath $exe -ArgumentList 'audit', '--hand-off', $hand, '--base', $base -NoNewWindow -PassThru `
      -RedirectStandardOutput "$S/runs/time.out" -RedirectStandardError "$S/runs/time.err"
    $peak = 0
    while (-not $run.HasExited) { $run.Refresh(); $peak = [Math]::Max($peak, $run.PeakWorkingSet64); Start-Sleep -Milliseconds 20 }
    $watch.Stop()
    $ms += [int]$watch.ElapsedMilliseconds; $mb += [int]($peak / 1MB)
  }
  $msMedian = ($ms | Sort-Object)[2]; $mbMedian = ($mb | Sort-Object)[2]
  Add-Content "$S/times.txt" "$bin times $($ms -join ' ') median $msMedian ms; peak $($mb -join ' ') median $mbMedian MB"
}
Pop-Location
Get-Content "$S/times.txt"
```

Expected: both warm-ups exit 0 with each `.err` empty or holding only notices, and `times.txt` holds a
line per binary with five times, five peaks and the median of each. No bar is set.

### Task 8: The judged list

**Implements:** SAMPLE-5

**Check:** the owner reads the report folder's `judged.md` before the item closes: the commits and
binaries, the pinned roots and the settings, per root the counts before and after, each judgment (in
`judged-groups.md` beside it), the owner's sample with the owner's answers, SAMPLE-2's outcome for S21,
S29, S66 and S21's CSS twin, the outcome for S22 and S69, the READ-3 and READ-4 notices on each root,
the measurements, each fix with its fixture, each fault left with the owner's reason, and DEBT-1's
filing.

**Files:**
- None in this repository.

**Interfaces:**
- Consumes: everything Tasks 5 to 7 and 9 wrote in the report folder.
- Produces: `judged.md` and `judged-groups.md`, and the outcome on the record.

- [ ] **Step 1: Write the judged list**

Write `judged.md` with a short section saying where it stands first, then one section per requirement,
SAMPLE-1 to SAMPLE-4 and DEBT-1, each from the files that hold its evidence, with `notices.txt` under
SAMPLE-1; and `judged-groups.md` with every group added, its copies, its judgment and its reason, the
owner's where there is one.

Expected: every part SAMPLE-5 names is in `judged.md`, and every group in `added.json` is in
`judged-groups.md`.

- [ ] **Step 2: Record the outcome**

```bash
yak work ruling --task 1 --decision "<the counts per root, the outcome for S21, S29, S66, S21's CSS twin, S22 and S69, the notices, the faults and how each was settled, and the measurements>" --why "The sample run's outcome, which a live-check task cannot record as done" --cost "The owner reads the judged list at validation, so a wrong count is caught there"
```

Expected: the ruling is on the record, holding the figures from `judged.md`, and the owner reads the
judged list at validation.

### Task 9: What is owed to yakshaver

**Implements:** DEBT-1

**Check:** the owner reads, in the yakshaver work item `2026-11-18-analyzer-design-spec-stage-2-amendments`
(or its successor where it has closed), DEBT-1's two entries filed on its record; or, in the judged list,
each entry written as still owed there.

**Files:**
- None in this repository: each entry is filed on the yakshaver item's record.

**Interfaces:**
- Consumes: the spec's READ-1, MARK-3, RULE-2, TELL-1 and TELL-6.
- Produces: DEBT-1's two entries on the yakshaver item's record.

- [ ] **Step 1: Read the item's state**

```bash
yak work show --item default:work/dabay6/yakshaver/2026-11-18-analyzer-design-spec-stage-2-amendments
```

Expected: the item's state; where it has closed, its successor is found on its record, or the entries go
to the judged list as still owed.

- [ ] **Step 2: File each entry**

```bash
I=default:work/dabay6/yakshaver/2026-11-18-analyzer-design-spec-stage-2-amendments
yak work brainstorm-note --item "$I" --entry finding --text "From yak-analyzer's 2026-11-30-duplication-vue-templates-and-css (DEBT-1; its spec docs/specs/2026-12-01-duplication-vue-templates-and-css-design.md): **FIND-9 and AN-3, markup and CSS.** Amend design FIND-9: duplication also reads Vue template markup and plain CSS. A copy can also be a run of markup of one markup list (a template's top-level nodes, or an element's start tag followed by its child nodes) or a run of rules of one CSS rule list. In markup, element names, attributes in order, directives with their expressions, texts and interpolations are compared, and the values of the free attributes class, id and data-* may differ (MARK-1 to MARK-4); in CSS, declarations in order and each rule's context are compared, and selectors may differ (RULE-1 to RULE-4). Amend design AN-3: plain CSS, in .css files and plain-CSS Vue style blocks, is read, for duplication only (READ-1); SCSS, Less and templates in other languages are not."
yak work brainstorm-note --item "$I" --entry finding --text "From yak-analyzer's 2026-11-30-duplication-vue-templates-and-css (DEBT-1; its spec docs/specs/2026-12-01-duplication-vue-templates-and-css-design.md): **The engine, kinds markup and rules.** properties.duplication.kind can now be markup or rules, besides statements, properties and children; length counts the items of each copy's run, a start tag counted as one (TELL-1). kind stays an open set, and the interface version stays 1 (TELL-6). Notice kinds are not part of the interface, so the notices duplication-block-not-read and vue-block-not-read owe nothing there."
```

Expected: each command adds a finding to the item's record; where the item has closed, each entry is
written in the judged list as still owed, with where it should go.

- [ ] **Step 3: Record what was filed**

```bash
yak work ruling --task 1 --decision "DEBT-1's two entries, FIND-9's and AN-3's amendment for markup and CSS and the engine's kinds markup and rules, filed as findings on <the item filed on>" --why "DEBT-1 makes the item's close wait for them" --cost "An entry not filed is caught when the owner reads the yakshaver item's record at validation"
```

Expected: the ruling is on the record, naming each entry and where it was filed.

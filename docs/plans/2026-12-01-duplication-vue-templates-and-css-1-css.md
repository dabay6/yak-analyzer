# Duplication in Vue template markup and CSS, plan 1: CSS: implementation plan

**Goal:** Find groups of copied plain-CSS rules, in stylesheets and Vue components' plain-CSS style
blocks, and report them as `duplication` findings of the new kind `rules`.

**Architecture:** A new module, `src/styles.rs`, splits plain CSS into tokens and reads its rule lists
into the `forms::List` and `forms::Item` shapes the copy-finder already takes, so `duplication::groups`
finds runs of rules with the suffix array it uses for statements and pieces, and chooses their groups
with the groups of pieces. Stylesheets get a file kind of their own, `style`, and are read by a path of
their own beside `scripts::read`; style blocks are read in the one read of a Vue component. What
duplication says about a block or stylesheet it passed over is held apart from the reading's notices,
so `graph` never prints it. Plan 2, stacked on this one, adds Vue template markup the same way, with
the sample run and what is owed to yakshaver.

**Spec:** docs/specs/2026-12-01-duplication-vue-templates-and-css-design.md

**Implements:** READ-1 to READ-6, RULE-1 to RULE-5, BIG-1 to BIG-4, TELL-1 to TELL-6, TRY-1, TRY-2

This plan implements the CSS half of READ-3, READ-4, READ-6, TELL-1, TELL-6 and TRY-1; plan 2
implements their markup half, with MARK-1 to MARK-5, SAMPLE-1 to SAMPLE-5 and DEBT-1.

## Global constraints

- The interface version stays 1: the open set of `kind` gains `rules`, and nothing that existed
  changes (TELL-6). No key is added: groups of rules are reported under `duplicationMinimum`
  (tokens), `duplicationMinimumLines` where declared, and `duplicationCopies` (BIG-2).
- Every group found today is found as it is, with the same fingerprint, copies and message (the
  spec's anti-goals). The `pieces` test that pins the fingerprint `6ab566bb63a2aaa73ee7b6c0ce57423f`
  keeps passing unchanged.
- A style block or stylesheet that can't be read never stops the run, at the base or on the branch:
  it gets a notice of the kind `duplication-block-not-read` and holds no copy (READ-4). A style
  block in another language gets a notice of the kind `vue-block-not-read` (READ-3). Both are given
  only where duplication is looked for, never by `graph` (READ-3).
- Past a depth of 256 nested blocks, a text can't be read (READ-6).
- `graph` changes in one way: a stylesheet's kind is `style` where it was `other` (READ-1).
  `scripts::reads` doesn't change (READ-5).
- A stylesheet declared data or generated is never read (READ-2, READ-5).
- Each CRLF and lone CR is read as LF in everything compared (RULE-2, by MARK-3).
- A message names the kind and never quotes CSS: "2 copies of a run of 2 CSS rules, 9 lines (28
  tokens): …", "… of one CSS rule, …" (TELL-1).

## The decisions this plan makes

These are the builder's calls the spec leaves open, each this plan's:

1. **Stylesheets are read after the scripts and before resolution,** in `reading::read`, so a git
   failure while the base's stylesheets are read stops the run as any base read does
   (`tree.failure()`). Their reading is not timed as a stage of its own: the stage names `graph` and
   `audit` print under `YAK_ANALYZER_TIMINGS` stay as they are, and SAMPLE-4 measures the whole run.
2. **What only duplication says is held apart.** The READ-3 and READ-4 notices of style blocks go to
   `Scripts::blocks`, and those of stylesheets to `Sheets::unread`, never to `Reading::notices`.
   `duplication::groups` adds them to its notices, so `audit` and `duplication` print them and `graph`,
   which reads with the same lens when a hand-off declares `duplicationMinimum`, does not. `Notice`
   derives `Clone` for it. `audit` prints the base's as base notices.
3. **A form is written as signs and parts.** Each structural sign is one byte that is never a digit,
   each compared text is written after its length and `:`, and a free part is the one byte `*`. So no
   two forms run together, and the digest of a style rule is the same whatever its selectors (TELL-3).
4. **At-keywords are read in lower case** (`@MEDIA` is `@media`), as CSS reads them, in contexts and in
   at-rules. Property names too, but for custom properties (RULE-2).
5. **Which at-rules the reader knows.** Grouping: `@media`, `@supports`, `@container`, `@layer`,
   `@scope`, `@starting-style`. Blocks of declarations: `@font-face`, `@page`, `@property`,
   `@counter-style`, `@font-palette-values`, `@font-feature-values`, `@viewport`, `@position-try`,
   `@view-transition`. `@keyframes` under its own name or a vendor's (`@-webkit-keyframes`). Any other
   at-rule's block is compared token by token (RULE-4).
6. **How a block's contents are read.** A name followed by `:` begins a declaration, up to the next
   `;` no block holds; where its value holds a `{}` block and it is not a custom property, it is a
   nested rule, as CSS Nesting reads one. Anything else up to a `{` is a nested rule. What reaches a
   `;` or the block's end first is kept as its text, collapsed (READ-4, RULE-4).
7. **What can't be read.** A `{`, `(`, `[` or function never closed, since then no rule's end can be
   told, and blocks nested past 256 deep. The notice names the line of the innermost block never
   closed, or of the block past the limit. A closing token that closes nothing is an ordinary token,
   as CSS reads one (READ-4, READ-6).
8. **The notices' sentences.** A stylesheet: "The stylesheet can't be read as plain CSS from line 3,
   where a block is opened and never closed, so it is not looked at for duplication.", "The
   stylesheet is not valid UTF-8, …", "The stylesheet was gone by the time it was read, …", "The
   stylesheet can't be read (<error>), …". A style block: "The style block on line 12 can't be read
   from line 15, where a block is opened and never closed, so it is not looked at for duplication."
   and READ-3's "The style block on line 9 is in the language `scss`, which the analyzer does not
   read, so it is not looked at for duplication."
9. **`<style lang="">` is plain CSS,** as `<style>` is.
10. **"Changed" in TELL-4 is a different text.** Each Vue component and stylesheet read where
    duplication is looked for keeps the SHA-256 digest of its text, after a byte-order mark
    (`Scripts::texts`, `Sheets::texts`). A file with a block the base could not read counts as
    changed or removed when the branch's text of it, its path moved through the renames, has another
    digest or none; a file the base could not read whole has no digest there, so it counts as
    changed. Then every group of rules is new, and a notice of the kind `duplication-not-compared`
    says why and names the files; the other groups are compared as ever.
11. **A selector with no block,** at the end of a rule list, is dropped, as CSS drops one; an at-rule
    with no `;` at the end of its list ends there.

## Review focus

- **A large stylesheet nobody declared generated,** such as a vendored or built one, costs reading
  and suffix-array time on every run. No test bounds it; SAMPLE-4, in plan 2, measures it on the
  largest root.
- **Escapes and characters past ASCII.** The tokenizer works on bytes, so a token must never end
  inside a character. `reads_escapes_and_characters_past_ascii_whole` in `src/styles/tests.rs` pins
  the cases this plan knows of; slicing goes through `str::get`, so a case it missed reads as an empty
  text rather than panicking.
- **Recursion depth on the main thread.** Reading recurses once per nested block, bounded by
  READ-6's 256. `names_a_stylesheet_it_cannot_read_in_a_notice_and_goes_on` in `tests/stylesheets.rs`
  reads a stylesheet nested 256 deep, of grouping at-rules and of style rules, in the built binary,
  whose main thread has the smallest stack.
- **CSS that looks broken but is not,** such as a framework's own syntax in a `.css` file (Tailwind's
  `@apply`, `@theme`). It is read as unknown at-rules and kept text, never refused; only an unclosed
  block makes a stylesheet unreadable. No test runs a real framework's stylesheet.
- **A run of rules beside a group of pieces.** Groups of rules are chosen with the groups of pieces
  (BIG-4) and can never lie inside one, since their bytes never overlap a script's. No test puts a
  copied style block and a copied script in one component; the existing `pieces` tests pin that
  pieces don't change.
- **TELL-4 on a renamed file.** A component renamed on the branch with a block the base could not
  read is looked up under its new path; no test renames one.

### Task 1: Read plain CSS, and find groups of rules in stylesheets

**Implements:** READ-1, READ-2, READ-4 to READ-6, RULE-1 to RULE-5, BIG-1 to BIG-4, TELL-1 to TELL-3, TELL-5, TRY-1, TRY-2

**Test:** `cargo test --release --locked --no-fail-fast --test stylesheets --test file-list --bins`

**Files:**
- Create: `src/styles.rs`, `src/styles/tests.rs`, `tests/stylesheets.rs`
- Modify: `src/forms.rs`, `src/files.rs`, `src/main.rs`, `src/notice.rs`, `src/reading.rs`,
  `src/graph.rs`, `src/duplication.rs`, `Cargo.toml`, `tests/file-list.test.rs`

**Interfaces:**
- Consumes: `forms::{List, Item, Held, DIGEST}`, `imports::Lines`, `tree::Tree::read`,
  `files::File`, `duplication::Lens`, `duplication::groups`, `notice::Notice`.
- Produces:
  - `forms::ListKind::Rules`: word `rules`, one `CSS rule`, many `CSS rules`.
  - `forms::digest(bytes: &[u8]) -> [u8; DIGEST]`.
  - `files::Kind::Style`, named `style`, for a path ending in `.css`.
  - `styles::lists(text: &str) -> Result<Vec<List>, Unreadable>`, with the lists inside a rule first and
    the top level last.
  - `styles::Unreadable { line: usize, why: &'static str }` and `styles::UNREADABLE`, the notice kind
    `duplication-block-not-read`.
  - `styles::Sheets { lists: BTreeMap<String, Vec<List>>, unread: Vec<Notice> }`.
  - `styles::read(tree, files, data, generated, lens) -> Sheets`.
  - `reading::Reading::sheets`.
  - `Notice: Clone`.

- [ ] **Step 1: Write the failing tests**

The reader's unit tests, the fixtures for stylesheets, and the file list's expectation of a
stylesheet's kind:

```rust path=src/styles/tests.rs
//! The CSS reader: which rules it reads into which lists, which rules it holds the same and which
//! apart, their sizes and places, and what it can't read (duplication in Vue templates and CSS spec
//! READ-4, READ-6, RULE-1 to RULE-4, BIG-1, TELL-2, TELL-3).

use super::{DEEP, UNCLOSED, Unreadable, lists};
use crate::forms::{Held, Item, List, ListKind};

/// The lists of a text the reader can read.
fn read(text: &str) -> Vec<List> {
    lists(text).expect("the text can be read")
}

/// The rules of a text's top level, which is its last list.
fn top(text: &str) -> Vec<Item> {
    read(text).pop().expect("a top level").items
}

/// The one rule of a text's top level.
fn one(text: &str) -> Item {
    let rules = top(text);

    assert_eq!(rules.len(), 1, "{text}");

    rules[0]
}

/// Whether two texts' one rules are the same with what is free loosened, and whether they are the same
/// exactly.
fn compared(first: &str, second: &str) -> (bool, bool) {
    let (first, second) = (one(first), one(second));

    (first.digest == second.digest, first.exact == second.exact)
}

#[test]
fn counts_every_token_of_a_rule_its_selectors_included() {
    // `.`, `note`, `svg`, `{`, `flex`, `:`, `none`, `;` and `}` (spec BIG-1).
    assert_eq!(one(".note svg { flex: none; }").tokens, 9);
    // A comment and white space are no token; a string, a number with its unit, a function's name with
    // its `(`, and an unquoted `url(…)` are one each.
    assert_eq!(one("a /* x */ { b: \"c d\" 1.5rem rgb(1) url(e.png) }").tokens, 11);
}

#[test]
fn places_a_rule_from_its_first_token_to_its_last_with_the_lines_that_hold_a_token() {
    let rules = top("\n.a {\n  color: red;\n\n}\n@import \"b.css\";\n");

    assert_eq!(rules.len(), 2);
    assert_eq!((rules[0].start, rules[0].end), (1, 22));
    assert_eq!((rules[0].line, rules[0].end_line), (2, 5));
    assert_eq!(
        rules[0].lines,
        Some(Held {
            first: 2,
            last: 5,
            count: 3
        })
    );
    assert_eq!((rules[1].line, rules[1].end_line), (6, 6));
}

#[test]
fn holds_two_style_rules_the_same_whatever_their_selectors_and_tells_them_apart_exactly() {
    // Selectors are free (spec RULE-2, TELL-2, TELL-3).
    assert_eq!(
        compared(".a { color: red; }", "#b > c, d { color: red; }"),
        (true, false)
    );
    // Formatting and comments are never compared.
    assert_eq!(
        compared(".a{color:red}", "/* x */ .a {\n  color : red ;\n}\n"),
        (true, true)
    );
}

#[test]
fn holds_two_style_rules_apart_whose_declarations_differ() {
    for (first, second) in [
        // A value.
        ("a { color: red; }", "a { color: blue; }"),
        // The order of two declarations.
        ("a { color: red; margin: 0; }", "a { margin: 0; color: red; }"),
        // `!important`.
        ("a { color: red; }", "a { color: red !important; }"),
        // One declaration more.
        ("a { color: red; }", "a { color: red; margin: 0; }"),
        // A string, which is compared as it is written.
        ("a { content: \"x  y\"; }", "a { content: \"x y\"; }"),
        // A custom property's name, which is compared as it is written.
        ("a { --Gap: 1px; }", "a { --gap: 1px; }"),
    ] {
        assert_eq!(compared(first, second), (false, false), "{first} / {second}");
    }
}

#[test]
fn reads_a_declaration_as_css_does() {
    for (first, second) in [
        // A property's name in any case.
        ("a { COLOR: red; }", "a { color: red; }"),
        // White space next to a comma or a parenthesis, and runs of it.
        ("a { color: rgba( 0 , 0 ,0, .5 ); }", "a { color: rgba(0,0,0,.5); }"),
        ("a { margin: 0    auto; }", "a { margin: 0 auto; }"),
        // `!important` in any case, with white space before it.
        ("a { color: red ! IMPORTANT; }", "a { color: red!important; }"),
        // A last declaration with no `;`.
        ("a { color: red }", "a { color: red; }"),
    ] {
        assert_eq!(compared(first, second), (true, true), "{first} / {second}");
    }
}

#[test]
fn reads_line_breaks_as_lf_in_what_it_compares() {
    let lf = top("a {\n  content: \"x\\\ny\";\n  color: red;\n}\n");
    let crlf = top("a {\r\n  content: \"x\\\r\ny\";\r\n  color: red;\r\n}\r\n");

    assert_eq!(lf[0].exact, crlf[0].exact);
    assert_eq!(lf[0].lines, crlf[0].lines);
}

#[test]
fn reads_a_grouping_at_rules_block_as_a_list_of_its_own_whose_rules_have_its_context() {
    let lists = read("@media (width < 600px) {\n  .a { color: red; }\n  .b { margin: 0; }\n}\n.c { color: red; }\n");

    // The block's list comes before the top level's, which holds the at-rule as one rule (spec RULE-1,
    // RULE-4).
    assert_eq!(
        lists
            .iter()
            .map(|list| (list.kind, list.items.len()))
            .collect::<Vec<_>>(),
        [(ListKind::Rules, 2), (ListKind::Rules, 2)]
    );
    // A rule in the block and the same rule at the top level are not the same: their contexts differ.
    assert_ne!(lists[0].items[0].digest, lists[1].items[1].digest);
}

#[test]
fn holds_rules_in_the_same_context_the_same_and_in_another_apart() {
    let rule = |media: &str| read(&format!("@media {media} {{ .a {{ color: red; }} }}"))[0].items[0];

    assert_eq!(rule("(width < 600px)").digest, rule("(width  <  600px)").digest);
    assert_ne!(rule("(width < 600px)").digest, rule("print").digest);
    // A context's at-keyword is read in lower case, as CSS reads it.
    assert_eq!(
        rule("print").digest,
        read("@MEDIA print { .b { color: red; } }")[0].items[0].digest
    );
}

#[test]
fn compares_a_grouping_at_rule_by_its_prelude_and_its_rules() {
    assert_eq!(
        compared(
            "@media print { .a { color: red; } }",
            "@media print { .b { color: red; } }"
        ),
        (true, false)
    );
    assert_eq!(
        compared(
            "@supports (display: grid) { .a { color: red; } }",
            "@supports (display: flex) { .a { color: red; } }"
        ),
        (false, false)
    );
}

#[test]
fn compares_nested_rules_whole_with_their_selectors_exact() {
    // A nested rule's selectors are compared, and no run is looked for inside a style rule (spec RULE-3,
    // TELL-3).
    assert_eq!(
        compared(
            ".a { color: red; & .x { margin: 0; } }",
            ".b { color: red; & .x { margin: 0; } }"
        ),
        (true, false)
    );
    assert_eq!(
        compared(
            ".a { color: red; & .x { margin: 0; } }",
            ".b { color: red; & .y { margin: 0; } }"
        ),
        (false, false)
    );
    // A nested rule that begins with a name and a colon is a rule, not a declaration.
    assert_eq!(
        compared(".a { a:hover { color: red; } }", ".b { a:hover { color: red; } }"),
        (true, false)
    );
    assert_eq!(read(".a { .b { color: red; } }").len(), 1);
}

#[test]
fn compares_keyframes_whatever_their_names_and_by_their_frames() {
    let frames =
        |name: &str, to: &str| format!("@keyframes {name} {{ from {{ opacity: 0; }} {to} {{ opacity: 1; }} }}");

    assert_eq!(compared(&frames("fade", "to"), &frames("appear", "to")), (true, false));
    assert_eq!(compared(&frames("fade", "to"), &frames("fade", "100%")), (false, false));
    // A vendor's `@keyframes` is one too.
    assert_eq!(
        compared(
            "@-webkit-keyframes a { to { opacity: 1; } }",
            "@-webkit-keyframes b { to { opacity: 1; } }"
        ),
        (true, false)
    );
}

#[test]
fn compares_other_at_rules_by_their_at_keyword_prelude_and_block() {
    // A block of declarations, as a style rule's.
    assert_eq!(
        compared(
            "@font-face { font-family: A; src: url(a.woff2); }",
            "@font-face {\n  font-family: A;\n  src: url(a.woff2);\n}"
        ),
        (true, true)
    );
    // An at-rule the reader does not know, by its tokens, with nothing free.
    assert_eq!(compared("@apply  px-2  py-1;", "@apply px-2 py-1;"), (true, true));
    assert_eq!(compared("@theme { --x: 1 }", "@theme { --x: 2 }"), (false, false));
}

#[test]
fn never_lets_an_import_a_charset_or_a_namespace_join_a_run() {
    let rules =
        top("@charset \"utf-8\";\n@import \"a.css\";\n@namespace svg url(x);\n@layer base;\n.a { color: red; }\n");

    assert_eq!(
        rules.iter().map(|rule| rule.joins).collect::<Vec<bool>>(),
        [false, false, false, true, true]
    );
}

#[test]
fn keeps_what_it_cannot_read_as_a_declaration_as_its_text() {
    // What CSS's error recovery keeps is compared as its text, collapsed (spec READ-4, RULE-4).
    assert_eq!(
        compared("a { 12px; color: red; }", "a {  12px ; color: red; }"),
        (true, true)
    );
    assert_eq!(
        compared("a { 12px; color: red; }", "a { 13px; color: red; }"),
        (false, false)
    );
    // A selector with no block is dropped, as CSS drops one.
    assert_eq!(top(".a { color: red; } .b").len(), 1);
}

#[test]
fn cannot_read_a_block_never_closed() {
    assert_eq!(
        lists(".a { color: red; }\n.b {\n  margin: 0;\n"),
        Err(Unreadable { line: 2, why: UNCLOSED })
    );
    assert_eq!(
        lists(".a { color: rgb(0 0 0; }"),
        Err(Unreadable { line: 1, why: UNCLOSED })
    );
}

#[test]
fn cannot_read_blocks_nested_past_the_limit() {
    let nested = |depth: usize| format!("{}{}", "@media print {\n".repeat(depth), "}\n".repeat(depth));

    assert!(lists(&nested(256)).is_ok());
    assert_eq!(lists(&nested(257)), Err(Unreadable { line: 257, why: DEEP }));
}

#[test]
fn reads_escapes_and_characters_past_ascii_whole() {
    // An escape, and a character of several bytes in a name, a string or an escape, are never split.
    assert_eq!(
        compared(r#".\31 a { content: "\é"; }"#, r#".été { content: "\é"; }"#),
        (true, false)
    );
    // `.`, `\é\ `, `{`, `--naïve`, `:`, the string and `}`.
    assert_eq!(one(r#".\é\  { --naïve: "€" }"#).tokens, 7);
    // An escape at the very end of a string at the end of the text.
    assert!(lists(r#"a { content: "\"#).is_err());
}

#[test]
fn reads_an_empty_text_as_an_empty_top_level() {
    assert_eq!(top(""), []);
    assert_eq!(top("/* nothing */\n"), []);
}
```

```rust path=tests/stylesheets.rs
//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with stylesheets, and
//! checks the groups of rules they find: rules compared by their declarations whatever their selectors,
//! in their contexts, sized, reported with their kind, and what is not read (duplication in Vue
//! templates and CSS spec READ-1, READ-2, READ-4 to READ-6, RULE-1 to RULE-5, BIG-1 to BIG-4, TELL-1 to
//! TELL-3, TELL-5, TELL-6, TRY-1, TRY-2).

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

/// The messages of a run's duplication results, in its order.
fn messages(run: &Value) -> Vec<&str> {
    run["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .filter(|result| result["ruleId"] == json!("duplication"))
        .map(|result| result["message"]["text"].as_str().expect("a message"))
        .collect()
}

/// The notices of a run of a kind given: each one's file and sentence.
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

/// Two rules under the selectors given, lines 1 to 10: a run of 28 tokens on 9 lines.
fn panel(title: &str, note: &str) -> String {
    format!(
        "{title} {{\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}}\n\n{note} {{\n  color: #555;\n  \
         font-size: 0.875rem;\n}}\n"
    )
}

#[test]
fn finds_a_run_of_rules_whose_declarations_match_whatever_their_selectors() {
    let project = Project::new("stylesheets-found");

    project
        .write("src/panel.css", &panel(".panel-title", ".panel-note"))
        .write("src/card.css", &panel(".card > h2, .card > h3", "#card-note"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));

    // One group of the kind `rules`, two rules long (spec RULE-2, TELL-1, TELL-5).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/card.css", 1, 10), ("src/panel.css", 1, 10)])]
    );
    assert_eq!(document["groups"][0]["tokens"], json!(28));
    assert_eq!(document["groups"][0]["lines"], json!(9));

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

    assert_eq!(
        messages(&audited(&project, &["--hand-off", &hand_off])),
        [
            "2 copies of a run of 2 CSS rules, 9 lines (28 tokens): `src/card.css` lines 1–10, `src/panel.css` lines \
          1–10."
        ]
    );
}

#[test]
fn finds_no_run_of_rules_whose_declarations_differ() {
    for (number, other) in [
        // A value.
        panel(".a", ".b").replace("gap: 0.5rem", "gap: 0.75rem"),
        // The order of two declarations.
        panel(".a", ".b").replace("display: flex;\n  gap: 0.5rem;", "gap: 0.5rem;\n  display: flex;"),
        // `!important`.
        panel(".a", ".b").replace("color: #555", "color: #555 !important"),
        // Some declarations shared, and others not.
        panel(".a", ".b")
            .replace("align-items: center", "align-items: start")
            .replace("font-size: 0.875rem", "font-size: 1rem"),
    ]
    .into_iter()
    .enumerate()
    {
        let project = Project::new(&format!("stylesheets-apart-{number}"));

        project
            .write("src/one.css", &panel(".x", ".y"))
            .write("src/two.css", &other)
            .commit();

        assert_eq!(
            looking(&project, json!({ "duplicationMinimum": 20 }))["groups"],
            json!([]),
            "{other}"
        );
    }
}

#[test]
fn finds_a_run_of_rules_only_in_the_same_context() {
    let project = Project::new("stylesheets-contexts");
    let within = |media: &str| format!("@media {media} {{\n{}}}\n", panel(".a", ".b"));

    project
        .write("src/narrow-1.css", &within("(width < 600px)"))
        .write("src/narrow-2.css", &within("(width  <  600px)"))
        .write("src/print.css", &within("print"))
        .write("src/top.css", &panel(".a", ".b"))
        .commit();

    // The rules in two `@media` blocks with the same prelude are a group; the same rules in another
    // `@media`, or at the top level, are not copies of them (spec RULE-1).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [(
            "rules",
            1,
            vec![("src/narrow-1.css", 1, 12), ("src/narrow-2.css", 1, 12)]
        )]
    );
}

#[test]
fn finds_the_same_rules_written_on_one_line_or_across_lines_or_with_crlf_as_one_group() {
    let lines = panel(".a", ".b");
    let one_line = ".a { display: flex; gap: 0.5rem; align-items: center; } .b { color: #555; font-size: 0.875rem; }
";
    let crlf = lines.replace('\n', "\r\n");
    let project = Project::new("stylesheets-written");
    let other = Project::new("stylesheets-written-crlf");

    project
        .write("src/one.css", &lines)
        .write("src/two.css", one_line)
        .commit();
    other.write("src/one.css", &lines).write("src/two.css", &crlf).commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));
    let crlf_document = looking(&other, json!({ "duplicationMinimum": 20 }));

    // Formatting and line endings change nothing but the lines (spec RULE-1, TELL-3).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 1)])]
    );
    assert_eq!(fingerprint(&document), fingerprint(&crlf_document));
    assert_eq!(
        groups(&crlf_document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 10)])]
    );
}

#[test]
fn finds_keyframes_whatever_their_names_and_nested_rules_only_where_their_selectors_match() {
    let frames = |name: &str| {
        format!(
            "@keyframes {name} {{\n  from {{ opacity: 0; transform: scale(0.9); }}\n  to {{ opacity: 1; transform: none; }}\n}}\n"
        )
    };
    let nested = |selector: &str, inner: &str| {
        format!(".{selector} {{\n  display: grid;\n  gap: 1rem;\n  & {inner} {{ margin: 0; padding: 0; }}\n}}\n")
    };
    let project = Project::new("stylesheets-keyframes-nested");

    project
        .write("src/fade.css", &frames("fade-in"))
        .write("src/appear.css", &frames("appear"))
        .write("src/grid-1.css", &nested("list", "> li"))
        .write("src/grid-2.css", &nested("menu", "> li"))
        .write("src/grid-3.css", &nested("tabs", "> a"))
        .commit();

    // Two animations alike but for their names are one group; nested rules are compared with their
    // selectors, so the third grid is not a copy (spec RULE-3, RULE-4).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [
            ("rules", 1, vec![("src/appear.css", 1, 4), ("src/fade.css", 1, 4)]),
            ("rules", 1, vec![("src/grid-1.css", 1, 5), ("src/grid-2.css", 1, 5)]),
        ]
    );
}

#[test]
fn looks_at_no_stylesheet_declared_data_or_generated_and_drops_copies_in_unreported_ones() {
    let project = Project::new("stylesheets-marks");

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("vendor/three.css", &panel(".e", ".f"))
        .write("dist/built.css", &panel(".g", ".h"))
        .write("data/broken.css", ".a {\n")
        .write("dist/broken.css", ".a {\n")
        .commit();

    let declared = json!({
        "duplicationMinimum": 20,
        "data": ["data/**"],
        "generated": ["dist/**"],
        "unreported": ["vendor/**"],
    });
    let document = looking(&project, declared.clone());

    // A copy in an unreported file is removed from its group; data and generated stylesheets are never
    // read, so a broken one gives no notice (spec READ-2, READ-5; ignoring spec DUPE-1).
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/one.css", 1, 10), ("src/two.css", 1, 10)])]
    );
    assert!(!notices(&document).contains(&"duplication-block-not-read"));
}

#[test]
fn names_a_stylesheet_it_cannot_read_in_a_notice_and_goes_on() {
    let project = Project::new("stylesheets-unreadable");
    let deep = format!("{}{}", "@media print {\n".repeat(257), "}\n".repeat(257));
    let deepest = format!("{}{}", "@media print {\n".repeat(256), "}\n".repeat(256));
    let nested = format!("{}{}", ".a {\n".repeat(256), "}\n".repeat(256));

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("src/open.css", ".a { color: red; }\n\n.b {\n  margin: 0;\n")
        .write("src/deep.css", &deep)
        .write("src/deepest.css", &deepest)
        .write("src/nested.css", &nested)
        .commit();
    std::fs::write(project.root.join("src/latin.css"), b".a { content: \"\xE9\"; }\n").expect("written");

    let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // The run goes on, and the other stylesheets' groups are found; blocks nested as deep as the limit
    // allows are read (spec READ-4, READ-6).
    assert_eq!(messages(&run).len(), 1);
    assert_eq!(
        notified(&run, "duplication-block-not-read"),
        [
            (
                "src/deep.css",
                "The stylesheet can't be read as plain CSS from line 257, where blocks nest more than 256 deep, so \
                 it is not looked at for duplication."
            ),
            (
                "src/latin.css",
                "The stylesheet is not valid UTF-8, so it is not looked at for duplication."
            ),
            (
                "src/open.css",
                "The stylesheet can't be read as plain CSS from line 3, where a block is opened and never closed, \
                 so it is not looked at for duplication."
            ),
        ]
    );
}

#[test]
fn reads_no_stylesheet_where_no_duplication_is_looked_for_and_no_scss_file_ever() {
    let project = Project::new("stylesheets-not-read");

    project
        .write("src/one.scss", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .write("src/open.css", ".a {\n")
        .commit();

    let hand_off = declaring(&project, json!({}));
    let run = audited(&project, &["--hand-off", &hand_off]);

    // With no `duplicationMinimum`, no stylesheet is read; a `.scss` file is never read, and named in no
    // notice (spec READ-3, READ-5).
    assert_eq!(notified(&run, "duplication-block-not-read"), []);
    assert_eq!(groups(&looking(&project, json!({ "duplicationMinimum": 20 }))), []);
}

#[test]
fn lists_a_stylesheet_in_graph_with_its_kind_and_none_of_its_notices() {
    let project = Project::new("stylesheets-graph");

    project
        .write("src/main.ts", "import './app.css';\n")
        .write("src/app.css", "@import './open.css';\n")
        .write("src/open.css", ".a {\n")
        .commit();

    let hand_off = declaring(
        &project,
        json!({ "duplicationMinimum": 20, "entries": ["src/main.ts"] }),
    );
    let document = printed(&project.run(|binary| {
        binary.args(["--hand-off", &hand_off]);
    }));
    let file = |path: &str| {
        document["files"]
            .as_array()
            .expect("a list of files")
            .iter()
            .find(|file| file["path"] == json!(path))
            .cloned()
            .expect("the file is listed")
    };

    // A stylesheet is of the kind `style`, holds no imports, and is reached as it was; what duplication
    // gives about it is not in `graph` (spec READ-1, READ-4, READ-5).
    assert_eq!(file("src/app.css")["kind"], json!("style"));
    assert_eq!(file("src/app.css").get("imports"), None);
    assert!(
        document["reachable"]
            .as_array()
            .expect("a list of reachable files")
            .contains(&json!({ "path": "src/app.css", "text": false }))
    );
    assert!(!notices(&document).contains(&"duplication-block-not-read"));
}

#[test]
fn lists_groups_of_statements_properties_and_rules_together() {
    let project = Project::new("stylesheets-all-kinds");
    let body = "  const total = items.reduce((sum, item) => sum + item.price, 0);\n  const tax = total * 0.2;\n  \
                console.log(total, tax);\n  return total + tax;\n";
    let settings = "  retries: 3,\n  timeout: 500,\n  backoff: \"linear\",\n";

    project
        .write("src/a.ts", &format!("export function a(items) {{\n{body}}}\n"))
        .write("src/b.ts", &format!("export function b(items) {{\n{body}}}\n"))
        .write(
            "src/c.ts",
            &format!("export const c = {{\n  name: \"c\",\n{settings}}};\n"),
        )
        .write("src/d.ts", &format!("export const d = {{\n  id: 4,\n{settings}}};\n"))
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 10 }));
    let mut kinds: Vec<&str> = groups(&document).into_iter().map(|(kind, ..)| kind).collect();

    kinds.sort_unstable();

    // The command lists every kind, each with its kind and length (spec TELL-5).
    assert_eq!(kinds, ["properties", "rules", "statements"]);
}

#[test]
fn keeps_a_group_of_rules_accepted_when_a_copys_selectors_change() {
    let project = Project::new("stylesheets-accepted");
    let edited = Project::new("stylesheets-accepted-edited");

    project
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".c", ".d"))
        .commit();
    edited
        .write("src/one.css", &panel(".a", ".b"))
        .write("src/two.css", &panel(".renamed-title", ".renamed-note"))
        .commit();

    let accepted = format!(
        "{}/2",
        fingerprint(&looking(&project, json!({ "duplicationMinimum": 20 })))
    );
    let document = looking(
        &edited,
        json!({ "duplicationMinimum": 20, "duplicationAccepted": [accepted] }),
    );

    // Selectors are not in the fingerprint, so the group stays accepted, and is not listed (spec
    // TELL-3).
    assert_eq!(document["groups"], json!([]));
    assert!(!notices(&document).contains(&"accepted-group-not-found"));
}
```

```rust edit path=tests/file-list.test.rs
<<<<<<< find
            file("src/App.vue", "vue", true),
            file("src/main.ts", "script", true),
            file("src/styles.css", "other", true),
            file("src/types.d.ts", "declaration", true),
            file("src/view.tsx", "script", true),
=======
            file("src/App.vue", "vue", true),
            file("src/main.ts", "script", true),
            file("src/styles.css", "style", true),
            file("src/types.d.ts", "declaration", true),
            file("src/view.tsx", "script", true),
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --no-fail-fast --test stylesheets --test file-list --bins
```

Expected: FAIL. `--test stylesheets` names no target, and `file-list` still prints the kind `other`
for `src/styles.css`.

- [ ] **Step 3: Write the code**

The reader in a module of its own, the kind, the reading of stylesheets, and the copy-finder taking
their lists and the notices about them:

```toml edit path=Cargo.toml
<<<<<<< find
path = "tests/pieces.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
=======
path = "tests/pieces.rs"

[[test]]
name = "stylesheets"
path = "tests/stylesheets.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
        .files
        .iter()
        .filter(|file| matches!(file.kind, Kind::Script | Kind::Vue) && !reading.marks.generated.contains(&file.path))
        .filter_map(|file| {
            reading
                .scripts
                .read
                .get(&file.path)
                .map(|read| (file.path.as_str(), read.lists.as_slice()))
        })
        .collect();
=======
        .files
        .iter()
        .filter(|file| {
            matches!(file.kind, Kind::Script | Kind::Vue | Kind::Style) && !reading.marks.generated.contains(&file.path)
        })
        .filter_map(|file| {
            let lists = if matches!(file.kind, Kind::Style) {
                reading.sheets.lists.get(&file.path)
            } else {
                reading.scripts.read.get(&file.path).map(|read| &read.lists)
            };

            lists.map(|lists| (file.path.as_str(), lists.as_slice()))
        })
        .collect();
>>>>>>> replace
<<<<<<< find
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(
            [found(ListKind::Properties), found(ListKind::Children)].concat(),
        ))
        .into_iter()
=======
    let pieces: Vec<(Group, String)> = unreported
        .removed(widest(
            [
                found(ListKind::Properties),
                found(ListKind::Children),
                found(ListKind::Rules),
            ]
            .concat(),
        ))
        .into_iter()
>>>>>>> replace
<<<<<<< find

    let mut named = BTreeSet::new();
    let notices = settings
        .accepted
        .iter()
=======

    let mut named = BTreeSet::new();
    let mut notices: Vec<Notice> = settings
        .accepted
        .iter()
>>>>>>> replace
<<<<<<< find
        })
        .collect();

    for group in &mut groups {
=======
        })
        .collect();

    // A template, style block or stylesheet passed over is named only where duplication is looked for
    // (duplication in Vue templates and CSS spec READ-3, READ-4).
    notices.extend(reading.sheets.unread.iter().cloned());

    for group in &mut groups {
>>>>>>> replace
```

```rust edit path=src/files.rs
<<<<<<< find
    /// An HTML page.
    Page,
    /// A `package.json`.
    Manifest,
=======
    /// An HTML page.
    Page,
    /// A stylesheet, read for duplication only (duplication in Vue templates and CSS spec READ-1).
    Style,
    /// A `package.json`.
    Manifest,
>>>>>>> replace
<<<<<<< find
        )]
        let json = name.ends_with(".json");

        if DECLARATION_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
=======
        )]
        let json = name.ends_with(".json");
        #[expect(
            clippy::case_sensitive_file_extension_comparisons,
            reason = "the analyzer matches extensions by case on purpose, as TypeScript and the bundlers do"
        )]
        let css = name.ends_with(".css");

        if DECLARATION_ENDINGS.iter().any(|ending| name.ends_with(ending)) {
>>>>>>> replace
<<<<<<< find
        } else if html {
            Self::Page
        } else if name == "package.json" {
            Self::Manifest
=======
        } else if html {
            Self::Page
        } else if css {
            Self::Style
        } else if name == "package.json" {
            Self::Manifest
>>>>>>> replace
<<<<<<< find
            Self::Mdx => "mdx",
            Self::Page => "page",
            Self::Manifest => "manifest",
            Self::Tsconfig => "tsconfig",
=======
            Self::Mdx => "mdx",
            Self::Page => "page",
            Self::Style => "style",
            Self::Manifest => "manifest",
            Self::Tsconfig => "tsconfig",
>>>>>>> replace
```

```rust edit path=src/forms.rs
<<<<<<< find
    /// A JSX element's or fragment's children, but for a JSX text of white space only.
    Children,
}

=======
    /// A JSX element's or fragment's children, but for a JSX text of white space only.
    Children,
    /// A rule list of plain CSS: a stylesheet's or a style block's top level, or a grouping at-rule's
    /// block (duplication in Vue templates and CSS spec RULE-1).
    Rules,
}

>>>>>>> replace
<<<<<<< find
            Self::Properties => "properties",
            Self::Children => "children",
        }
    }
=======
            Self::Properties => "properties",
            Self::Children => "children",
            Self::Rules => "rules",
        }
    }
>>>>>>> replace
<<<<<<< find
            Self::Properties => "property",
            Self::Children => "JSX child",
        }
    }
=======
            Self::Properties => "property",
            Self::Children => "JSX child",
            Self::Rules => "CSS rule",
        }
    }
>>>>>>> replace
<<<<<<< find
            Self::Properties => "properties",
            Self::Children => "JSX children",
        }
    }
=======
            Self::Properties => "properties",
            Self::Children => "JSX children",
            Self::Rules => "CSS rules",
        }
    }
>>>>>>> replace
<<<<<<< find
}

/// The first bytes of the SHA-256 digest of a form.
fn kept(form: &[u8]) -> [u8; DIGEST] {
    let digest = Sha256::digest(form);
=======
}

/// The first bytes of the SHA-256 digest of the bytes given: a form's, or a file's text (duplication in
/// Vue templates and CSS spec TELL-4).
pub fn digest(bytes: &[u8]) -> [u8; DIGEST] {
    kept(bytes)
}

/// The first bytes of a form's SHA-256 digest.
fn kept(form: &[u8]) -> [u8; DIGEST] {
    let digest = Sha256::digest(form);
>>>>>>> replace
```

```rust edit path=src/graph.rs
<<<<<<< find
        packages,
        scripts,
        resolved,
        entries,
=======
        packages,
        scripts,
        sheets: _,
        resolved,
        entries,
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
mod scripts;
mod stop;
mod timings;
mod tools;
=======
mod scripts;
mod stop;
mod styles;
mod timings;
mod tools;
>>>>>>> replace
```

```rust edit path=src/notice.rs
<<<<<<< find

/// Something a person should know about a run that went on.
#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    /// The kind of notice, a fixed name.
=======

/// Something a person should know about a run that went on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The kind of notice, a fixed name.
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
use crate::scripts::{self, Scripts};
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
=======
use crate::scripts::{self, Scripts};
use crate::stop::Stop;
use crate::styles::{self, Sheets};
use crate::timings::Stages;
use crate::tree::Tree;
>>>>>>> replace
<<<<<<< find
    /// What each file that was read holds.
    pub scripts: Scripts,
    /// Where each import of each file leads, by the file's path, in the order of its imports.
    pub resolved: BTreeMap<String, Vec<Resolution>>,
=======
    /// What each file that was read holds.
    pub scripts: Scripts,
    /// The rule lists of each stylesheet, where duplication is looked for (duplication in Vue templates
    /// and CSS spec READ-1, READ-5).
    pub sheets: Sheets,
    /// Where each import of each file leads, by the file's path, in the order of its imports.
    pub resolved: BTreeMap<String, Vec<Resolution>>,
>>>>>>> replace
<<<<<<< find
    let duplication = Settings::of(handed);
    let scripts = scripts::read(tree, files, &marks.data, duplication.lens(), &mut notices, stages)?;
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolutions = stages.time("resolve", || resolver.resolve(tree.root(), &scripts))?;
=======
    let duplication = Settings::of(handed);
    let scripts = scripts::read(tree, files, &marks.data, duplication.lens(), &mut notices, stages)?;
    let sheets = styles::read(tree, files, &marks.data, &marks.generated, duplication.lens());
    let resolver = stages.time("resolve", || Resolver::new(&listing, &packages, &configs));
    let resolutions = stages.time("resolve", || resolver.resolve(tree.root(), &scripts))?;
>>>>>>> replace
<<<<<<< find
        packages,
        scripts,
        resolved: resolutions,
        entries,
=======
        packages,
        scripts,
        sheets,
        resolved: resolutions,
        entries,
>>>>>>> replace
```

```rust path=src/styles.rs
//! Plain CSS, read for duplication: a stylesheet's text, or a Vue component's plain-CSS style block's,
//! split into its rule lists, each rule with the digests of its form, its size and its place; and the
//! stylesheets of a reading, read by a path of their own (duplication in Vue templates and CSS spec
//! READ-1 to READ-6, RULE-1 to RULE-5, BIG-1, TELL-2, TELL-3).
//!
//! A copy is a run of rules of one rule list: a stylesheet's or style block's top level, or the block
//! of a grouping at-rule (`@media`, `@supports`, `@container`, `@layer`, `@scope` or
//! `@starting-style`). The reader is the analyzer's own and small. It splits a text into tokens as the
//! CSS Syntax Module Level 3 does, and reads rules from them, keeping what CSS's error recovery keeps.
//!
//! A rule's form is written as the reader meets it: a sign for each part of its structure, and each
//! text it compares after its length, so that no two forms run together. A rule's context, the
//! grouping at-rules around it, begins its form, so runs in different contexts never match. A style
//! rule's selectors and a `@keyframes` rule's name are free: its digest holds a mark in their place,
//! and its exact form holds them as they are (spec TELL-2, TELL-3).

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
use crate::tree::Tree;

/// The kind of the notice for a template, style block or stylesheet that can't be read (spec READ-4).
pub const UNREADABLE: &str = "duplication-block-not-read";

/// How deep blocks may nest before a text can't be read (spec READ-6).
const DEPTH: usize = 256;

/// The at-rules whose block is a rule list, which is a context for the rules in it (spec RULE-1).
const GROUPING: [&str; 6] = ["media", "supports", "container", "layer", "scope", "starting-style"];

/// The at-rules whose block holds declarations, which are compared as a style rule's are (spec RULE-4).
const DECLARING: [&str; 9] = [
    "font-face",
    "page",
    "property",
    "counter-style",
    "font-palette-values",
    "font-feature-values",
    "viewport",
    "position-try",
    "view-transition",
];

/// The at-rules that never join a run.
const ALONE: [&str; 3] = ["import", "charset", "namespace"];

/// What a form holds in place of a free part (spec TELL-3).
const MARK: u8 = b'*';

/// Why a block was never closed.
const UNCLOSED: &str = "a block is opened and never closed";

/// Why blocks nest too deep.
const DEEP: &str = "blocks nest more than 256 deep";

/// What reading the stylesheets for duplication found (spec READ-1, READ-4, READ-5).
#[derive(Debug, Default)]
pub struct Sheets {
    /// The rule lists of each stylesheet that was read, by its path.
    pub lists: BTreeMap<String, Vec<List>>,
    /// A notice for each stylesheet that could not be read.
    pub unread: Vec<Notice>,
}

/// Why a text can't be read as plain CSS, with the line where reading stopped (spec READ-4, READ-6).
#[derive(Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// The line, counted from one.
    pub line: usize,
    /// Why, as words that can end a sentence.
    pub why: &'static str,
}

/// Reads every stylesheet of the list that is not data or generated, where duplication is looked for,
/// and none otherwise. A stylesheet that can't be read gets a notice and holds no copy; it never stops
/// the run, and stays in the file list (spec READ-1, READ-2, READ-4, READ-5).
pub fn read(
    tree: &Tree,
    files: &[File],
    data: &BTreeSet<String>,
    generated: &BTreeSet<String>,
    lens: Option<&Lens>,
) -> Sheets {
    let mut sheets = Sheets::default();

    if lens.is_none() {
        return sheets;
    }

    for file in files.iter().filter(|file| {
        matches!(file.kind, Kind::Style) && !data.contains(&file.path) && !generated.contains(&file.path)
    }) {
        let path = &file.path;
        let unread = |why: &str| {
            Notice::new(
                UNREADABLE,
                Some(path.clone()),
                format!("The stylesheet {why}, so it is not looked at for duplication."),
            )
        };
        let owned = match tree.read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                sheets.unread.push(unread("was gone by the time it was read"));

                continue;
            }
            Err(error) => {
                sheets.unread.push(unread(&format!("can't be read ({error})")));

                continue;
            }
        };
        // A byte-order mark at the start of a file is passed over, as a script's is.
        let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&owned);

        let Ok(text) = std::str::from_utf8(bytes) else {
            sheets.unread.push(unread("is not valid UTF-8"));

            continue;
        };

        match lists(text) {
            Ok(lists) => {
                sheets.lists.insert(path.clone(), lists);
            }
            Err(Unreadable { line, why }) => {
                sheets.unread.push(unread(&format!(
                    "can't be read as plain CSS from line {line}, where {why}"
                )));
            }
        }
    }

    sheets
}

/// The rule lists of a text of plain CSS, the lists inside a rule before the list that holds it and the
/// top level last, each rule with its digests, its size and its place; or why the text can't be read
/// (spec READ-4, READ-6, RULE-1 to RULE-4, BIG-1).
pub fn lists(text: &str) -> Result<Vec<List>, Unreadable> {
    let tokens = tokens(text);
    let lines = Lines::of(text);
    let pairs = pairs(&tokens, &lines)?;
    let count = tokens.len();
    let mut reader = Reader {
        text,
        tokens,
        pairs,
        lines,
        lists: Vec::new(),
    };

    reader.rules(0, count, &[]);

    Ok(reader.lists)
}

/// What a token is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    /// A name, such as `color` or `--gap`.
    Ident,
    /// A name and the `(` after it, such as `rgb(`.
    Function,
    /// `@` and a name, such as `@media`.
    AtKeyword,
    /// `#` and a name, such as `#fff`.
    Hash,
    /// A quoted string, its quotes included.
    Quoted,
    /// An unquoted `url(…)`, whole.
    Url,
    /// A number, a percentage or a dimension, such as `2`, `50%` or `1.5rem`.
    Number,
    /// Any other character, such as `.`, `>` or `!`.
    Delim,
    /// `:`.
    Colon,
    /// `;`.
    Semicolon,
    /// `,`.
    Comma,
    /// `(`, `[` or `{`.
    Open(u8),
    /// `)`, `]` or `}`.
    Close(u8),
}

/// One token: what it is, and its first byte and the byte after its last in the text.
#[derive(Clone, Copy, Debug)]
struct Token {
    /// What it is.
    sort: Sort,
    /// Its first byte.
    start: usize,
    /// The byte after its last.
    end: usize,
}

/// The tokens of a text, white space and comments left out (CSS Syntax Module Level 3, section 4).
fn tokens(text: &str) -> Vec<Token> {
    let mut scanner = Scanner {
        bytes: text.as_bytes(),
        at: 0,
    };
    let mut found = Vec::new();

    while let Some(byte) = scanner.peek(0) {
        let start = scanner.at;

        if let Some(sort) = scanner.next(byte) {
            found.push(Token {
                sort,
                start,
                end: scanner.at,
            });
        }
    }

    found
}

/// A place in a text's bytes, as the tokens are read from it.
struct Scanner<'t> {
    /// The text's bytes.
    bytes: &'t [u8],
    /// The place.
    at: usize,
}

impl Scanner<'_> {
    /// The byte the number given of bytes past the place, where the text holds one.
    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    /// Whether the bytes from the place on begin with the text given.
    fn sees(&self, text: &str) -> bool {
        self.bytes[self.at..].starts_with(text.as_bytes())
    }

    /// Passes over the token, the white space or the comment at the place, which begins with the byte
    /// given, and gives what the token is; none for white space or a comment.
    fn next(&mut self, byte: u8) -> Option<Sort> {
        if byte.is_ascii_whitespace() {
            self.at += 1;

            return None;
        }

        if self.sees("/*") {
            // A comment never closed runs to the end of the text, as CSS reads one.
            self.at = self.bytes[self.at + 2..]
                .windows(2)
                .position(|pair| pair == b"*/")
                .map_or(self.bytes.len(), |found| self.at + 2 + found + 2);

            return None;
        }

        let sort = match byte {
            b'"' | b'\'' => {
                self.quoted(byte);

                Sort::Quoted
            }
            _ if self.starts_number() => {
                self.number();

                Sort::Number
            }
            _ if self.sees("<!--") || self.sees("-->") => {
                self.at += if byte == b'<' { 4 } else { 3 };

                Sort::Delim
            }
            _ if self.starts_name(0) => self.word(),
            b'#' if self.name_byte(1) => {
                self.at += 1;
                self.name();

                Sort::Hash
            }
            b'@' if self.starts_name(1) => {
                self.at += 1;
                self.name();

                Sort::AtKeyword
            }
            b'(' | b'[' | b'{' => {
                self.at += 1;

                Sort::Open(byte)
            }
            b')' | b']' | b'}' => {
                self.at += 1;

                Sort::Close(byte)
            }
            b':' => {
                self.at += 1;

                Sort::Colon
            }
            b';' => {
                self.at += 1;

                Sort::Semicolon
            }
            b',' => {
                self.at += 1;

                Sort::Comma
            }
            _ => {
                self.at += 1;

                Sort::Delim
            }
        };

        Some(sort)
    }

    /// Whether the byte the number given of bytes past the place begins a name's first character: a
    /// letter, `_`, a character past ASCII, or an escape.
    fn name_begins(&self, ahead: usize) -> bool {
        match self.peek(ahead) {
            Some(b'\\') => !matches!(self.peek(ahead + 1), None | Some(b'\n' | b'\r' | 0x0C)),
            Some(byte) => byte.is_ascii_alphabetic() || byte == b'_' || byte >= 0x80,
            None => false,
        }
    }

    /// Whether the byte the number given of bytes past the place can be in a name: a name's first
    /// character, a digit, or `-`.
    fn name_byte(&self, ahead: usize) -> bool {
        self.name_begins(ahead)
            || self
                .peek(ahead)
                .is_some_and(|byte| byte.is_ascii_digit() || byte == b'-')
    }

    /// Whether a name begins the number given of bytes past the place, `-` and `--` before its first
    /// character included.
    fn starts_name(&self, ahead: usize) -> bool {
        match self.peek(ahead) {
            Some(b'-') => self.peek(ahead + 1) == Some(b'-') || self.name_begins(ahead + 1),
            _ => self.name_begins(ahead),
        }
    }

    /// Whether a number begins at the place: a digit, or `.`, `+` or `-` before one.
    fn starts_number(&self) -> bool {
        let digit = |ahead: usize| self.peek(ahead).is_some_and(|byte| byte.is_ascii_digit());

        match self.peek(0) {
            Some(b'+' | b'-') => digit(1) || (self.peek(1) == Some(b'.') && digit(2)),
            Some(b'.') => digit(1),
            _ => digit(0),
        }
    }

    /// Passes over a name.
    fn name(&mut self) {
        while self.name_byte(0) {
            self.at += if self.peek(0) == Some(b'\\') { 2 } else { 1 };
        }
    }

    /// Passes over the digits at the place.
    fn digits(&mut self) {
        while self.peek(0).is_some_and(|byte| byte.is_ascii_digit()) {
            self.at += 1;
        }
    }

    /// Passes over a number, and the unit or `%` after it.
    fn number(&mut self) {
        let digit = |scanner: &Self, ahead: usize| scanner.peek(ahead).is_some_and(|byte| byte.is_ascii_digit());

        if matches!(self.peek(0), Some(b'+' | b'-')) {
            self.at += 1;
        }

        self.digits();

        if self.peek(0) == Some(b'.') && digit(self, 1) {
            self.at += 1;
            self.digits();
        }

        if matches!(self.peek(0), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.peek(1), Some(b'+' | b'-')));

            if digit(self, 1 + sign) {
                self.at += 1 + sign;
                self.digits();
            }
        }

        if self.starts_name(0) {
            self.name();
        } else if self.peek(0) == Some(b'%') {
            self.at += 1;
        }
    }

    /// Passes over a quoted string, which ends at its closing quote, before a line break it does not
    /// escape, or at the end of the text.
    fn quoted(&mut self, quote: u8) {
        self.at += 1;

        while let Some(byte) = self.peek(0) {
            match byte {
                b'\n' | b'\r' | 0x0C => return,
                b'\\' if self.sees("\\\r\n") => self.at += 3,
                b'\\' => self.at = (self.at + 2).min(self.bytes.len()),
                _ if byte == quote => {
                    self.at += 1;

                    return;
                }
                _ => self.at += 1,
            }
        }
    }

    /// Passes over a name and what follows it that makes it a function or an unquoted `url(…)`.
    fn word(&mut self) -> Sort {
        let start = self.at;

        self.name();

        if self.peek(0) != Some(b'(') {
            return Sort::Ident;
        }

        let url = self.bytes[start..self.at].eq_ignore_ascii_case(b"url");

        self.at += 1;

        let mut ahead = 0;

        while self.peek(ahead).is_some_and(|byte| byte.is_ascii_whitespace()) {
            ahead += 1;
        }

        if !url || matches!(self.peek(ahead), Some(b'"' | b'\'')) {
            return Sort::Function;
        }

        // An unquoted URL runs to its `)`, or to the end of the text.
        while let Some(byte) = self.peek(0) {
            self.at += 1;

            match byte {
                b')' => break,
                b'\\' if self.peek(0).is_some() => self.at += 1,
                _ => {}
            }
        }

        Sort::Url
    }
}

/// For each token that opens a block, the place of the token that closes it; for any other, none. A
/// closing token that does not close the innermost open block is an ordinary token, as CSS reads one. A
/// block never closed, or blocks nested past the limit, make the text unreadable (spec READ-4, READ-6).
fn pairs(tokens: &[Token], lines: &Lines<'_>) -> Result<Vec<Option<usize>>, Unreadable> {
    let line = |token: &Token| lines.at(u32::try_from(token.start).unwrap_or(u32::MAX));
    let mut pairs = vec![None; tokens.len()];
    let mut open: Vec<(usize, u8)> = Vec::new();

    for (at, token) in tokens.iter().enumerate() {
        let closer = match token.sort {
            Sort::Function | Sort::Open(b'(') => Some(b')'),
            Sort::Open(b'[') => Some(b']'),
            Sort::Open(_) => Some(b'}'),
            _ => None,
        };

        if let Some(closer) = closer {
            if open.len() == DEPTH {
                return Err(Unreadable {
                    line: line(token),
                    why: DEEP,
                });
            }

            open.push((at, closer));
        } else if let Sort::Close(byte) = token.sort
            && open.last().is_some_and(|&(_, closer)| closer == byte)
            && let Some((from, _)) = open.pop()
        {
            pairs[from] = Some(at);
        }
    }

    match open.last() {
        Some(&(from, _)) => Err(Unreadable {
            line: line(&tokens[from]),
            why: UNCLOSED,
        }),
        None => Ok(pairs),
    }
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

/// What the rules of one text are read from.
struct Reader<'t> {
    /// The text.
    text: &'t str,
    /// Its tokens.
    tokens: Vec<Token>,
    /// For each token that opens a block, the place of the token that closes it.
    pairs: Vec<Option<usize>>,
    /// Where its lines begin.
    lines: Lines<'t>,
    /// The rule lists read so far.
    lists: Vec<List>,
}

impl Reader<'_> {
    /// Reads the rule list of the tokens from `from` up to `to`, in the context given, and adds it to
    /// the lists after the lists inside its rules; gives each of its rules' forms, without the context.
    fn rules(&mut self, from: usize, to: usize, context: &[u8]) -> Vec<Form> {
        let mut items = Vec::new();
        let mut forms = Vec::new();
        let mut at = from;

        while at < to {
            let (next, rule) = if self.tokens[at].sort == Sort::AtKeyword {
                self.at_rule(at, to, context)
            } else {
                self.style_rule(at, to)
            };

            if let Some((form, joins, last)) = rule {
                items.push(self.item(at, last, context, &form, joins));
                forms.push(form);
            }

            at = next;
        }

        self.lists.push(List {
            kind: ListKind::Rules,
            items,
        });

        forms
    }

    /// Reads the style rule that begins at `from`, its selectors free; gives the place after it, and the
    /// rule, none where no block follows its selectors, which CSS drops (spec RULE-2, RULE-3).
    fn style_rule(&self, from: usize, to: usize) -> (usize, Option<Rule>) {
        let open = self.stop(from, to, false);

        if open == to {
            return (to, None);
        }

        let close = self.close(open);
        let mut form = Form::default();

        form.sign(b'R');
        form.free(&self.spaced(from, open, false));
        form.append(&self.block(open + 1, close));

        (close + 1, Some((form, true, close)))
    }

    /// Reads the at-rule that begins at `from`, in the context given: a grouping at-rule's block as a
    /// rule list of its own, in its context with the at-rule added, a `@keyframes` rule with its name
    /// free, a block of declarations as a style rule's, and any other block as its tokens. Gives the
    /// place after it, and the rule (spec RULE-1, RULE-4).
    fn at_rule(&mut self, from: usize, to: usize, context: &[u8]) -> (usize, Option<Rule>) {
        let name = self.name(from);
        let end = self.stop(from + 1, to, true);
        let prelude = self.spaced(from + 1, end, false);
        let mut form = Form::default();

        if end == to || self.tokens[end].sort == Sort::Semicolon {
            form.sign(b'S');
            form.part(&name);
            form.part(&prelude);

            let last = end.min(to - 1);

            return (last + 1, Some((form, !ALONE.contains(&name.as_str()), last)));
        }

        let close = self.close(end);

        if GROUPING.contains(&name.as_str()) {
            let mut inner = Form::default();

            inner.sign(b'G');
            inner.part(&name);
            inner.part(&prelude);

            let mut within = context.to_vec();

            within.extend_from_slice(&inner.exact);
            form.append(&inner);
            form.sign(b'[');

            for rule in self.rules(end + 1, close, &within) {
                form.append(&rule);
            }

            form.sign(b']');
        } else if keyframes(&name) {
            form.sign(b'K');
            form.part(&name);
            form.free(&prelude);
            form.append(&self.block(end + 1, close));
        } else {
            form.sign(b'A');
            form.part(&name);
            form.part(&prelude);
            form.append(&self.at_block(&name, end + 1, close));
        }

        (close + 1, Some((form, true, close)))
    }

    /// The form of an at-rule's block: its contents as a style rule's block holds them where the
    /// at-rule is one the reader knows, and otherwise each of its tokens as it is (spec RULE-4).
    fn at_block(&self, name: &str, from: usize, to: usize) -> Form {
        if GROUPING.contains(&name) || DECLARING.contains(&name) || keyframes(name) {
            return self.block(from, to);
        }

        let mut form = Form::default();

        form.sign(b'{');

        for at in from..to {
            form.part(&self.raw(at));
        }

        form.sign(b'}');

        form
    }

    /// The form of a block's contents, the tokens from `from` up to `to`: its declarations, nested
    /// rules and at-rules in order, each nested rule's selectors exactly, and what it holds that is
    /// neither kept as its text (spec RULE-2 to RULE-4, READ-4).
    fn block(&self, from: usize, to: usize) -> Form {
        let mut form = Form::default();
        let mut at = from;

        form.sign(b'{');

        while at < to {
            let declares =
                self.tokens[at].sort == Sort::Ident && at + 1 < to && self.tokens[at + 1].sort == Sort::Colon;

            at = match self.tokens[at].sort {
                Sort::Semicolon => at + 1,
                Sort::AtKeyword => self.nested_at(at, to, &mut form),
                _ if declares => self.declaration(at, to, &mut form),
                _ => self.nested(at, to, &mut form),
            };
        }

        form.sign(b'}');

        form
    }

    /// Writes the declaration that begins at `from` and gives the place after it: its property's name,
    /// in lower case unless it is a custom property, its value with `!important` taken off, and whether
    /// it had it. One whose value holds a block and that is not a custom property is a nested rule, as
    /// CSS reads one (spec RULE-2, RULE-3).
    fn declaration(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let (end, blocked) = self.end(from, to);
        let name = self.raw(from);
        let custom = name.starts_with("--");

        if blocked && !custom {
            return self.nested(from, to, form);
        }

        let mut value = end;
        let important = value >= from + 4
            && self.tokens[value - 2].sort == Sort::Delim
            && self.raw(value - 2) == "!"
            && self.tokens[value - 1].sort == Sort::Ident
            && self.raw(value - 1).eq_ignore_ascii_case("important");

        if important {
            value -= 2;
        }

        form.sign(b'D');
        form.part(&if custom { name } else { name.to_ascii_lowercase() });
        form.part(&self.spaced(from + 2, value, true));
        form.sign(if important { b'!' } else { b'.' });

        if end == to { to } else { end + 1 }
    }

    /// Writes the nested rule that begins at `from`, its selectors exactly, or, where a `;` or the end
    /// of the block comes before its block, what lies before them as its text; gives the place after it
    /// (spec RULE-3, RULE-4, READ-4).
    fn nested(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let stop = self.stop(from, to, true);

        if stop < to && self.tokens[stop].sort == Sort::Open(b'{') {
            let close = self.close(stop);

            form.sign(b'N');
            form.part(&self.spaced(from, stop, false));
            form.append(&self.block(stop + 1, close));

            return close + 1;
        }

        form.sign(b'T');
        form.part(&self.spaced(from, stop, false));

        if stop == to { to } else { stop + 1 }
    }

    /// Writes the at-rule nested in a block that begins at `from` and gives the place after it (spec
    /// RULE-3, RULE-4).
    fn nested_at(&self, from: usize, to: usize, form: &mut Form) -> usize {
        let name = self.name(from);
        let end = self.stop(from + 1, to, true);

        form.sign(b'A');
        form.part(&name);
        form.part(&self.spaced(from + 1, end, false));

        if end < to && self.tokens[end].sort == Sort::Open(b'{') {
            let close = self.close(end);

            form.append(&self.at_block(&name, end + 1, close));

            return close + 1;
        }

        form.sign(b';');

        if end == to { to } else { end + 1 }
    }

    /// The place of the first `{`, or with `semicolon` the first `;` too, from `from` up to `to` that no
    /// other block holds; `to` where there is none.
    fn stop(&self, from: usize, to: usize, semicolon: bool) -> usize {
        let mut at = from;

        while at < to {
            match self.tokens[at].sort {
                Sort::Open(b'{') => return at,
                Sort::Semicolon if semicolon => return at,
                Sort::Open(_) | Sort::Function => at = self.close(at) + 1,
                _ => at += 1,
            }
        }

        to
    }

    /// The place of the first `;` from `from` up to `to` that no block holds, `to` where there is none,
    /// and whether a `{` block comes before it.
    fn end(&self, from: usize, to: usize) -> (usize, bool) {
        let mut at = from;
        let mut blocked = false;

        while at < to {
            match self.tokens[at].sort {
                Sort::Semicolon => return (at, blocked),
                Sort::Open(byte) => {
                    blocked |= byte == b'{';
                    at = self.close(at) + 1;
                }
                Sort::Function => at = self.close(at) + 1,
                _ => at += 1,
            }
        }

        (to, blocked)
    }

    /// The place of the token that closes the block the token at `open` opens.
    fn close(&self, open: usize) -> usize {
        self.pairs[open].unwrap_or(open)
    }

    /// The name of the at-keyword at a place, without its `@`, in lower case as CSS reads it.
    fn name(&self, at: usize) -> String {
        self.raw(at).trim_start_matches('@').to_ascii_lowercase()
    }

    /// A token's text as it is written, with each line break in it read as LF (spec RULE-2).
    fn raw(&self, at: usize) -> String {
        let token = self.tokens[at];
        let piece = self.text.get(token.start..token.end).unwrap_or_default();

        if piece.contains('\r') {
            piece.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            piece.to_owned()
        }
    }

    /// The tokens from `from` up to `to` as one text, collapsed: each as it is written, and one space
    /// between two that white space or a comment part; with `tight`, none next to a `,`, a `(` or a `)`
    /// (spec RULE-1, RULE-2).
    fn spaced(&self, from: usize, to: usize, tight: bool) -> String {
        let mut text = String::new();

        for at in from..to {
            if at > from {
                let before = self.tokens[at - 1];
                let token = self.tokens[at];
                let parted = before.end < token.start;
                let tightened = tight
                    && (matches!(
                        before.sort,
                        Sort::Comma | Sort::Function | Sort::Open(b'(') | Sort::Close(b')')
                    ) || matches!(token.sort, Sort::Comma | Sort::Open(b'(') | Sort::Close(b')')));

                if parted && !tightened {
                    text.push(' ');
                }
            }

            text.push_str(&self.raw(at));
        }

        text
    }

    /// The line a byte lies on, counted from one.
    fn line(&self, offset: usize) -> usize {
        self.lines.at(u32::try_from(offset).unwrap_or(u32::MAX))
    }

    /// One rule of a list, the tokens from `first` to `last`, with its form after its context, its size
    /// and its place (spec BIG-1).
    fn item(&self, first: usize, last: usize, context: &[u8], form: &Form, joins: bool) -> Item {
        let digest = |part: &[u8]| forms::digest(&[context, part].concat());
        let mut count = 0;
        let mut previous = None;

        for token in &self.tokens[first..=last] {
            let on = self.line(token.start);
            let off = self.line(token.end.saturating_sub(1).max(token.start));

            count += u64::try_from(off - on).unwrap_or(u64::MAX) + u64::from(previous != Some(on));
            previous = Some(off);
        }

        let start = self.tokens[first].start;
        let end = self.tokens[last].end;
        let line = self.line(start);
        let end_line = self.line(end.saturating_sub(1));

        Item {
            digest: digest(&form.loose),
            exact: digest(&form.exact),
            joins,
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

/// Whether an at-rule is a `@keyframes` rule, under its own name or a vendor's.
fn keyframes(name: &str) -> bool {
    name == "keyframes" || (name.starts_with('-') && name.ends_with("-keyframes"))
}

#[cfg(test)]
mod tests;
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --no-fail-fast --test stylesheets --test file-list --bins
```

Expected: PASS, the reader's unit tests among the binary's.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "feat(duplication): find groups of copied rules in stylesheets"
```

Expected: every gate passes, and one commit.

### Task 2: Read Vue components' plain-CSS style blocks

**Implements:** READ-3 to READ-5, RULE-5, TELL-1, TRY-1, TRY-2

**Test:** `cargo test --release --locked --test style-blocks`

**Files:**
- Create: `tests/style-blocks.rs`
- Modify: `src/pages.rs`, `src/scripts.rs`, `src/duplication.rs`, `Cargo.toml`

**Interfaces:**
- Consumes: `styles::lists`, `styles::UNREADABLE`, `forms::append`, `pages::Block`.
- Produces:
  - `pages::Skipped::Block { name: &'static str, line: usize, language: String }`.
  - `pages::Skipped::Unreadable { name: &'static str, line: usize, at: usize, why: &'static str }`,
    with `name` `style` here and `template` in plan 2.
  - `scripts::Scripts::blocks: Vec<Notice>`.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/style-blocks.rs
//! Runs the built binary's `duplication`, `audit` and `graph` on made-up projects with Vue components,
//! and checks the groups of rules their plain-CSS style blocks hold, with a stylesheet's, and what is
//! said of a style block that is not read (duplication in Vue templates and CSS spec READ-3 to READ-5,
//! RULE-5, BIG-4, TELL-1, TRY-1, TRY-2).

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

/// Two rules under the class given, lines 10 to 19 of a component: a run of 29 tokens.
fn rules(class: &str) -> String {
    format!(
        ".{class} {{\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}}\n\n.{class} svg {{\n  flex: none;\n  \
         width: 1rem;\n}}\n"
    )
}

/// A component whose style block's start tag and content are given, on line 9.
fn component(style: &str, content: &str) -> String {
    format!(
        "<template>\n  <div class=\"panel\">{{{{ title }}}}</div>\n</template>\n\n<script setup lang=\"ts\">\n\
         defineProps<{{ title: string }}>();\n</script>\n\n{style}\n{content}</style>\n"
    )
}

#[test]
fn finds_the_same_rules_in_two_style_blocks_and_a_stylesheet() {
    let project = Project::new("style-blocks-found");

    project
        .write("src/SetsPanel.vue", &component("<style scoped>", &rules("sets-note")))
        .write("src/ExtrasPanel.vue", &component("<style>", &rules("extras-note")))
        .write(
            "src/OtherPanel.vue",
            &component("<style lang=\"css\">", &rules("other-note")),
        )
        .write("src/shared.css", &rules("shared-note"))
        .commit();

    // The rules are counted in the file, and a style block's rules and a stylesheet's can be copies
    // (spec READ-5, RULE-5).
    assert_eq!(
        groups(&looking(&project, json!({ "duplicationMinimum": 20 }))),
        [(
            "rules",
            2,
            vec![
                ("src/ExtrasPanel.vue", 10, 19),
                ("src/OtherPanel.vue", 10, 19),
                ("src/SetsPanel.vue", 10, 19),
                ("src/shared.css", 1, 10),
            ]
        )]
    );
}

#[test]
fn names_a_style_block_in_another_language_and_passes_over_one_with_a_src() {
    let project = Project::new("style-blocks-languages");

    project
        .write("src/Sass.vue", &component("<style lang=\"scss\">", &rules("a")))
        .write("src/Linked.vue", &component("<style src=\"./linked.css\">", ""))
        .write("src/linked.css", &rules("b"))
        .write("src/plain.css", &rules("c"))
        .commit();

    let document = looking(&project, json!({ "duplicationMinimum": 20 }));

    // The `scss` block is named and not read; the block with a `src` gets no notice, and the stylesheet
    // it names is read as any is (spec READ-3).
    assert_eq!(
        said(&document, "vue-block-not-read"),
        [(
            "src/Sass.vue",
            "The style block on line 9 is in the language `scss`, which the analyzer does not read, so it is not \
             looked at for duplication."
        )]
    );
    assert_eq!(
        groups(&document),
        [("rules", 2, vec![("src/linked.css", 1, 10), ("src/plain.css", 1, 10)])]
    );
}

#[test]
fn names_a_style_block_it_cannot_read_and_keeps_the_components_other_findings() {
    let script = "<script lang=\"ts\">\nexport const unused = 1;\n\nexport function total(items: number[]) {\n  \
                  const sum = items.reduce((all, item) => all + item, 0);\n  const tax = sum * 0.2;\n  \
                  console.log(sum, tax);\n  return sum + tax;\n}\n</script>\n";
    let broken = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n</style>\n");
    let fixed = format!("{script}\n<style>\n.a {{ color: red; }}\n\n.b {{\n  margin: 0;\n}}\n</style>\n");
    let run = |name: &str, first: &str| {
        let project = Project::new(name);

        project
            .write(
                "package.json",
                "{ \"name\": \"panels\" }
",
            )
            .write("src/First.vue", first)
            .write("src/Second.vue", script)
            .commit();

        let hand_off = declaring(&project, json!({ "duplicationMinimum": 20 }));

        audited(&project, &["--hand-off", &hand_off])
    };
    let broken_run = run("style-blocks-broken", &broken);
    let fixed_run = run("style-blocks-fixed", &fixed);

    // The run goes on, and the component's dead-code and script duplication findings are what they are
    // with the block fixed (spec READ-4).
    assert_eq!(results(&broken_run), results(&fixed_run));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "duplication"));
    assert!(results(&broken_run).iter().any(|(rule, _)| *rule == "unused-file"));
    assert_eq!(
        broken_run["invocations"][0]["toolExecutionNotifications"]
            .as_array()
            .expect("a list of notifications")
            .iter()
            .filter(|notice| notice["descriptor"]["id"] == json!("duplication-block-not-read"))
            .map(|notice| notice["message"]["text"].as_str().expect("a sentence"))
            .collect::<Vec<&str>>(),
        [
            "The style block on line 12 can't be read from line 15, where a block is opened and never closed, so it \
          is not looked at for duplication."
        ]
    );
}

#[test]
fn names_no_style_block_in_graph_or_where_no_duplication_is_looked_for() {
    let project = Project::new("style-blocks-graph");

    project
        .write("src/Sass.vue", &component("<style lang=\"scss\">", &rules("a")))
        .write("src/Broken.vue", &component("<style>", ".a {\n"))
        .commit();

    let looked = declaring(&project, json!({ "duplicationMinimum": 20 }));
    let not_looked = declaring(&project, json!({}));
    let graph = |hand_off: &str| {
        printed(&project.run(|binary| {
            binary.args(["--hand-off", hand_off]);
        }))
    };
    let looked_graph = graph(&looked);

    // `graph` prints the same with duplication looked for and without, and no notice of a style block
    // (spec READ-3, READ-5).
    assert_eq!(looked_graph, graph(&not_looked));
    assert!(!notices(&looked_graph).contains(&"vue-block-not-read"));
    assert!(!notices(&looked_graph).contains(&"duplication-block-not-read"));

    // With no `duplicationMinimum`, no style block is read or named.
    let run = audited(&project, &["--hand-off", &not_looked]);
    let kinds: Vec<&str> = run["invocations"][0]["toolExecutionNotifications"]
        .as_array()
        .expect("a list of notifications")
        .iter()
        .map(|notice| notice["descriptor"]["id"].as_str().expect("a kind"))
        .collect();

    assert!(!kinds.contains(&"vue-block-not-read"));
    assert!(!kinds.contains(&"duplication-block-not-read"));
}

#[test]
fn finds_the_same_groups_in_components_with_crlf_and_with_lf() {
    let lf = Project::new("style-blocks-lf");
    let crlf = Project::new("style-blocks-crlf");
    let first = component("<style>", &rules("a"));
    let second = component("<style>", &rules("b"));

    lf.write("src/A.vue", &first).write("src/B.vue", &second).commit();
    crlf.write("src/A.vue", &first.replace('\n', "\r\n"))
        .write("src/B.vue", &second.replace('\n', "\r\n"))
        .commit();

    let lf_document = looking(&lf, json!({ "duplicationMinimum": 20 }));
    let crlf_document = looking(&crlf, json!({ "duplicationMinimum": 20 }));

    // Line endings change neither the groups nor their fingerprints (duplication spec DUP-5).
    assert_eq!(groups(&lf_document), groups(&crlf_document));
    assert_eq!(
        lf_document["groups"][0]["fingerprint"],
        crlf_document["groups"][0]["fingerprint"]
    );
    assert_eq!(groups(&lf_document).len(), 1);
}
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --test style-blocks
```

Expected: FAIL. `--test style-blocks` names no target; with it registered, no style block's rules
are read and no notice names one.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
path = "tests/stylesheets.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
=======
path = "tests/stylesheets.rs"

[[test]]
name = "style-blocks"
path = "tests/style-blocks.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
    // A template, style block or stylesheet passed over is named only where duplication is looked for
    // (duplication in Vue templates and CSS spec READ-3, READ-4).
    notices.extend(reading.sheets.unread.iter().cloned());

=======
    // A template, style block or stylesheet passed over is named only where duplication is looked for
    // (duplication in Vue templates and CSS spec READ-3, READ-4).
    notices.extend(reading.scripts.blocks.iter().cloned());
    notices.extend(reading.sheets.unread.iter().cloned());

>>>>>>> replace
```

```rust edit path=src/pages.rs
<<<<<<< find
//! Reading the files that hold scripts inside another format: a Vue component's script blocks, an MDX
//! document's `import` and `export … from` statements, and an HTML page's script elements (spec PARSE-3
//! to PARSE-5, IMP-1).
//!
//! Each reader is the analyzer's own and small. It finds only what the analyzer needs from its format,
=======
//! Reading the files that hold scripts inside another format: a Vue component's script blocks, an MDX
//! document's `import` and `export … from` statements, and an HTML page's script elements (spec PARSE-3
//! to PARSE-5, IMP-1); and, where duplication is looked for, a Vue component's plain-CSS style blocks
//! (duplication in Vue templates and CSS spec READ-3 to READ-5).
//!
//! Each reader is the analyzer's own and small. It finds only what the analyzer needs from its format,
>>>>>>> replace
<<<<<<< find
use crate::functions;
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Read, Used};

/// The elements of an HTML page whose content is text a browser does not read as markup.
=======
use crate::functions;
use crate::imports::{self, Broken, DEFAULT, EVERY, Form, Import, Name, Read, Used};
use crate::styles;

/// The elements of an HTML page whose content is text a browser does not read as markup.
>>>>>>> replace
<<<<<<< find
    /// as one.
    Statement { line: usize },
}

/// The script blocks of a Vue component: each block's `src` and the imports and names of its content,
/// in the language its `lang` names; a block in another language is passed over. A block that does not
/// parse makes the component not parse, at the block's line in the file (spec PARSE-3).
///
/// The component's default export is the component, which is never reported, so it is not among its
=======
    /// as one.
    Statement { line: usize },
    /// A Vue template or style block in a language the analyzer does not read for duplication, with its
    /// tag's name, its line and its `lang` (duplication in Vue templates and CSS spec READ-3).
    Block {
        name: &'static str,
        line: usize,
        language: String,
    },
    /// A Vue template or style block that can't be read, with its tag's name, its line, the line where
    /// reading stopped and why (duplication in Vue templates and CSS spec READ-4).
    Unreadable {
        name: &'static str,
        line: usize,
        at: usize,
        why: &'static str,
    },
}

/// The script blocks of a Vue component: each block's `src` and the imports and names of its content,
/// in the language its `lang` names; a block in another language is passed over. A block that does not
/// parse makes the component not parse, at the block's line in the file (spec PARSE-3). With a lens,
/// its plain-CSS style blocks' rule lists too (duplication in Vue templates and CSS spec READ-5).
///
/// The component's default export is the component, which is never reported, so it is not among its
>>>>>>> replace
<<<<<<< find
    }

    read.named = read
        .exports
=======
    }

    if lens.is_some() {
        for block in blocks.iter().filter(|block| block.tag.name == "style") {
            styled(text, block, &mut read, &mut skipped);
        }
    }

    read.named = read
        .exports
>>>>>>> replace
<<<<<<< find

    Ok((read, skipped))
}

=======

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
                above,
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

>>>>>>> replace
```

```rust edit path=src/scripts.rs
<<<<<<< find
use crate::pages::{self, Skipped};
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
=======
use crate::pages::{self, Skipped};
use crate::stop::Stop;
use crate::styles;
use crate::timings::Stages;
use crate::tree::Tree;
>>>>>>> replace
<<<<<<< find
    /// The listed files that were gone by the time they were read, which leave the list (spec LIST-3).
    pub gone: BTreeSet<String>,
}

=======
    /// The listed files that were gone by the time they were read, which leave the list (spec LIST-3).
    pub gone: BTreeSet<String>,
    /// The notices for the Vue template and style blocks passed over, which only duplication gives
    /// (duplication in Vue templates and CSS spec READ-3, READ-4).
    pub blocks: Vec<Notice>,
}

>>>>>>> replace
<<<<<<< find
///
/// With a lens, each script's and Vue block's statement lists are read through it (duplication spec
/// COPY-4, COPY-5).
pub fn read(
    tree: &Tree,
=======
///
/// With a lens, each script's and Vue block's statement lists are read through it (duplication spec
/// COPY-4, COPY-5), and each Vue component's style blocks are read, and what they pass over named in
/// notices of their own (duplication in Vue templates and CSS spec READ-3 to READ-5).
pub fn read(
    tree: &Tree,
>>>>>>> replace
<<<<<<< find
        match stages.time("scriptsParse", || one(file, bytes, lens)) {
            Ok((read, skipped)) => {
                notices.extend(skipped.into_iter().map(|each| passed_over(&file.path, each)));
                scripts.read.insert(file.path.clone(), read);
            }
=======
        match stages.time("scriptsParse", || one(file, bytes, lens)) {
            Ok((read, skipped)) => {
                for each in skipped {
                    let looked = matches!(each, Skipped::Block { .. } | Skipped::Unreadable { .. });
                    let notice = passed_over(&file.path, each);

                    if looked {
                        scripts.blocks.push(notice);
                    } else {
                        notices.push(notice);
                    }
                }

                scripts.read.insert(file.path.clone(), read);
            }
>>>>>>> replace
<<<<<<< find
}

/// The notice for what a reader passed over (spec PARSE-3, PARSE-4).
fn passed_over(path: &str, skipped: Skipped) -> Notice {
    match skipped {
=======
}

/// The notice for what a reader passed over (spec PARSE-3, PARSE-4; duplication in Vue templates and
/// CSS spec READ-3, READ-4).
fn passed_over(path: &str, skipped: Skipped) -> Notice {
    match skipped {
>>>>>>> replace
<<<<<<< find
                "Line {line} begins like an `import` or `export` statement and does not parse as one, so it is \
                 read as text."
            ),
        ),
=======
                "Line {line} begins like an `import` or `export` statement and does not parse as one, so it is \
                 read as text."
            ),
        ),
        Skipped::Block { name, line, language } => Notice::new(
            "vue-block-not-read",
            Some(path.to_owned()),
            format!(
                "The {name} block on line {line} is in the language `{language}`, which the analyzer does not \
                 read, so it is not looked at for duplication."
            ),
        ),
        Skipped::Unreadable { name, line, at, why } => Notice::new(
            styles::UNREADABLE,
            Some(path.to_owned()),
            format!(
                "The {name} block on line {line} can't be read from line {at}, where {why}, so it is not looked \
                 at for duplication."
            ),
        ),
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --test style-blocks
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "feat(duplication): read the rules of Vue components' plain-CSS style blocks"
```

Expected: every gate passes, and one commit.

### Task 3: Compare groups of rules with the base

**Implements:** READ-4, TELL-2, TELL-4, TRY-1

**Test:** `cargo test --release --locked --test rules-base`

**Files:**
- Create: `tests/rules-base.rs`
- Modify: `src/inherit.rs`, `src/audit.rs`, `src/scripts.rs`, `src/styles.rs`, `Cargo.toml`

**Interfaces:**
- Consumes: `Scripts::blocks`, `Sheets::unread`, `styles::UNREADABLE`, `forms::digest`,
  `duplication::Group::kind`.
- Produces:
  - `scripts::Scripts::texts` and `styles::Sheets::texts`, `BTreeMap<String, [u8; DIGEST]>`.
  - `inherit::duplicated` takes the working reading first.
  - The notice `duplication-not-compared` for groups of rules.
  - `audit::printed` prints the base's notices about style blocks and stylesheets as base notices.

- [ ] **Step 1: Write the failing tests**

```rust path=tests/rules-base.rs
//! Runs the built binary's `audit --base` on made-up projects with stylesheets and Vue style blocks, and
//! checks how groups of rules are marked against the base: by their copies' exact forms, and all new
//! where the branch changed a file with a block the base could not read (duplication in Vue templates
//! and CSS spec READ-4, TELL-2, TELL-4, TRY-1).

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

/// Two rules under the selectors given, lines 1 to 10: a run of 28 tokens on 9 lines.
fn panel(title: &str, note: &str) -> String {
    format!(
        "{title} {{\n  display: flex;\n  gap: 0.5rem;\n  align-items: center;\n}}\n\n{note} {{\n  color: #555;\n  \
         font-size: 0.875rem;\n}}\n"
    )
}

/// Two other rules under the selector given, lines 1 to 9: a run of 27 tokens on 9 lines.
fn badge(name: &str) -> String {
    format!(
        "{name} {{\n  border-radius: 999px;\n  padding: 0 0.5rem;\n}}\n\n{name}:hover {{\n  background: #eee;\n  \
         cursor: pointer;\n}}\n"
    )
}

/// A Vue component with a style block of the content given on line 5.
fn component(content: &str) -> String {
    format!("<template>\n  <span>{{{{ label }}}}</span>\n</template>\n\n<style>\n{content}</style>\n")
}

#[test]
fn marks_a_group_of_rules_unchanged_or_new_by_its_copies_exact_forms() {
    let project = Project::new("rules-base-exact");

    project
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .write("src/edited-1.css", &panel(".c", ".d"))
        .write("src/edited-2.css", &panel(".e", ".f"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write("src/edited-2.css", &panel(".renamed-title", ".renamed-note"))
        .commit();

    // A copy whose selectors were edited keeps the group's fingerprint, and makes it new with what
    // changed, since its exact form holds its selectors (spec TELL-2, TELL-4; duplication spec FRESH-1,
    // FRESH-3).
    assert_eq!(
        results(&compared(&project)),
        [
            (
                "2 copies of a run of 2 CSS rules, 9 lines (28 tokens): `src/edited-1.css` lines 1–10, \
                 `src/edited-2.css` lines 1–10. New or changed since the base: `src/edited-2.css` lines 1–10.",
                "new"
            ),
            (
                "2 copies of a run of 2 CSS rules, 8 lines (27 tokens): `src/kept-1.css` lines 1–9, `src/kept-2.css` \
                 lines 1–9.",
                "unchanged"
            ),
        ]
    );
}

#[test]
fn marks_every_group_of_rules_new_where_the_branch_changed_a_block_the_base_could_not_read() {
    let project = Project::new("rules-base-unreadable");

    project
        .write("src/Panel.vue", &component(".a {\n  display: flex;\n"))
        .write("src/panel.css", &panel(".b", ".c"))
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/Panel.vue", &component(&panel(".a", ".d"))).commit();

    let run = compared(&project);

    // A copy the branch took out of a block the base could not read cannot be seen there, so every
    // group of rules is new, and a notice says why; the base's notice is marked as the base's (spec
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
            "The style block on line 5 can't be read from line 6, where a block is opened and never closed, so it \
             is not looked at for duplication.",
            true
        )]
    );
}

#[test]
fn compares_groups_of_rules_where_the_branch_left_a_block_the_base_could_not_read_as_it_was() {
    let project = Project::new("rules-base-unreadable-kept");

    project
        .write("src/Panel.vue", &component(".a {\n  display: flex;\n"))
        .write("src/open.css", ".a {\n")
        .write("src/kept-1.css", &badge(".a"))
        .write("src/kept-2.css", &badge(".b"))
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project.write("src/other.css", ".z { color: red; }\n").commit();

    let run = compared(&project);

    // The blocks the base could not read are as they were, so groups are compared as ever (spec TELL-4).
    assert_eq!(
        results(&run).iter().map(|(_, state)| *state).collect::<Vec<&str>>(),
        ["unchanged"]
    );
    assert_eq!(notified(&run, "duplication-not-compared"), []);
}
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --test rules-base
```

Expected: FAIL. `--test rules-base` names no target; with it registered, a group of rules the branch
took out of a block the base could not read is marked unchanged, and the base's notice is not
printed.

- [ ] **Step 3: Write the code**

```toml edit path=Cargo.toml
<<<<<<< find
path = "tests/style-blocks.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
=======
path = "tests/style-blocks.rs"

[[test]]
name = "rules-base"
path = "tests/rules-base.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
>>>>>>> replace
```

```rust edit path=src/audit.rs
<<<<<<< find

        reading.notices.extend(compared);
        reading
            .notices
            .extend(base.reading.notices.into_iter().map(Notice::of_base));
    }

=======

        reading.notices.extend(compared);
        // The base's notices for a template, style block or stylesheet passed over are its duplication's
        // (duplication in Vue templates and CSS spec READ-3, READ-4).
        reading.notices.extend(
            base.reading
                .notices
                .into_iter()
                .chain(base.reading.scripts.blocks)
                .chain(base.reading.sheets.unread)
                .map(Notice::of_base),
        );
    }

>>>>>>> replace
```

```rust edit path=src/inherit.rs
<<<<<<< find
use crate::files::Kind;
use crate::findings::{self, Baseline, Finding, Graph, Location, Rule};
use crate::git;
use crate::notice::{Notice, SKIPPED};
use crate::reading::Reading;

/// What the base gave: its commit, its reading, and the files renamed since.
=======
use crate::files::Kind;
use crate::findings::{self, Baseline, Finding, Graph, Location, Rule};
use crate::forms::{DIGEST, ListKind};
use crate::git;
use crate::notice::{Notice, SKIPPED};
use crate::reading::Reading;
use crate::styles;

/// What the base gave: its commit, its reading, and the files renamed since.
>>>>>>> replace
<<<<<<< find
    // A copy depends on no other file, so a file skipped at the base leaves the duplication findings
    // compared, unless it is a script (duplication spec FRESH-4).
    let (compared, notice) = duplicated(found, base, moved, &skipped);

    notices.extend(notice);
=======
    // A copy depends on no other file, so a file skipped at the base leaves the duplication findings
    // compared, unless it is a script (duplication spec FRESH-4).
    let (compared, notice) = duplicated(working, found, base, moved, &skipped);

    notices.extend(notice);
>>>>>>> replace
<<<<<<< find
/// new, and the notice says why. A script skipped at the base is always one the branch changed or
/// removed: one left as it was would stop the working tree's reading (duplication spec FRESH-1 to
/// FRESH-4). Gives whether the findings were compared, with the notice.
fn duplicated(
    found: &mut [Finding],
    base: &Base,
=======
/// new, and the notice says why. A script skipped at the base is always one the branch changed or
/// removed: one left as it was would stop the working tree's reading (duplication spec FRESH-1 to
/// FRESH-4). Where a template or style block could not be read at the base, in a file the branch changed
/// or removed, a copy of markup or rules the branch took out of it cannot be seen there either, so every
/// group of markup or rules is new, and the notice says why (duplication in Vue templates and CSS spec
/// TELL-4). Gives whether the findings were compared, with the notice.
fn duplicated(
    working: &Reading,
    found: &mut [Finding],
    base: &Base,
>>>>>>> replace
<<<<<<< find
    }

    // The base's groups before acceptance, with their copies in unreported files removed, by
    // fingerprint: each one's copies as their files on the branch with their exact forms, sorted
=======
    }

    // The files with a block the base could not read that the branch changed or removed: a file the base
    // could not read whole has no digest there, so it counts as changed.
    let blind: BTreeSet<&str> = base
        .reading
        .scripts
        .blocks
        .iter()
        .chain(&base.reading.sheets.unread)
        .filter(|notice| notice.kind() == styles::UNREADABLE)
        .filter_map(Notice::file)
        .filter(|path| text(&base.reading, path).is_none_or(|digest| text(working, &moved(path)) != Some(digest)))
        .collect();
    let notice = (!blind.is_empty()).then(|| {
        Notice::new(
            "duplication-not-compared",
            None,
            format!(
                "The branch changed or removed {} file(s) with a template or style block the base could not \
                 read, where a copy it took out cannot be seen, so every duplication finding of markup or rules \
                 is new: `{}`.",
                blind.len(),
                blind.iter().copied().collect::<Vec<&str>>().join("`, `")
            ),
        )
    });

    // The base's groups before acceptance, with their copies in unreported files removed, by
    // fingerprint: each one's copies as their files on the branch with their exact forms, sorted
>>>>>>> replace
<<<<<<< find
            continue;
        };
        let at_base = held.get(&finding.fingerprint).map_or(&[][..], Vec::as_slice);
        let mut copies: Vec<(String, String)> = group
=======
            continue;
        };

        if !blind.is_empty() && group.kind == ListKind::Rules {
            finding.baseline = Some(Baseline::New);

            continue;
        }

        let at_base = held.get(&finding.fingerprint).map_or(&[][..], Vec::as_slice);
        let mut copies: Vec<(String, String)> = group
>>>>>>> replace
<<<<<<< find
    }

    (true, None)
}

=======
    }

    (true, notice)
}

/// The digest of the text of a Vue component or stylesheet that a reading read where duplication is
/// looked for (duplication in Vue templates and CSS spec TELL-4).
fn text<'r>(reading: &'r Reading, path: &str) -> Option<&'r [u8; DIGEST]> {
    reading
        .scripts
        .texts
        .get(path)
        .or_else(|| reading.sheets.texts.get(path))
}

>>>>>>> replace
```

```rust edit path=src/scripts.rs
<<<<<<< find
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::imports::{self, Broken, Read};
use crate::notice::Notice;
=======
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST};
use crate::imports::{self, Broken, Read};
use crate::notice::Notice;
>>>>>>> replace
<<<<<<< find
    /// (duplication in Vue templates and CSS spec READ-3, READ-4).
    pub blocks: Vec<Notice>,
}

=======
    /// (duplication in Vue templates and CSS spec READ-3, READ-4).
    pub blocks: Vec<Notice>,
    /// The digest of the text of each Vue component read where duplication is looked for, by its path
    /// (duplication in Vue templates and CSS spec TELL-4).
    pub texts: BTreeMap<String, [u8; DIGEST]>,
}

>>>>>>> replace
<<<<<<< find
///
/// With a lens, each script's and Vue block's statement lists are read through it (duplication spec
/// COPY-4, COPY-5), and each Vue component's style blocks are read, and what they pass over named in
/// notices of their own (duplication in Vue templates and CSS spec READ-3 to READ-5).
pub fn read(
    tree: &Tree,
=======
///
/// With a lens, each script's and Vue block's statement lists are read through it (duplication spec
/// COPY-4, COPY-5), and each Vue component's style blocks are read, its text's digest kept, and what
/// they pass over named in notices of their own (duplication in Vue templates and CSS spec READ-3 to
/// READ-5, TELL-4).
pub fn read(
    tree: &Tree,
>>>>>>> replace
<<<<<<< find
            None => stages.time("scriptsRead", || tree.read(&file.path)),
        };

        match stages.time("scriptsParse", || one(file, bytes, lens)) {
=======
            None => stages.time("scriptsRead", || tree.read(&file.path)),
        };

        if lens.is_some()
            && matches!(file.kind, Kind::Vue)
            && let Ok(bytes) = &bytes
        {
            let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);

            scripts.texts.insert(file.path.clone(), forms::digest(text));
        }

        match stages.time("scriptsParse", || one(file, bytes, lens)) {
>>>>>>> replace
```

```rust edit path=src/styles.rs
<<<<<<< find
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
=======
use crate::duplication::Lens;
use crate::files::{File, Kind};
use crate::forms::{self, DIGEST, Held, Item, List, ListKind};
use crate::imports::Lines;
use crate::notice::Notice;
>>>>>>> replace
<<<<<<< find
    /// A notice for each stylesheet that could not be read.
    pub unread: Vec<Notice>,
}

=======
    /// A notice for each stylesheet that could not be read.
    pub unread: Vec<Notice>,
    /// The digest of the text of each stylesheet read from its tree, by its path (spec TELL-4).
    pub texts: BTreeMap<String, [u8; DIGEST]>,
}

>>>>>>> replace
<<<<<<< find
        // A byte-order mark at the start of a file is passed over, as a script's is.
        let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&owned);

        let Ok(text) = std::str::from_utf8(bytes) else {
=======
        // A byte-order mark at the start of a file is passed over, as a script's is.
        let bytes = owned.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&owned);

        sheets.texts.insert(path.clone(), forms::digest(bytes));

        let Ok(text) = std::str::from_utf8(bytes) else {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --test rules-base
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
cargo fmt --check && cargo clippy --release --all-targets --locked -- -D warnings && cargo test --release --locked
git add -A && git commit -m "feat(duplication): compare groups of rules with the base"
```

Expected: every gate passes, and one commit.

### Task 4: Say what a copy can be

**Implements:** TELL-6

**Test:** `node --test scripts/contributing.test.mjs scripts/readme.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`, `README.md`, `scripts/contributing.test.mjs`, `scripts/readme.test.mjs`,
  `src/duplication.rs`, `src/forms.rs`

**Interfaces:**
- Consumes: nothing.
- Produces: the guide's paragraph on the `duplication` property bag with the kind `rules`, the
  README's line on what the analyzer reads, and the module comments that say what a copy is.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
});

test('the guide says what interface version 1 covers, and that a change that breaks it raises the number (comparison spec FREEZE-1; complexity spec VER-1; duplication spec VERS-1)', () => {
  for (const said of [
    'Interface version 1 covers',
=======
});

test('the guide says what interface version 1 covers, and that a change that breaks it raises the number (comparison spec FREEZE-1; complexity spec VER-1; duplication spec VERS-1; Vue templates and CSS spec TELL-6)', () => {
  for (const said of [
    'Interface version 1 covers',
>>>>>>> replace
<<<<<<< find
    'each copy\'s `path`, `startLine` and `endLine`',
    '`kind`, `length` and `copies`',
    'A copy is a run of statements or a run of pieces',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
=======
    'each copy\'s `path`, `startLine` and `endLine`',
    '`kind`, `length` and `copies`',
    'A copy is a run of statements, a run of pieces',
    'or a run of CSS rules, in a stylesheet or a Vue component\'s plain-CSS',
    '`kind` says which: `statements`, `properties`, `children` or `rules`',
    '`duplicationIgnore` loosens runs of statements only.',
    'the form of a run that a group\'s fingerprint is made from, which is part',
>>>>>>> replace
```

```js edit path=scripts/readme.test.mjs
<<<<<<< find
});

test('it names the oldest git the analyzer reads a project with, and a base in a partial clone (spec DEP-2, dead-code COMMIT-2)', () => {
  assert.ok(readme.includes('`git` 2.15 or later on the `PATH`'));
=======
});

test('it says that duplication reads plain CSS besides TypeScript and JavaScript (Vue templates and CSS spec TELL-6)', () => {
  assert.ok(readme.includes('**TypeScript and JavaScript,** and for duplication plain CSS too'));
  assert.ok(!readme.includes('TypeScript and JavaScript only'));
});

test('it names the oldest git the analyzer reads a project with, and a base in a partial clone (spec DEP-2, dead-code COMMIT-2)', () => {
  assert.ok(readme.includes('`git` 2.15 or later on the `PATH`'));
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: FAIL. The guide still says a copy is a run of statements or a run of pieces, and the
README still says "TypeScript and JavaScript only".

- [ ] **Step 3: Write the docs**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
`duplicationAccepted`; and a `duplication` finding's property bag, `duplication`: `tokens`, `lines`,
`kind`, `length` and `copies`, each copy's `path`, `startLine` and `endLine`, in the order of the
finding's locations. A copy is a run of statements or a run of pieces, an object literal's properties
or a JSX element's children, and `kind` says which: `statements`, `properties` or `children`, a set a
later release may add words to; `length` counts the statements or pieces in each copy.
`duplicationIgnore` loosens runs of statements only.
The property bag's names, and the form of a run that a group's fingerprint is made from, which is part
=======
`duplicationAccepted`; and a `duplication` finding's property bag, `duplication`: `tokens`, `lines`,
`kind`, `length` and `copies`, each copy's `path`, `startLine` and `endLine`, in the order of the
finding's locations. A copy is a run of statements, a run of pieces, an object literal's properties
or a JSX element's children, or a run of CSS rules, in a stylesheet or a Vue component's plain-CSS
style block, and `kind` says which: `statements`, `properties`, `children` or `rules`, a set a later
release may add words to; `length` counts the statements, pieces or rules in each copy.
`duplicationIgnore` loosens runs of statements only.
The property bag's names, and the form of a run that a group's fingerprint is made from, which is part
>>>>>>> replace
```

```markdown edit path=README.md
<<<<<<< find
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript only.** It reads syntax, scopes and imports; it is not type-aware.

## What it will not do
=======
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript,** and for duplication plain CSS too: stylesheets and Vue components'
  plain-CSS style blocks. It reads syntax, scopes and imports; it is not type-aware.

## What it will not do
>>>>>>> replace
```

```rust edit path=src/duplication.rs
<<<<<<< find
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements or a run of pieces of one item list; `duplicationIgnore` loosens runs
//! of statements only (inside statements spec EXACT-1).

use std::collections::{BTreeSet, HashMap};
=======
//! BIG-2, NEST-1 to NEST-3, TELL-1 to TELL-4).
//!
//! A copy is a run of statements, a run of pieces of one item list, or a run of rules of one CSS rule
//! list, which `styles` reads and whose groups are chosen with the groups of pieces;
//! `duplicationIgnore` loosens runs of statements only (inside statements spec EXACT-1; duplication in
//! Vue templates and CSS spec BIG-4, TELL-6).

use std::collections::{BTreeSet, HashMap};
>>>>>>> replace
```

```rust edit path=src/forms.rs
<<<<<<< find
//! loosened, is written beside it (duplication spec FRESH-1). A piece is compared by its exact form
//! only: the lens loosens statements alone (inside statements spec EXACT-1).

use std::collections::BTreeSet;
=======
//! loosened, is written beside it (duplication spec FRESH-1). A piece is compared by its exact form
//! only: the lens loosens statements alone (inside statements spec EXACT-1).
//!
//! A run of CSS rules is a copy too: `styles` reads a stylesheet's or a style block's rule lists into
//! lists of the kind `Rules`, with items of the same shape (duplication in Vue templates and CSS spec
//! TELL-6).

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
git add -A && git commit -m "docs: say that a copy can be a run of CSS rules"
```

Expected: every gate passes, and one commit.

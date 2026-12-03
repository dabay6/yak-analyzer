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
fn keeps_where_white_space_parts_tokens_in_an_unknown_at_rules_block() {
    assert_eq!(
        compared("@theme { .a .b { x: y } }", "@theme { .a.b { x: y } }"),
        (false, false)
    );
    assert_eq!(
        compared(
            "@theme { .a .b { x : y } }",
            "@theme {\n  .a   /* c */ .b { x\n: y }\n}"
        ),
        (true, true)
    );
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
fn reads_a_hex_escape_with_the_white_space_after_it_as_part_of_its_name() {
    // `.`, `\31 a`, `{`, `color`, `:`, `red`, `;` and `}`: the one white-space character after a hex
    // escape is part of it, a CRLF counted as one, so the name goes on after it.
    assert_eq!(one(r".\31 a { color: red; }").tokens, 8);
    assert_eq!(one(".\\31\r\na { color: red; }").tokens, 8);
    // A hex escape takes six hex digits at most, so the white space after a seventh ends the name; and it
    // takes only one white-space character.
    assert_eq!(one(r".\0000311 a { color: red; }").tokens, 9);
    assert_eq!(one(r".\31  a { color: red; }").tokens, 9);
    assert_eq!(
        compared(r".\31 a { color: red; }", r".\31  a { color: red; }"),
        (true, false)
    );
}

#[test]
fn reads_an_empty_text_as_an_empty_top_level() {
    assert_eq!(top(""), []);
    assert_eq!(top("/* nothing */\n"), []);
}

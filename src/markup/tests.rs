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

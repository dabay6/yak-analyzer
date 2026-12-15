//! What a cut keeps, what it says it left out, and how it keeps an answer under its limit (MCP server
//! spec ANS-3).

use serde_json::{Value, json};

use super::{CHARACTERS, ENTRIES, cut};

/// A list of the number of entries given, each a small object.
fn entries(count: usize) -> Value {
    (0..count)
        .map(|index| json!({ "path": format!("src/{index}.ts") }))
        .collect()
}

#[test]
fn a_short_answer_is_not_cut() {
    let mut document = json!({ "functions": entries(3), "notices": [] });

    assert_eq!(
        cut(&mut document, &[("functions", "/functions")], "narrow it"),
        Value::Null
    );
    assert_eq!(document["functions"].as_array().map(Vec::len), Some(3));
}

#[test]
fn each_list_is_cut_at_its_limit_and_counted_apart() {
    let mut document = json!({ "importers": entries(ENTRIES + 7), "imports": entries(ENTRIES + 2) });
    let said = cut(
        &mut document,
        &[("importers", "/importers"), ("imports", "/imports")],
        "give a path",
    );

    assert_eq!(document["importers"].as_array().map(Vec::len), Some(ENTRIES));
    assert_eq!(document["imports"].as_array().map(Vec::len), Some(ENTRIES));
    assert_eq!(
        said,
        json!({ "left": { "importers": 7, "imports": 2 }, "narrow": "give a path" })
    );
}

#[test]
fn a_long_answer_is_kept_under_its_limit_of_characters_from_the_list_with_the_most_left() {
    let long = "x".repeat(400);
    let big: Value = (0..300).map(|index| json!({ "index": index, "text": long })).collect();
    let small: Value = (0..10).map(|index| json!({ "index": index, "text": long })).collect();
    let mut document = json!({ "big": big, "small": small, "notices": [] });
    let said = cut(&mut document, &[("big", "/big"), ("small", "/small")], "narrow it");

    assert!(
        document.to_string().len() <= CHARACTERS,
        "{}",
        document.to_string().len()
    );
    assert_eq!(document["small"].as_array().map(Vec::len), Some(10));

    let kept = document["big"].as_array().map_or(0, Vec::len);

    assert!(kept > 100 && kept < 300, "{kept}");
    assert_eq!(said["left"]["big"], json!(300 - kept));
    assert_eq!(document["big"][kept - 1]["index"], json!(kept - 1));
}

#[test]
fn an_answer_over_its_limit_with_no_entry_left_is_sent_as_it_is() {
    let mut document = json!({ "notices": "x".repeat(CHARACTERS * 2), "functions": entries(2) });
    let said = cut(&mut document, &[("functions", "/functions")], "narrow it");

    assert_eq!(document["functions"], json!([]));
    assert_eq!(said, json!({ "left": { "functions": 2 }, "narrow": "narrow it" }));
}

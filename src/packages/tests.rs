//! What a `package.json` gives the graph: the version it states, whether it is private, and the line each
//! key stands on (yak-graph spec FACT-6).

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{fields, key_lines};

/// The fields of a `package.json` written as JSON.
fn read(written: &Value) -> super::Fields {
    let Some(object) = written.as_object() else {
        panic!("a package.json is an object");
    };

    fields(object, "package.json").expect("the fields have their forms")
}

#[test]
fn keeps_a_version_given_as_text_and_private_only_when_it_is_true() {
    let published = read(&json!({ "name": "@acme/ui", "version": "1.4.0", "private": false }));
    let private = read(&json!({ "name": "@acme/web", "private": true }));
    let loose = read(&json!({ "name": "@acme/tools", "version": 2, "private": "yes" }));

    assert_eq!(
        (published.version.as_deref(), published.private),
        (Some("1.4.0"), false)
    );
    assert_eq!((private.version.as_deref(), private.private), (None, true));
    assert_eq!((loose.version.as_deref(), loose.private), (None, false));
}

#[test]
fn finds_the_line_each_key_first_stands_on() {
    let text = r#"{
  "name": "@acme/web",
  "version": "1.0.0",
  "dependencies": {
    "@acme/ui":
      "^1.2.0",
    "say \"hi\"": "1.0.0"
  },
  "author": { "name": "Acme" }
}
"#;
    let expected: BTreeMap<String, u32> = [
        ("name", 2),
        ("version", 3),
        ("dependencies", 4),
        ("@acme/ui", 5),
        ("say \"hi\"", 7),
        ("author", 9),
    ]
    .into_iter()
    .map(|(key, line)| (key.to_owned(), line))
    .collect();

    assert_eq!(key_lines(text), expected);
}

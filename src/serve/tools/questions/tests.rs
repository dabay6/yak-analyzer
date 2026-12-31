//! Several questions in one call: one reading, an error for each question that cannot be answered, what
//! refuses the whole call, and how long answers share one document (several questions spec CHECK-1, CHECK-3
//! to CHECK-5).

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use rmcp::model::CallToolResult;
use serde_json::{Value, json};

use super::super::{Name, answer, over_time};
use super::{ERROR, FIXED, MOST, QUESTION, size};
use crate::reading::MADE;

/// The most characters an answer's text holds (MCP server spec ANS-3).
const CHARACTERS: usize = 60_000;

/// A character of three bytes, which JSON text holds as it is.
const WIDE: &str = "\u{6f22}";

/// A folder of the test's own under the system's temporary folder, holding a checkout and its hand-off
/// file, removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    /// A new folder named for the test and this process, its checkout a repository git would read, with no
    /// commit and no index.
    fn new(name: &str) -> Self {
        let folder = Self(std::env::temp_dir().join(format!("yak-analyzer-questions-{name}-{}", std::process::id())));
        let _ = fs::remove_dir_all(&folder.0);

        for made in [".git/objects", ".git/refs/heads"] {
            fs::create_dir_all(folder.0.join("checkout").join(made)).expect("the folder can be made");
        }

        folder.write(".git/HEAD", "ref: refs/heads/main\n");
        folder.write(".git/config", "");
        folder.write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#);
        folder.declare(&json!([]));
        folder
    }

    /// Writes a file of the checkout, making its folders.
    fn write(&self, path: &str, content: &str) {
        let full = self.0.join("checkout").join(path);

        fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
        fs::write(full, content).expect("the file can be written");
    }

    /// Writes the hand-off file with the globs of data files given. It says that yak's detection was cut
    /// short, so working out the checkout gives a notice.
    fn declare(&self, data: &Value) {
        let document = json!({
            "formatVersion": 1,
            "root": self.0.join("checkout"),
            "detection": { "folders": ["."], "truncated": true },
            "stacks": [{ "name": "typescript", "interfaceVersion": 1, "pack": { "data": data }, "project": {} }],
            "siblings": self.0.join("siblings"),
        });

        fs::write(self.0.join("hand-off.json"), document.to_string()).expect("the file can be written");
    }

    /// Calls a tool with the arguments given: whether its answer is an error, and its text.
    fn call(&self, tool: Name, arguments: &Value) -> (bool, String) {
        let arguments = arguments.as_object().expect("the arguments are an object");
        let result: CallToolResult = answer(tool, Some(&self.0.join("hand-off.json")), arguments);
        let text = result.content[0].as_text().expect("the answer's item is text");

        (result.is_error == Some(true), text.text.clone())
    }

    /// The document that answers the questions given, which must be under the limit of characters.
    fn asked(&self, questions: &[Value]) -> Value {
        let (refused, text) = self.call(Name::Explain, &json!({ "questions": questions }));

        assert!(!refused, "{text}");
        assert!(text.len() < CHARACTERS, "{}", text.len());

        serde_json::from_str(&text).expect("a tool's text is one JSON document")
    }

    /// The line `explain` refuses the arguments given with.
    fn refused(&self, arguments: &Value) -> String {
        let (refused, text) = self.call(Name::Explain, arguments);

        assert!(refused, "{text}");
        text
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A checkout whose entry point imports one of the two exports of another file.
fn small(name: &str) -> Folder {
    let folder = Folder::new(name);

    folder.write("src/index.ts", "import { used } from './a';\nused();\n");
    folder.write(
        "src/a.ts",
        "export const used = (): void => {};\nexport const old = 1;\n",
    );
    folder
}

/// A checkout with a file that the number of others given import, each with a name of about 150 bytes.
fn hub(name: &str, importers: usize) -> Folder {
    let folder = small(name);

    folder.write("src/hub.ts", "export const hub = 1;\n");

    for index in 0..importers {
        folder.write(
            &format!("src/{}{index}.ts", WIDE.repeat(50)),
            "import { hub } from './hub';\nhub;\n",
        );
    }

    folder
}

/// The question of `explain_file` about a file.
fn about(path: &str) -> Value {
    json!({ "ask": "explain_file", "path": path })
}

/// The entries of a document, one for each question.
fn entries(document: &Value) -> &[Value] {
    document["answers"].as_array().expect("a list of answers")
}

/// An entry's error, which stands in place of an answer.
fn error(entry: &Value) -> &str {
    assert!(entry.get("answer").is_none(), "{entry}");

    entry["error"].as_str().expect("the entry has an error")
}

/// How many entries the list of an answer holds.
fn count(entry: &Value, list: &str) -> usize {
    entry["answer"][list].as_array().expect("the answer has the list").len()
}

#[test]
fn five_questions_of_all_three_kinds_are_answered_from_one_reading() {
    let folder = small("one-reading");
    let before = MADE.get();
    let document = folder.asked(&[
        about("src/a.ts"),
        json!({ "ask": "explain_export", "path": "src/a.ts", "name": "used" }),
        json!({ "ask": "explain_export", "path": "src/a.ts", "name": "old" }),
        json!({ "ask": "import_path", "from": "src/index.ts", "to": "src/a.ts" }),
        about("src/index.ts"),
    ]);

    assert_eq!(MADE.get() - before, 1);
    assert_eq!(entries(&document).len(), 5);
    assert!(
        entries(&document).iter().all(|entry| entry["answer"].is_object()),
        "{document}"
    );
}

#[test]
fn a_question_that_cannot_be_answered_has_an_error_of_its_own_and_the_others_are_answered_in_order() {
    let folder = small("mistakes");
    // A mistake that is the single tool's refusal too, by the tool and the arguments it is made with.
    let shared = [
        (Name::ExplainFile, "explain_file", json!({ "path": "../elsewhere.ts" })),
        (Name::ExplainFile, "explain_file", json!({ "path": "src/none.ts" })),
        (
            Name::ExplainExport,
            "explain_export",
            json!({ "path": "package.json", "name": "used" }),
        ),
        (
            Name::ExplainExport,
            "explain_export",
            json!({ "path": "src/a.ts", "name": "none" }),
        ),
    ];
    let mut questions = vec![about("src/a.ts")];

    for (_, ask, arguments) in &shared {
        let mut question = arguments.clone();

        question["ask"] = json!(ask);
        questions.push(question);
    }

    questions.push(json!({ "ask": "explain_export", "path": "src/a.ts", "name": "used" }));

    // A mistake in a question's own fields, with what its error says.
    let own = [
        (
            json!({ "ask": "explain_export", "path": "src/a.ts" }),
            "needs the argument `name`",
        ),
        (
            json!({ "ask": "explain_file", "path": "src/a.ts", "name": "used" }),
            "the argument `name`",
        ),
        (
            json!({ "ask": "explain_file", "path": "src/a.ts", "checkout": "/" }),
            "the argument `checkout`",
        ),
        (
            json!({ "ask": "import_path", "from": 1, "to": "src/a.ts" }),
            "the argument `from`",
        ),
        (json!("src/a.ts"), "a question is an object"),
        (json!({ "path": "src/a.ts" }), "a question is an object"),
        (json!({ "ask": "audit" }), "a question is an object"),
    ];

    questions.extend(own.iter().map(|(question, _)| question.clone()));
    questions.push(json!({ "ask": "import_path", "from": "src/index.ts", "to": "src/a.ts" }));

    let document = folder.asked(&questions);
    let entries = entries(&document);
    let given: Vec<&Value> = entries.iter().map(|entry| &entry["question"]).collect();

    assert_eq!(given, questions.iter().collect::<Vec<_>>());

    for good in [0, 5, 13] {
        assert!(entries[good]["answer"].is_object(), "{}", entries[good]);
        assert!(entries[good].get("error").is_none(), "{}", entries[good]);
    }

    for (entry, (tool, _, arguments)) in entries[1..].iter().zip(&shared) {
        assert_eq!((true, error(entry).to_owned()), folder.call(*tool, arguments));
    }

    for (entry, (question, said)) in entries[6..].iter().zip(&own) {
        assert!(error(entry).contains(said), "{question}: {entry}");
        assert!(!error(entry).contains("`checkout` (a string)"), "{entry}");
    }
}

#[test]
fn a_call_with_no_question_to_look_up_reads_nothing_and_keeps_the_checkout_s_notices() {
    let folder = small("no-reading");
    let before = MADE.get();
    let document = folder.asked(&[about("../elsewhere.ts"), json!({ "ask": "explain_file" }), json!(1)]);

    assert_eq!(MADE.get(), before);
    assert_eq!(document["notices"][0]["kind"], json!("detection-cut-short"));
    assert_eq!(document["place"], json!("."));
    assert_eq!(document["interfaceVersion"], json!(1));

    for entry in entries(&document) {
        assert_ne!(error(entry), "");
    }
}

#[test]
fn the_whole_call_is_refused_for_what_is_wrong_with_the_call_and_twenty_questions_are_not() {
    let folder = small("refusals");
    let many = |count: usize| json!({ "questions": vec![about("src/a.ts"); count] });

    for (arguments, said) in [
        (json!({}), "needs the argument `questions`"),
        (
            json!({ "questions": "src/a.ts" }),
            "`questions` (a list of 1 to 20 questions, needed)",
        ),
        (json!({ "questions": [] }), "is empty"),
        (many(MOST + 1), "ask the rest in another call"),
        (
            json!({ "questions": [about("src/a.ts")], "path": "src" }),
            "the argument `path`",
        ),
        (
            json!({ "questions": [about("src/a.ts")], "checkout": folder.0 }),
            "is not one of this repository's checkouts",
        ),
    ] {
        let refused = folder.refused(&arguments);

        assert!(refused.contains(said), "{arguments}: {refused}");
    }

    let (refused, text) = folder.call(Name::Explain, &many(MOST));

    assert!(!refused, "{text}");

    // A reading that stops refuses the whole call: the manifest is not JSON.
    folder.write("package.json", "{");
    assert_eq!(
        folder.refused(&many(1)),
        folder.call(Name::ExplainFile, &json!({ "path": "src/a.ts" })).1
    );
}

#[test]
fn a_call_over_its_time_is_told_to_ask_fewer_questions_at_once() {
    assert!(
        over_time(Name::Explain).contains("ask fewer questions at once"),
        "{}",
        over_time(Name::Explain)
    );
}

#[test]
fn twenty_long_answers_are_each_cut_and_each_counts_what_it_left_out() {
    let importers = 600;
    let folder = hub("all-cut", importers);
    let document = folder.asked(&vec![about("src/hub.ts"); MOST]);

    for entry in entries(&document) {
        let kept = count(entry, "importers");

        assert!(kept > 0 && kept < 500, "{kept}");
        assert_eq!(entry["answer"]["cut"]["left"], json!({ "importers": importers - kept }));
        assert_eq!(
            entry["answer"]["cut"]["narrow"],
            json!(
                "no argument narrows it; ask `explain_export` about one of its exports; a call of its own may hold more"
            )
        );
    }
}

#[test]
fn a_few_long_answers_give_way_before_one_with_short_lists() {
    let folder = hub("short-whole", 400);
    let document = folder.asked(&[
        about("src/hub.ts"),
        about("src/a.ts"),
        json!({ "ask": "explain_export", "path": "src/hub.ts", "name": "hub" }),
    ]);
    let [file, short, export] = entries(&document) else {
        panic!("the call has three answers");
    };

    assert_eq!(short["answer"]["cut"], Value::Null);
    assert_eq!(count(short, "importers"), 1);
    assert_eq!(count(short, "exports"), 2);
    assert_eq!(
        file["answer"]["cut"]["left"]["importers"],
        json!(400 - count(file, "importers"))
    );
    assert_eq!(
        export["answer"]["cut"]["left"]["uses"],
        json!(400 - count(export, "uses"))
    );
}

#[test]
fn an_error_and_a_question_over_their_limits_are_cut_and_refused() {
    let folder = small("limits");
    let exports = (0..100).fold(String::new(), |mut written, index| {
        let _ = writeln!(written, "export const {}{index} = 1;", WIDE.repeat(5));

        written
    });

    folder.write("src/many.ts", &exports);

    let long = about(&WIDE.repeat(QUESTION / 3));
    let document = folder.asked(&[
        json!({ "ask": "explain_export", "path": "src/many.ts", "name": "none" }),
        long,
        about("src/a.ts"),
    ]);
    let [cut, refused, good] = entries(&document) else {
        panic!("the call has three answers");
    };
    let (_, whole) = folder.call(Name::ExplainExport, &json!({ "path": "src/many.ts", "name": "none" }));
    let (kept, end) = error(cut).split_once("... ").expect("the error says it was cut");

    assert!(size(&cut["error"]) <= ERROR, "{cut}");
    assert!(size(&cut["error"]) > ERROR - 3, "{cut}");
    assert!(whole.starts_with(kept), "{kept}");
    assert_eq!(end, "(cut here; `explain_export` gives it whole)");
    assert_eq!(refused["question"], Value::Null);
    assert!(error(refused).contains("the question is too long"), "{refused}");
    assert!(good["answer"].is_object(), "{good}");
}

#[test]
fn neither_many_notices_nor_bad_questions_at_their_longest_take_an_answer_s_place() {
    let folder = small("crowded");
    let globs: Vec<String> = (0..100)
        .map(|index| format!("none/{}{index}/**", "x".repeat(300)))
        .collect();

    folder.declare(&json!(globs));

    let noted = folder.asked(&[about("src/a.ts"), about("src/index.ts")]);

    assert!(size(&noted["notices"]) > 30_000, "{}", size(&noted["notices"]));
    assert!(
        entries(&noted)
            .iter()
            .all(|entry| entry["answer"]["cut"] == Value::Null && entry["answer"]["path"].is_string()),
        "{noted}"
    );

    folder.declare(&json!([]));

    // A question exactly at its limit, whose error names its long field and is cut at the error's.
    let empty = json!({ "ask": "explain_file", "path": "src/a.ts", "": 1 });
    let room = QUESTION - size(&empty);
    let mut bad = about("src/a.ts");

    bad[format!("{}{}", WIDE.repeat(room / 3), "x".repeat(room % 3))] = json!(1);
    assert_eq!(size(&bad), QUESTION);

    let mut questions = vec![bad; MOST - 1];

    questions.push(about("src/a.ts"));

    let document = folder.asked(&questions);
    let (good, bad) = entries(&document).split_last().expect("the call has answers");

    assert_eq!(good["answer"]["cut"], Value::Null);
    assert_eq!(count(good, "exports"), 2);

    for entry in bad {
        assert!(error(entry).ends_with("gives it whole)"), "{entry}");
        assert!(entry["question"].is_object(), "{entry}");
    }
}

#[test]
fn import_paths_too_long_to_share_a_call_are_replaced_the_longest_first() {
    let folder = hub("chains", 400);
    // A chain of files, each importing the next: about 700 bytes of answer for each hop.
    let link = |index: usize| format!("{}{index}", WIDE.repeat(60));

    for index in 0..50 {
        folder.write(
            &format!("src/{}.ts", link(index)),
            &format!("import './{}';\n", link(index + 1)),
        );
    }

    folder.write(&format!("src/{}.ts", link(50)), "");

    let chain = |hops: usize| {
        json!({
            "ask": "import_path",
            "from": format!("src/{}.ts", link(0)),
            "to": format!("src/{}.ts", link(hops)),
        })
    };
    let document = folder.asked(&[chain(20), chain(50), about("src/hub.ts"), chain(30), chain(10)]);
    let [middle, longest, file, long, short] = entries(&document) else {
        panic!("the call has five answers");
    };

    for replaced in [longest, long] {
        assert!(
            error(replaced).contains("too long to share a call") && error(replaced).contains("`import_path`"),
            "{replaced}"
        );
    }

    assert_eq!(count(middle, "hops"), 20);
    assert_eq!(count(short, "hops"), 10);
    assert!(count(file, "importers") > 0, "{file}");
    assert!(
        size(&middle["answer"]) + size(&short["answer"]) <= FIXED,
        "{}",
        size(&middle["answer"])
    );

    // Alone, the longest is answered whole.
    let alone = folder.asked(&[chain(50)]);

    assert_eq!(count(&entries(&alone)[0], "hops"), 50);
}

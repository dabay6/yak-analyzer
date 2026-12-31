# Several explain questions in one call: implementation plan

**Goal:** An agent asks up to 20 explain questions about one checkout in one call of a new tool, `explain`, and
one reading answers them all.

**Architecture:** `explain::document` (`src/explain.rs`) is split into `read`, which reads the project, and
`answer`, which answers one question from a reading; the commands and the single tools go on using `document`.
A new module, `src/serve/tools/questions.rs`, checks the questions, reads once, answers each, and puts the
answers in one document. The cutting in `src/serve/cut.rs` is split so that the lists of several answers share
one limit.

**Spec:** docs/specs/2026-12-30-mcp-waiting-calls-share-a-reading-design.md

**Implements:** ASK-1 to ASK-4, REPLY-1 to REPLY-7, LONG-1 to LONG-3, DOC-1 to DOC-4, CHECK-1 to CHECK-6, MEAS-1 to MEAS-4

## Global constraints

- A call of `explain` makes one reading, on the one thread and under the one limit of 120 seconds every call has,
  and keeps nothing once it is answered (REPLY-1; non-goals).
- A call holds 1 to 20 questions. An `error` is at most 500 bytes of compact JSON text and a question 700; the
  answers' parts that cannot be cut take at most 25,000 together; the whole stays under 60,000, and each list
  keeps at most 500 entries (ASK-1, LONG-1, LONG-3).
- The single tools answer the same bytes as today, and only their descriptions change (CHECK-6; anti-goals).
- The interface version stays 1, and `explain` is a draft outside it (DOC-1).
- No command, no dependency and no setting is added (non-goals).
- Times, judgments and the timing script go in the item's report folder, never in the repository (MEAS-4).

## The decisions this plan makes

Each is the session's call. The code of Tasks 1 and 2 was built, linted and tested in a scratch copy of this
branch while the plan was written.

1. **Readings are counted by a counter in `read_as`,** the function every full reading goes through, compiled for
   tests only and kept per thread. So CHECK-1 also sees a reading made anywhere inside an answer. In the scratch
   copy the test failed when each question made a reading of its own.
2. **A mistake in a question's fields uses the single tools' own check,** so its error has the same words as
   theirs ("the argument `name` is not one `explain_file` takes…"), without `checkout` in the list.
3. **An error begins `yak-analyzer: `,** as the single tools' refusals do, so the two are equal (REPLY-4).
4. **The room for the `cut` fields is worked out from the call's own answers:** for each, the longest its `cut`
   could be, beside the 2,000 already set aside (LONG-3).
5. **The most questions, 20, is written out in the tool's texts** as well as in the constant `MOST`, since a
   description is one fixed text.
6. **The limits are tested in-process,** over made-up projects, through the function the server calls for every
   tool. Two tests through the built server compare `explain` with the single tools.
7. **The five timed questions are two of `explain_file`, two of `explain_export` and one of `import_path`,** about
   files of yakshaver that the timing script names (MEAS-2).
8. **The work is one pull request:** the code, the guide, and a live check on each machine.

## Review focus

- **A question's own fields given back.** `question` is the value as it was given; the server's JSON objects
  hold their keys in alphabetical order, so the order of a question's keys may differ. The meaning does not.
- **One answer too long, with one bad question beside it.** The call has two questions, so the answer is
  replaced once its fixed part is over 25,000, as LONG-3 says. Only a call of one question never replaces.
- **An analyzer fault while one question is answered.** The whole call fails (REPLY-7). The worker's existing
  tests pin how a fault is answered, and `explain` runs on the same worker.
- **Many questions about dead code in a large project.** Each `explain_export` and `explain_file` works the
  findings out again. The timing covers it (spec, Risks).

### Task 1: The `explain` tool

**Implements:** ASK-1, ASK-2, ASK-3, ASK-4, REPLY-1, REPLY-2, REPLY-3, REPLY-4, REPLY-5, REPLY-6, REPLY-7, LONG-1, LONG-2, LONG-3, DOC-3, CHECK-1, CHECK-2, CHECK-3, CHECK-4, CHECK-5, CHECK-6

**Test:** `cargo test --release --locked --bin yak-analyzer serve:: && cargo test --release --locked --test serve`

**Files:**
- Create: `src/serve/tools/questions.rs`, `src/serve/tools/questions/tests.rs`
- Change: `src/explain.rs`, `src/reading.rs`, `src/serve/cut.rs`, `src/serve/tools.rs`, `tests/serve.rs`

**Interfaces:**
- Consumes: `checkout::asked(hand_off: Option<&Path>, checkout: Option<&str>) -> Result<Asked, Stop>` and
  `reading::read`, as they stand.
- Produces: `explain::read(start: Start) -> Result<Reading, Stop>`;
  `explain::checked(question: &Question) -> Result<Question, Stop>`;
  `explain::answer(reading: &Reading, question: &Question) -> Result<Value, Stop>`;
  `cut::shorten(document: &mut Value, pointers: &[impl AsRef<str>], room: usize) -> Vec<usize>`;
  `cut::said(left, narrow: &str) -> Value`; and the MCP tool `explain`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/serve/tools/questions/tests.rs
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
```

```rust edit path=tests/serve.rs
<<<<<<< find
//! output, and checks the handshake, the tools, the checkouts they answer about, how they are narrowed
//! and cut, and how the server refuses and ends (MCP server spec SRV-1 to SRV-10, CHK-1 to CHK-5, ANS-1
//! to ANS-5, TOOL-1 to TOOL-7, CLI-1, CLI-2).

#[expect(
=======
//! output, and checks the handshake, the tools, the checkouts they answer about, how they are narrowed
//! and cut, and how the server refuses and ends (MCP server spec SRV-1 to SRV-10, CHK-1 to CHK-5, ANS-1
//! to ANS-5, TOOL-1 to TOOL-7, CLI-1, CLI-2), and that `explain` answers what its single tools answer
//! (several questions spec CHECK-2, CHECK-6).

#[expect(
>>>>>>> replace
<<<<<<< find

#[test]
fn answers_the_handshake_and_lists_seven_read_only_tools_without_reading_anything() {
    // The hand-off file is not there: the server starts and lists its tools without reading it (spec
    // SRV-5).
=======

#[test]
fn answers_the_handshake_and_lists_eight_read_only_tools_without_reading_anything() {
    // The hand-off file is not there: the server starts and lists its tools without reading it (spec
    // SRV-5).
>>>>>>> replace
<<<<<<< find
            "explain_export",
            "explain_file",
            "import_path"
        ]
    );
=======
            "explain_export",
            "explain_file",
            "import_path",
            "explain"
        ]
    );
>>>>>>> replace
<<<<<<< find
    assert!(tools[0]["inputSchema"].get("required").is_none());

    let refused = session.refusal("complexity", &json!({}));

=======
    assert!(tools[0]["inputSchema"].get("required").is_none());

    // A question is one flat object that needs its `ask` alone (several questions spec ASK-1, ASK-3).
    let several = &tools[7]["inputSchema"];
    let questions = &several["properties"]["questions"];
    let question = &questions["items"];

    assert_eq!(several["required"], json!(["questions"]));
    assert_eq!(several["additionalProperties"], json!(false));
    assert_eq!(
        (&questions["type"], &questions["minItems"], &questions["maxItems"]),
        (&json!("array"), &json!(1), &json!(20))
    );
    assert_eq!(question["type"], json!("object"));
    assert_eq!(question["required"], json!(["ask"]));
    assert_eq!(question["additionalProperties"], json!(false));
    assert_eq!(
        question["properties"]["ask"]["enum"],
        json!(["explain_export", "explain_file", "import_path"])
    );

    let fields = question["properties"].as_object().expect("a question has fields");

    assert_eq!(fields.len(), 5, "{question}");

    for field in ["ask", "path", "name", "from", "to"] {
        assert_eq!(fields[field]["type"], json!("string"), "{field}");
    }

    // Each single explain tool points to the one that takes several questions (spec ASK-4).
    for tool in &tools[4..7] {
        assert!(
            tool["description"]
                .as_str()
                .is_some_and(|said| said.contains("`explain`")),
            "{tool}"
        );
    }

    let refused = session.refusal("complexity", &json!({}));

>>>>>>> replace
<<<<<<< find
}

#[test]
fn audit_compares_with_the_base_it_is_given_yak_states_or_the_merge_base_and_puts_new_findings_first() {
=======
}

/// Asks a question of each kind in one call of `explain`, about the checkout given or the server's own, and
/// checks each answer, put together with the fields that stand once at the top, against its single tool's
/// document (several questions spec CHECK-2).
fn answers_as_the_single_tools_do(session: &mut Session, checkout: Option<&str>) {
    let asked = [
        ("explain_file", json!({ "path": "src/a.ts" })),
        ("explain_export", json!({ "path": "src/a.ts", "name": "a" })),
        ("explain_export", json!({ "path": "src/a.ts", "name": "old" })),
        ("import_path", json!({ "from": "src/index.ts", "to": "src/b.ts" })),
        ("explain_file", json!({ "path": "src/index.ts" })),
    ];
    let with = |arguments: &Value, name: &str, value: Option<&str>| {
        let mut arguments = arguments.clone();

        if let Some(value) = value {
            arguments[name] = json!(value);
        }

        arguments
    };
    let questions: Vec<Value> = asked
        .iter()
        .map(|(tool, arguments)| with(arguments, "ask", Some(tool)))
        .collect();
    let document = session.document(
        "explain",
        &with(&json!({ "questions": questions }), "checkout", checkout),
    );
    let answers = document["answers"].as_array().expect("a list of answers");

    assert_eq!(answers.len(), asked.len(), "{document}");
    assert_eq!(document.as_object().map(serde_json::Map::len), Some(5), "{document}");

    for ((entry, question), (tool, arguments)) in answers.iter().zip(&questions).zip(&asked) {
        let mut answer = entry["answer"].clone();

        for field in ["interfaceVersion", "notices", "checkout", "place"] {
            assert!(answer.get(field).is_none(), "{field}: {entry}");
            answer[field] = document[field].clone();
        }

        assert_eq!(&entry["question"], question);
        assert_eq!(answer, session.document(tool, &with(arguments, "checkout", checkout)));
    }
}

#[test]
fn explain_answers_each_question_as_its_single_tool_does() {
    let (project, hand_off) = made("serve-several");
    let mut session = Session::start(&project, Some(&hand_off));

    answers_as_the_single_tools_do(&mut session, None);

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn explain_answers_about_another_checkout_as_the_single_tools_do() {
    let (project, hand_off) = made("serve-several-checkouts");
    let linked = project.home.join("linked");

    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);

    let mut session = Session::start(&project, Some(&hand_off));

    answers_as_the_single_tools_do(&mut session, Some(&text(&linked)));

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn audit_compares_with_the_base_it_is_given_yak_states_or_the_merge_base_and_puts_new_findings_first() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

Run the Test line. Expected: the first command passes, since nothing declares the new tests file yet, and the
second fails in three tests, the list of tools and the two that call `explain`.

- [ ] **Step 3: Write the code**

```rust edit path=src/explain.rs
<<<<<<< find
    let question = checked(question)?;
    let Start {
=======
    let question = checked(question)?;
    let reading = read(start)?;
    let mut document = answer(&reading, &question)?;

    document["interfaceVersion"] = json!(INTERFACE_VERSION);
    document["notices"] = json!(notice::printed(reading.notices));
    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}

/// Reads the working tree from the start given, for any number of questions.
pub fn read(start: Start) -> Result<Reading, Stop> {
    let Start {
>>>>>>> replace
<<<<<<< find
    let listing = files::list(&work, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
=======
    let listing = files::list(&work, &mut notices)?;

    reading::read(
        handed.as_ref(),
>>>>>>> replace
<<<<<<< find
        &mut Stages::new(false),
    )?;
    let mut document = match &question {
        Question::Export { path, name } => export(&reading, path, name)?,
        Question::File { path } => file(&reading, path)?,
        Question::Path { from, to } => chain(&reading, from, to)?,
    };

    document["interfaceVersion"] = json!(INTERFACE_VERSION);
    document["notices"] = json!(notice::printed(reading.notices));
    // An object's keys in order, whatever order they were added in.
    document.sort_all_objects();

    Ok(document)
}
=======
        &mut Stages::new(false),
    )
}

/// The answer to a question `checked` returned, from a reading and with none of its own; the interface
/// version and the notices are the caller's to add.
pub fn answer(reading: &Reading, question: &Question) -> Result<Value, Stop> {
    match question {
        Question::Export { path, name } => export(reading, path, name),
        Question::File { path } => file(reading, path),
        Question::Path { from, to } => chain(reading, from, to),
    }
}
>>>>>>> replace
<<<<<<< find
/// leaves the root (spec CHK-5).
fn checked(question: &Question) -> Result<Question, Stop> {
    Ok(match question {
=======
/// leaves the root (spec CHK-5).
pub fn checked(question: &Question) -> Result<Question, Stop> {
    Ok(match question {
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
mod tests;

use crate::complexity::Limits;
use crate::declarations;
=======
mod tests;

#[cfg(test)]
thread_local! {
    /// How many readings `read_as` has made on this thread, for the tests that count them (several
    /// questions spec CHECK-1).
    pub static MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

use crate::complexity::Limits;
use crate::declarations;
>>>>>>> replace
<<<<<<< find
    mode: Mode,
) -> Result<Reading, Stop> {
    let files = listing.files.as_slice();
    let marks = stages.time("marks", || marks::apply(files, handed, &mut notices))?;
=======
    mode: Mode,
) -> Result<Reading, Stop> {
    #[cfg(test)]
    MADE.set(MADE.get() + 1);

    let files = listing.files.as_slice();
    let marks = stages.time("marks", || marks::apply(files, handed, &mut notices))?;
>>>>>>> replace
```

```rust edit path=src/serve/cut.rs
<<<<<<< find
//! under its limit of characters, with a word of what was left out and how to narrow it (MCP server spec
//! ANS-3, design spec MCP-4).

=======
//! under its limit of characters, with a word of what was left out and how to narrow it (MCP server spec
//! ANS-3, design spec MCP-4). Several answers in one document share the limit of characters (several
//! questions spec LONG-1).

>>>>>>> replace
<<<<<<< find
pub fn cut(document: &mut Value, lists: &[(&str, &str)], narrow: &str) -> Value {
    let mut left: Map<String, Value> = Map::new();
    let mut kept: Vec<(&str, &str, Vec<usize>)> = Vec::new();

    for (name, pointer) in lists {
        let Some(Value::Array(entries)) = document.pointer_mut(pointer) else {
            continue;
        };
        let over = entries.len().saturating_sub(ENTRIES);

        entries.truncate(ENTRIES);

        if over > 0 {
            left.insert((*name).to_owned(), json!(over));
        }

        let sizes = entries.iter().map(|entry| entry.to_string().len()).collect();

        kept.push((name, pointer, sizes));
    }
=======
pub fn cut(document: &mut Value, lists: &[(&str, &str)], narrow: &str) -> Value {
    let pointers: Vec<&str> = lists.iter().map(|(_, pointer)| *pointer).collect();
    let left = shorten(document, &pointers, 0);

    said(lists.iter().map(|(name, _)| *name).zip(left), narrow)
}

/// What `cut` holds: `null` when no list left an entry out, and otherwise how many each left out, by its
/// name, and the line that says how to narrow the question.
pub fn said<'a>(left: impl IntoIterator<Item = (&'a str, usize)>, narrow: &str) -> Value {
    let left: Map<String, Value> = left
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(name, count)| (name.to_owned(), json!(count)))
        .collect();

    if left.is_empty() {
        Value::Null
    } else {
        json!({ "left": left, "narrow": narrow })
    }
}

/// Shortens the lists at the JSON pointers given, as `cut` says, with the room given kept for fields
/// added later, beside the room every answer keeps. Returns how many entries each list left out, in the
/// order of the pointers: none for a list the document does not hold.
pub fn shorten(document: &mut Value, pointers: &[impl AsRef<str>], room: usize) -> Vec<usize> {
    let mut left = vec![0_usize; pointers.len()];
    let mut kept: Vec<Vec<usize>> = Vec::with_capacity(pointers.len());

    for (left, pointer) in left.iter_mut().zip(pointers) {
        let Some(Value::Array(entries)) = document.pointer_mut(pointer.as_ref()) else {
            kept.push(Vec::new());
            continue;
        };

        *left = entries.len().saturating_sub(ENTRIES);
        entries.truncate(ENTRIES);
        kept.push(entries.iter().map(|entry| entry.to_string().len()).collect());
    }
>>>>>>> replace
<<<<<<< find
    // Taking the last entry of an array of more than one removes it and the comma before it.
    while total > CHARACTERS - ROOM {
        let Some((most, _)) = kept
=======
    // Taking the last entry of an array of more than one removes it and the comma before it.
    while total + room > CHARACTERS - ROOM {
        let Some((most, _)) = kept
>>>>>>> replace
<<<<<<< find
            .enumerate()
            .map(|(index, (_, _, sizes))| (index, sizes.len() - taken[index]))
            .filter(|(_, remaining)| *remaining > 0)
=======
            .enumerate()
            .map(|(index, sizes)| (index, sizes.len() - taken[index]))
            .filter(|(_, remaining)| *remaining > 0)
>>>>>>> replace
<<<<<<< find
        };
        let sizes = &kept[most].2;
        let remaining = sizes.len() - taken[most];
=======
        };
        let sizes = &kept[most];
        let remaining = sizes.len() - taken[most];
>>>>>>> replace
<<<<<<< find

    for ((name, pointer, sizes), taken) in kept.iter().zip(taken) {
        if taken == 0 {
=======

    for (((left, pointer), sizes), taken) in left.iter_mut().zip(pointers).zip(&kept).zip(taken) {
        if taken == 0 {
>>>>>>> replace
<<<<<<< find

        if let Some(Value::Array(entries)) = document.pointer_mut(pointer) {
            entries.truncate(sizes.len() - taken);
=======

        if let Some(Value::Array(entries)) = document.pointer_mut(pointer.as_ref()) {
            entries.truncate(sizes.len() - taken);
>>>>>>> replace
<<<<<<< find

        let before = left.get(*name).and_then(Value::as_u64).unwrap_or(0);

        left.insert((*name).to_owned(), json!(before + taken as u64));
    }

    if left.is_empty() {
        Value::Null
    } else {
        json!({ "left": left, "narrow": narrow })
    }
}
=======

        *left += taken;
    }

    left
}
>>>>>>> replace
```

```rust edit path=src/serve/tools.rs
<<<<<<< find
//! The tools: what each is called, what it takes, what it answers, and how it is narrowed (MCP server
//! spec TOOL-1 to TOOL-7, ANS-1 to ANS-5, CHK-1).

=======
//! The tools: what each is called, what it takes, what it answers, and how it is narrowed (MCP server
//! spec TOOL-1 to TOOL-7, ANS-1 to ANS-5, CHK-1; several questions spec ASK-1 to ASK-4).

mod questions;

>>>>>>> replace
<<<<<<< find
    ImportPath,
}
=======
    ImportPath,
    /// `explain` (several questions spec ASK-1).
    Explain,
}
>>>>>>> replace
<<<<<<< find
    Line,
}
=======
    Line,
    /// A list of explain questions.
    Questions,
}
>>>>>>> replace
<<<<<<< find

/// What every tool takes: the checkout it is about (spec CHK-1).
=======

/// The lists of a document that can be cut, each by its name and its JSON pointer.
type Lists = &'static [(&'static str, &'static str)];

/// The lists of `explain_export`'s document (spec TOOL-5).
const EXPORT_LISTS: Lists = &[("uses", "/uses"), ("unfollowed", "/unfollowed")];

/// The lists of `explain_file`'s document (spec TOOL-6).
const FILE_LISTS: Lists = &[
    ("importers", "/importers"),
    ("imports", "/imports"),
    ("exports", "/exports"),
];

/// The lists of `import_path`'s document: a chain of hops is never cut (spec TOOL-7).
const CHAIN_LISTS: Lists = &[];

/// What every tool takes: the checkout it is about (spec CHK-1).
>>>>>>> replace
<<<<<<< find
/// line its cut and its over-time answer say narrows it.
const TOOLS: [(Name, &str, &str, &[Argument], &str); 7] = [
    (
=======
/// line its cut and its over-time answer say narrows it.
const TOOLS: [(Name, &str, &str, &[Argument], &str); 8] = [
    (
>>>>>>> replace
<<<<<<< find
         reach its file, and, when nothing uses it, the files whose imports cannot be followed. Use it before \
         removing an export, or to see who depends on it.",
        &[
=======
         reach its file, and, when nothing uses it, the files whose imports cannot be followed. Use it before \
         removing an export, or to see who depends on it. For more than one question, ask them together with \
         `explain`.",
        &[
>>>>>>> replace
<<<<<<< find
         exports and whether each is used, and its dead-code findings. Use it to see what depends on a file and \
         what it depends on.",
        &[FILE, CHECKOUT],
=======
         exports and whether each is used, and its dead-code findings. Use it to see what depends on a file and \
         what it depends on. For more than one question, ask them together with `explain`.",
        &[FILE, CHECKOUT],
>>>>>>> replace
<<<<<<< find
         first to the second, each hop with its file, line and specifier and whether it imports types only. Use \
         it to see why a file is loaded, or how two files are tied.",
        &[
=======
         first to the second, each hop with its file, line and specifier and whether it imports types only. Use \
         it to see why a file is loaded, or how two files are tied. For more than one question, ask them \
         together with `explain`.",
        &[
>>>>>>> replace
<<<<<<< find
    ),
];
=======
    ),
    (
        Name::Explain,
        "explain",
        "Answers several questions about one checkout from one reading of it, sooner than a call for each. Use it \
         whenever you have more than one question. Each question is of one of three kinds, which one call may mix: \
         `explain_export`, why an export is used or unused and who uses it; `explain_file`, what a file imports, \
         what imports it and what it exports; and `import_path`, how one file reaches another through imports. \
         The answers come in the order asked, and a question that cannot be answered has an error of its own \
         beside the others' answers.",
        &[
            (
                "questions",
                Kind::Questions,
                "The questions, 1 to 20, each with the kind it is as `ask` and that kind's own fields.",
            ),
            CHECKOUT,
        ],
        "ask fewer questions at once",
    ),
];
>>>>>>> replace
<<<<<<< find
        Name::ImportPath => &["from", "to"],
        Name::Audit | Name::Complexity | Name::Duplicates | Name::EntryPoints => &[],
=======
        Name::ImportPath => &["from", "to"],
        Name::Explain => &["questions"],
        Name::Audit | Name::Complexity | Name::Duplicates | Name::EntryPoints => &[],
>>>>>>> replace
<<<<<<< find
                        Kind::Line => json!({ "type": "integer", "minimum": 1, "description": said }),
                    };
=======
                        Kind::Line => json!({ "type": "integer", "minimum": 1, "description": said }),
                        Kind::Questions => questions::schema(said),
                    };
>>>>>>> replace
<<<<<<< find
    let given = Given::checked(name, takes, needs(tool), arguments)?;
    let asked = checkout::asked(hand_off, given.text("checkout"))?;
=======
    let given = Given::checked(name, takes, needs(tool), arguments)?;

    if tool == Name::Explain {
        return questions::document(hand_off, given.text("checkout"), given.questions());
    }

    let asked = checkout::asked(hand_off, given.text("checkout"))?;
>>>>>>> replace
<<<<<<< find
        Name::EntryPoints => (entry_points::document(start, &narrow)?, &[("entries", "/entries")]),
        Name::ExplainExport => (
            explain::document(
                start,
                &Question::Export {
                    path: given.needed("path"),
                    name: given.needed("name"),
                },
            )?,
            &[("uses", "/uses"), ("unfollowed", "/unfollowed")],
        ),
        Name::ExplainFile => (
            explain::document(
                start,
                &Question::File {
                    path: given.needed("path"),
                },
            )?,
            &[
                ("importers", "/importers"),
                ("imports", "/imports"),
                ("exports", "/exports"),
            ],
        ),
        // A chain of hops is never cut (spec TOOL-7).
        Name::ImportPath => (
            explain::document(
                start,
                &Question::Path {
                    from: given.needed("from"),
                    to: given.needed("to"),
                },
            )?,
            &[],
        ),
    };
=======
        Name::EntryPoints => (entry_points::document(start, &narrow)?, &[("entries", "/entries")]),
        Name::ExplainExport => (explain::document(start, &export(&given))?, EXPORT_LISTS),
        Name::ExplainFile => (explain::document(start, &file(&given))?, FILE_LISTS),
        Name::ImportPath => (explain::document(start, &chain(&given))?, CHAIN_LISTS),
        Name::Explain => unreachable!("`explain` was answered above"),
    };
>>>>>>> replace
<<<<<<< find

/// The tool's entry in the list.
=======

/// The question of a call of `explain_export`.
fn export(given: &Given<'_>) -> Question {
    Question::Export {
        path: given.needed("path"),
        name: given.needed("name"),
    }
}

/// The question of a call of `explain_file`.
fn file(given: &Given<'_>) -> Question {
    Question::File {
        path: given.needed("path"),
    }
}

/// The question of a call of `import_path`.
fn chain(given: &Given<'_>) -> Question {
    Question::Path {
        from: given.needed("from"),
        to: given.needed("to"),
    }
}

/// The tool's entry in the list.
>>>>>>> replace
<<<<<<< find
                    Kind::Line => "a line number from 1",
                };
=======
                    Kind::Line => "a line number from 1",
                    Kind::Questions => "a list of 1 to 20 questions",
                };
>>>>>>> replace
<<<<<<< find
                    Kind::Line => value.as_u64().is_some_and(|line| line >= 1),
                });
=======
                    Kind::Line => value.as_u64().is_some_and(|line| line >= 1),
                    Kind::Questions => value.is_array(),
                });
>>>>>>> replace
<<<<<<< find

    /// A line number argument, where it was given.
=======

    /// The questions, where they were given.
    fn questions(&self) -> &'a [Value] {
        self.0
            .get("questions")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice)
    }

    /// A line number argument, where it was given.
>>>>>>> replace
```

```rust path=src/serve/tools/questions.rs
//! The `explain` tool: several explain questions about one checkout, answered from one reading, each with
//! an answer or an error of its own (several questions spec ASK-1 to ASK-3, REPLY-1 to REPLY-7, LONG-1 to
//! LONG-3).

use std::path::Path;

use serde_json::{Value, json};

use super::{
    Argument, CHAIN_LISTS, CHECKOUT, EXPORT_LISTS, FILE_LISTS, Given, Lists, Name, chain, export, file, needs, tool_of,
};
use crate::INTERFACE_VERSION;
use crate::explain::{self, Question};
use crate::notice::{self, Notice};
use crate::serve::checkout::{self, Asked};
use crate::serve::cut;
use crate::stop::{self, Stop};

/// The most questions one call holds (spec ASK-1).
const MOST: usize = 20;

/// The longest an `error` is, as JSON text (spec LONG-3).
const ERROR: usize = 500;

/// The longest a question is, as JSON text, to be looked up and given back (spec LONG-3).
const QUESTION: usize = 700;

/// The most that what cannot be cut in the answers of one call takes together, as JSON text (spec LONG-3).
const FIXED: usize = 25_000;

/// What a question holds, for the error of one that is not one (spec REPLY-4).
const HELD: &str = "a question is an object whose `ask` is the kind it is, with that kind's own fields beside it: \
                    `explain_export` with `path` and `name`, `explain_file` with `path`, or `import_path` with \
                    `from` and `to`";

/// A question that can be looked up in the reading.
struct Wanted {
    /// The single tool that answers it alone.
    tool: Name,
    /// The lists of that tool's document that can be cut.
    lists: Lists,
    /// The question, its paths as the reading writes them.
    question: Question,
}

/// A question's answer.
struct Answered {
    /// The single tool that answers it alone.
    tool: Name,
    /// The lists of the answer that can be cut.
    lists: Lists,
    /// The answer.
    document: Value,
}

impl Answered {
    /// How long the answer is with every list that can be cut taken as empty (spec LONG-3).
    fn fixed(&self) -> usize {
        let lists: usize = self
            .lists
            .iter()
            .filter_map(|(_, pointer)| self.document.pointer(pointer))
            .map(|list| size(list) - "[]".len())
            .sum();

        size(&self.document) - lists
    }
}

/// The input schema of the list of questions: each a flat object that needs its `ask` alone, since not
/// every host is known to pass on a schema of alternatives (spec ASK-3).
pub fn schema(said: &str) -> Value {
    let field = |said: &str| json!({ "type": "string", "description": said });

    json!({
        "type": "array",
        "minItems": 1,
        "maxItems": MOST,
        "description": said,
        "items": {
            "type": "object",
            "properties": {
                "ask": {
                    "type": "string",
                    "enum": ["explain_export", "explain_file", "import_path"],
                    "description": "The kind of question, by the name of the tool that answers it alone.",
                },
                "path": field(
                    "With `explain_export` and `explain_file`: the file, by its path from the root, with `/` between \
                     folders."
                ),
                "name": field("With `explain_export`: the export's name, as the file exports it."),
                "from": field("With `import_path`: the file the chain starts from, by its path from the root."),
                "to": field("With `import_path`: the file the chain ends at, by its path from the root."),
            },
            "required": ["ask"],
            "additionalProperties": false,
        },
    })
}

/// The answers to the questions, in the order asked, about the checkout given or the server's own. The
/// project is read once, and not at all when no question can be looked up (spec REPLY-1, REPLY-2,
/// REPLY-5). A number of questions the tool does not take, a checkout that is refused and a reading that
/// stops refuse the whole call (spec REPLY-6).
pub fn document(hand_off: Option<&Path>, checkout: Option<&str>, questions: &[Value]) -> Result<Value, Stop> {
    if questions.is_empty() {
        return Err(Stop::new("`questions` is empty; give 1 to 20 questions"));
    }

    if questions.len() > MOST {
        return Err(Stop::new(format!(
            "`questions` holds {} questions, and one call takes at most {MOST}; ask the rest in another call",
            questions.len()
        )));
    }

    let Asked {
        start, checkout, place, ..
    } = checkout::asked(hand_off, checkout)?;
    let wanted: Vec<Result<Wanted, String>> = questions.iter().map(wanted).collect();
    let (mut answers, notices): (Vec<Result<Answered, String>>, Vec<Notice>) = if wanted.iter().any(Result::is_ok) {
        let reading = explain::read(start)?;
        let answers = wanted
            .into_iter()
            .map(|wanted| {
                let Wanted { tool, lists, question } = wanted?;

                match explain::answer(&reading, &question) {
                    Ok(document) => Ok(Answered { tool, lists, document }),
                    Err(stop) => Err(shortened(stop.line(), tool)),
                }
            })
            .collect();

        (answers, reading.notices)
    } else {
        (
            wanted.into_iter().filter_map(Result::err).map(Err).collect(),
            start.notices,
        )
    };

    if questions.len() > 1 {
        replace_longest(&mut answers);
    }

    let mut document = shared(questions, answers, notices);

    document["checkout"] = json!(checkout);
    document["place"] = json!(place);

    Ok(document)
}

/// The question as it can be looked up, or its error: what can be told without reading the project (spec
/// REPLY-4, REPLY-5).
fn wanted(question: &Value) -> Result<Wanted, String> {
    if size(question) > QUESTION {
        return Err(stop::line(&format!(
            "the question is too long, over {QUESTION} bytes as JSON; ask it with the tool that answers it alone"
        )));
    }

    let fields = question.as_object().ok_or_else(|| stop::line(HELD))?;
    let (tool, made, lists): (Name, fn(&Given<'_>) -> Question, Lists) = match fields.get("ask").and_then(Value::as_str)
    {
        Some("explain_export") => (Name::ExplainExport, export, EXPORT_LISTS),
        Some("explain_file") => (Name::ExplainFile, file, FILE_LISTS),
        Some("import_path") => (Name::ImportPath, chain, CHAIN_LISTS),
        _ => return Err(stop::line(HELD)),
    };
    let (_, name, _, takes, _) = tool_of(tool);
    let takes: Vec<Argument> = takes
        .iter()
        .copied()
        .filter(|(argument, _, _)| *argument != CHECKOUT.0)
        .collect();
    let mut own = fields.clone();

    own.remove("ask");

    Given::checked(name, &takes, needs(tool), &own)
        .and_then(|given| explain::checked(&made(&given)))
        .map(|question| Wanted { tool, lists, question })
        .map_err(|stop| shortened(stop.line(), tool))
}

/// Replaces the answer with the most that cannot be cut by an error that names its single tool, while what
/// cannot be cut in all of them takes more than its share of the document (spec LONG-3).
fn replace_longest(answers: &mut [Result<Answered, String>]) {
    let mut sizes: Vec<usize> = answers
        .iter()
        .map(|answer| answer.as_ref().map_or(0, Answered::fixed))
        .collect();

    while sizes.iter().sum::<usize>() > FIXED {
        let Some((longest, _)) = sizes
            .iter()
            .enumerate()
            .max_by_key(|(index, size)| (**size, std::cmp::Reverse(*index)))
        else {
            break;
        };

        if let Ok(Answered { tool, .. }) = &answers[longest] {
            answers[longest] = Err(stop::line(&format!(
                "the answer is too long to share a call with others; ask `{}` for it alone",
                tool_of(*tool).1
            )));
        }

        sizes[longest] = 0;
    }
}

/// The document of the answers and errors, each beside its question, its lists cut together under the
/// limits of one answer, and each answer with a word of what its own lists left out (spec REPLY-2, LONG-1,
/// LONG-2).
fn shared(questions: &[Value], answers: Vec<Result<Answered, String>>, notices: Vec<Notice>) -> Value {
    let mut entries = Vec::with_capacity(answers.len());
    let mut pointers = Vec::new();
    let mut cuts = Vec::new();
    let mut room = 0;

    for (index, (question, answer)) in questions.iter().zip(answers).enumerate() {
        let shown = if size(question) > QUESTION {
            &Value::Null
        } else {
            question
        };
        let mut entry = json!({ "question": shown });

        match answer {
            Ok(Answered { tool, lists, document }) => {
                let narrow = format!("{}; a call of its own may hold more", tool_of(tool).4);
                // No list can leave out more than all it holds, so no `cut` is longer than this one.
                let whole = lists.iter().map(|(name, pointer)| {
                    (
                        *name,
                        document.pointer(pointer).and_then(Value::as_array).map_or(0, Vec::len),
                    )
                });

                room += size(&cut::said(whole, &narrow)) + r#","cut":"#.len();
                pointers.extend(
                    lists
                        .iter()
                        .map(|(_, pointer)| format!("/answers/{index}/answer{pointer}")),
                );
                cuts.push((index, lists, narrow));
                entry["answer"] = document;
            }
            Err(error) => entry["error"] = json!(error),
        }

        entries.push(entry);
    }

    let mut document = json!({ "interfaceVersion": INTERFACE_VERSION, "notices": notice::printed(notices) });

    document["answers"] = Value::Array(entries);

    let mut left = cut::shorten(&mut document, &pointers, room).into_iter();

    for (index, lists, narrow) in cuts {
        document["answers"][index]["answer"]["cut"] =
            cut::said(lists.iter().map(|(name, _)| *name).zip(left.by_ref()), &narrow);
    }

    document
}

/// An error's line, cut at the longest an error is, where it then says that the single tool gives it whole
/// (spec LONG-3).
fn shortened(line: String, tool: Name) -> String {
    if size(&json!(line)) <= ERROR {
        return line;
    }

    let end = format!("... (cut here; `{}` gives it whole)", tool_of(tool).1);
    let mut left = ERROR - size(&json!(end));
    let mut kept: String = line
        .chars()
        .take_while(|character| {
            let taken = size(&json!(character)) - r#""""#.len();
            let fits = taken <= left;

            left = left.saturating_sub(taken);
            fits
        })
        .collect();

    kept.push_str(&end);
    kept
}

/// How long a value is as compact JSON text, in bytes, as a cut counts it.
fn size(value: &Value) -> usize {
    value.to_string().len()
}

#[cfg(test)]
mod tests;
```

- [ ] **Step 4: Run the tests to see them pass**

Run the Test line. Expected: both commands end in `test result: ok`, the first with ten tests of
`serve::tools::questions` among them.

- [ ] **Step 5: Commit**

```bash
git add src/explain.rs src/reading.rs src/serve tests/serve.rs
git commit -m "feat(serve): answer several explain questions from one reading"
```

Expected: one commit, which the hooks accept.

### Task 2: The guide

**Implements:** DOC-1, DOC-2

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Change: `CONTRIBUTING.md`, `scripts/contributing.test.mjs`

**Interfaces:**
- Consumes: the tool of Task 1.
- Produces: the guide's words on `explain`, and that it is a draft.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find

test('the guide says each package has a release pull request of its own, released and approved on its own (untagged spec DOCS-1)', () => {
=======

test('the guide says what the server\'s `explain` tool takes and answers, and that it is a draft (several questions spec DOC-1, DOC-2)', () => {
  const text = guide.replace(/\s+/gu, ' ');

  for (const said of [
    '`explain_file`, `import_path` and `explain`. Each tool but `explain` answers its command\'s document',
    '`explain` has no command: it takes 1 to 20 `questions` about one checkout',
    'answers them all from one reading, in the order asked',
    'or an `error` of its own',
    'The server\'s eighth tool, `explain`, is a draft, outside interface version 1',
    'the fields of a question and the values of `ask` may change in any release, whose notes say so',
    'once the calls agents make after the swap have been counted',
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the guide says each package has a release pull request of its own, released and approved on its own (untagged spec DOCS-1)', () => {
>>>>>>> replace
```

- [ ] **Step 2: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and
  `import_path`. Each tool answers its command's
  document, compact, about the server's checkout or another checkout of the repository named by its
=======
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file`,
  `import_path` and `explain`. Each tool but `explain` answers its command's
  document, compact, about the server's checkout or another checkout of the repository named by its
>>>>>>> replace
<<<<<<< find
  the hand-off file's declarations, afresh at each call. It ends with exit 0 when its standard input
  closes.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct]`
=======
  the hand-off file's declarations, afresh at each call. It ends with exit 0 when its standard input
  closes. `explain` has no command: it takes 1 to 20 `questions` about one checkout, each with an `ask`
  of `explain_export`, `explain_file` or `import_path` and that tool's own arguments, and answers them
  all from one reading, in the order asked. Each question has an `answer`, which is that tool's
  document without the fields that stand once at the top, or an `error` of its own.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct]`
>>>>>>> replace
<<<<<<< find

A `complexity` finding carries its function's scores in its property bag, `complexity`:
=======

The server's eighth tool, `explain`, is a draft, outside interface version 1: its name, its arguments,
the fields of a question and the values of `ask` may change in any release, whose notes say so. The
draft ends by a change of its own, once the calls agents make after the swap have been counted.

A `complexity` finding carries its function's scores in its property bag, `complexity`:
>>>>>>> replace
```

- [ ] **Step 3: Run the gates**

Run the seven commands `CONTRIBUTING.md` lists under "The gates". Expected: each exits 0, with no existing test
changed but the one that lists the tools (CHECK-6).

- [ ] **Step 4: Commit**

```bash
git add CONTRIBUTING.md scripts/contributing.test.mjs
git commit -m "docs: say what the explain tool takes, and that it is a draft"
```

Expected: one commit, which the hooks accept.

### Task 3: The live check on Linux

**Implements:** DOC-4, MEAS-1, MEAS-2, MEAS-3, MEAS-4

**Check:** On the owner's Linux machine, with a release build of this branch and one of the `main` commit it last
took in, on yakshaver at one recorded commit with its hand-off file: (1) through the server, one call of
`explain` with five questions of all three kinds gives five answers in the order asked, each the same as its
single tool's, and the same call with one misspelled path gives that question an error and the other four their
answers; (2) the eight kinds of run MEAS-1 names are timed ten times each, taking turns; (3) the five questions
in one call are answered sooner than as five single calls sent at once, and the seconds saved are written down;
(4) a call of each single tool is within a tenth of the older build's time, or faster. A comparison that misses
is timed once more; one that misses again holds the work back, and the owner decides. The session runs all of
this and the owner reads the result. At handover the session also tells the owner what yakshaver's design spec
is owed (DOC-4), and asks whether to queue an item for counting the calls made after the swap (DOC-1).

**Files:** none in the repository.

**Interfaces:**
- Consumes: both release builds, and yakshaver's hand-off file.
- Produces: the timing script and its Linux results, in the item's report folder.

### Task 4: The live check on Windows

**Implements:** MEAS-1, MEAS-2, MEAS-3, MEAS-4

**Check:** The session sends the owner's Windows machine a package with both builds, or the source to build them
there, the timing script, a hand-off file to fill in, and instructions, which also say how to make a checkout of
yakshaver at the recorded commit. The owner runs it. It does there what steps 1 to 4 of Task 3 do, and prints
each comparison with whether it meets the bar. The owner sends the results back, and validates once they are
judged too.

**Files:** none in the repository.

**Interfaces:**
- Consumes: the package.
- Produces: the Windows results, in the item's report folder.

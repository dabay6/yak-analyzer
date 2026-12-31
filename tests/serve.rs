//! Starts the built binary's `serve` on made-up projects, speaks MCP to it over its standard input and
//! output, and checks the handshake, the tools, the checkouts they answer about, how they are narrowed
//! and cut, and how the server refuses and ends (MCP server spec SRV-1 to SRV-10, CHK-1 to CHK-5, ANS-1
//! to ANS-5, TOOL-1 to TOOL-7, CLI-1, CLI-2), and that `explain` answers what its single tools answer
//! (several questions spec CHECK-2, CHECK-6).

#[expect(
    dead_code,
    reason = "the shared project helpers include running `graph` and reading a document's paths, which these tests do not need"
)]
#[path = "common/project.rs"]
mod project;

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};

use serde_json::{Value, json};

use project::{Project, READ_THROUGH_GIT, notices, printed};

/// A server started in a project's checkout, and the lines it has written.
struct Session {
    /// The server.
    child: Child,
    /// Its standard input.
    input: ChildStdin,
    /// Its standard output, a line at a time.
    output: BufReader<ChildStdout>,
    /// The id of the next request.
    next: u64,
}

impl Session {
    /// Starts `serve` in the checkout, with the hand-off file given or with none, without the handshake.
    fn bare(project: &Project, hand_off: Option<&str>) -> Self {
        Self::changed(project, hand_off, |_| {})
    }

    /// Starts `serve` in the checkout, with the hand-off file given or with none, after the change the test
    /// asks for, without the handshake.
    fn changed(project: &Project, hand_off: Option<&str>, change: impl FnOnce(&mut Command)) -> Self {
        let mut binary = project.binary("serve");

        if let Some(file) = hand_off {
            binary.args(["--hand-off", file]);
        }

        change(&mut binary);

        let mut child = binary
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the binary starts");
        let input = child.stdin.take().expect("its standard input is piped");
        let output = BufReader::new(child.stdout.take().expect("its standard output is piped"));

        Self {
            child,
            input,
            output,
            next: 1,
        }
    }

    /// Starts `serve` in the checkout and makes the handshake, at the protocol version `2025-11-25`.
    fn start(project: &Project, hand_off: Option<&str>) -> Self {
        Self::shaken(Self::bare(project, hand_off))
    }

    /// Makes the handshake with a server started bare, at the protocol version `2025-11-25`.
    fn shaken(mut session: Self) -> Self {
        let answer = session.request(
            "initialize",
            &json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }),
        );

        assert_eq!(answer["result"]["protocolVersion"], json!("2025-11-25"), "{answer}");
        session.line(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string());
        session
    }

    /// Writes one line on the server's standard input.
    fn line(&mut self, text: &str) {
        writeln!(self.input, "{text}").expect("the server reads its standard input");
        self.input.flush().expect("the server reads its standard input");
    }

    /// Sends a request and returns the server's answer to it. Every line the server writes on standard
    /// output before it must be a JSON-RPC message (spec SRV-9).
    fn request(&mut self, method: &str, params: &Value) -> Value {
        let id = self.next;

        self.next += 1;
        self.line(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string());
        self.answer(id)
    }

    /// The server's answer to the request of the id given, past any other message it writes first.
    fn answer(&mut self, id: u64) -> Value {
        loop {
            let mut line = String::new();

            assert!(
                self.output.read_line(&mut line).expect("the server writes lines") > 0,
                "the server ended before it answered"
            );

            let message: Value = serde_json::from_str(&line).expect("every line on standard output is JSON");

            assert_eq!(message["jsonrpc"], json!("2.0"), "{line}");

            if message["id"] == json!(id) {
                return message;
            }
        }
    }

    /// Calls a tool and returns whether its answer is an error, and its one text item.
    fn call(&mut self, tool: &str, arguments: &Value) -> (bool, String) {
        let answer = self.request("tools/call", &json!({ "name": tool, "arguments": arguments }));
        let result = &answer["result"];
        let content = result["content"].as_array().expect("a tool result has content");

        assert_eq!(content.len(), 1, "{answer}");
        assert_eq!(content[0]["type"], json!("text"), "{answer}");

        (
            result["isError"] == json!(true),
            content[0]["text"].as_str().expect("a text item").to_owned(),
        )
    }

    /// Calls a tool that must answer, and returns its document, after checking that it is written
    /// compactly (spec ANS-1).
    fn document(&mut self, tool: &str, arguments: &Value) -> Value {
        let (refused, text) = self.call(tool, arguments);

        assert!(!refused, "{text}");
        assert!(!text.contains('\n'), "{text}");

        serde_json::from_str(&text).expect("a tool's text is one JSON document")
    }

    /// Calls a tool that must refuse, and returns its one line.
    fn refusal(&mut self, tool: &str, arguments: &Value) -> String {
        let (refused, text) = self.call(tool, arguments);

        assert!(refused, "{text}");
        assert_eq!(text.lines().count(), 1, "{text}");

        text
    }

    /// Closes the server's standard input and returns how it ended and what it wrote on standard error.
    fn end(mut self) -> (ExitStatus, String) {
        drop(self.input);

        let mut rest = String::new();

        while self.output.read_line(&mut rest).expect("the server writes lines") > 0 {}

        let ended = self.child.wait_with_output().expect("the server ends");

        (ended.status, String::from_utf8_lossy(&ended.stderr).into_owned())
    }
}

/// The checkout's top folder as git prints it, as an answer names it (spec CHK-4).
fn top(project: &Project) -> String {
    project.git(&["rev-parse", "--show-toplevel"]).trim().to_owned()
}

/// A path as text.
fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// A tool's document without the fields the server adds: its command's document (spec ANS-2).
fn command_s(mut document: Value) -> Value {
    if let Some(fields) = document.as_object_mut() {
        fields.remove("checkout");
        fields.remove("place");
        fields.remove("cut");
    }

    document
}

/// Two functions whose bodies are the same, in lines 1 to 7 and 9 to 15.
const COPIES: &str = r"export function first(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return total;
}

export function second(items: number[]) {
  const total = items.length;
  if (total > 10) {
    return total * 2;
  }
  return total;
}
";

/// A project of one package, its base the commit on `main` and the branch `branch` checked out, with a
/// new unused export on the branch beside one the base has, two copies of a body, and functions over
/// the cyclomatic limit the hand-off file gives; and that file's path.
fn made(name: &str) -> (Project, String) {
    let project = Project::new(name);

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "import { a } from './a';\nimport { first, second } from './b';\na(first, second);\n",
        )
        .write(
            "src/a.ts",
            "export const a = (..._: unknown[]): void => {};\nexport const old = 1;\n",
        )
        .write("src/b.ts", COPIES)
        .commit();
    project.git(&["switch", "--quiet", "-c", "branch"]);
    project
        .write(
            "src/a.ts",
            "export const a = (..._: unknown[]): void => {};\nexport const old = 1;\nexport const fresh = 2;\n",
        )
        .commit();

    let hand_off = project.hand_off(
        &project.root,
        &["."],
        json!([{
            "name": "typescript",
            "interfaceVersion": 1,
            "pack": {},
            "project": { "cyclomaticLimit": 1, "duplicationMinimum": 20 }
        }]),
    );

    (project, hand_off)
}

#[test]
fn answers_the_handshake_and_lists_eight_read_only_tools_without_reading_anything() {
    // The hand-off file is not there: the server starts and lists its tools without reading it (spec
    // SRV-5).
    let project = Project::new("serve-handshake");
    let mut session = Session::bare(&project, Some(&text(&project.home.join("missing.json"))));
    let answer = session.request(
        "initialize",
        &json!({ "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }),
    );
    let result = &answer["result"];

    assert_eq!(result["serverInfo"]["name"], json!("yak-analyzer"));
    assert_eq!(result["serverInfo"]["version"], json!(env!("CARGO_PKG_VERSION")));
    assert_eq!(
        result["capabilities"]
            .as_object()
            .map(|fields| fields.keys().collect::<Vec<_>>()),
        Some(vec![&"tools".to_owned()])
    );

    session.line(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string());

    let listed = session.request("tools/list", &json!({}));
    let tools = listed["result"]["tools"].as_array().expect("a list of tools");
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("a name"))
        .collect();

    assert_eq!(
        names,
        [
            "audit",
            "complexity",
            "duplicates",
            "entry_points",
            "explain_export",
            "explain_file",
            "import_path",
            "explain"
        ]
    );

    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], json!(true), "{tool}");
        assert_eq!(
            tool["inputSchema"]["properties"]["checkout"]["type"],
            json!("string"),
            "{tool}"
        );
        assert!(tool.get("outputSchema").is_none(), "{tool}");
    }

    // The explain tools say which arguments they need (spec TOOL-5 to TOOL-7).
    assert_eq!(tools[4]["inputSchema"]["required"], json!(["path", "name"]));
    assert_eq!(tools[5]["inputSchema"]["required"], json!(["path"]));
    assert_eq!(tools[6]["inputSchema"]["required"], json!(["from", "to"]));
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

    assert!(refused.starts_with("yak-analyzer: the hand-off file "), "{refused}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn goes_on_past_a_line_that_is_not_a_message_and_refuses_a_tool_it_does_not_offer() {
    let (project, hand_off) = made("serve-lines");
    let mut session = Session::start(&project, Some(&hand_off));

    // A line that is not JSON, and one that is JSON but not a message, leave the server taking the next
    // one (spec SRV-2).
    session.line("this is not JSON");
    session.line(r#"{"hello":"world"}"#);

    let document = session.document("entry_points", &json!({}));

    assert_eq!(document["entries"][0]["path"], json!("src/index.ts"));

    let unknown = session.request("tools/call", &json!({ "name": "explain_everything", "arguments": {} }));

    assert_eq!(unknown["error"]["code"], json!(-32602), "{unknown}");

    // An argument of the wrong kind, and one the tool does not take, are refused, naming the argument
    // and what the tool takes (spec ANS-4).
    let wrong = session.refusal("complexity", &json!({ "all": "yes" }));

    assert!(
        wrong.contains("`all`") && wrong.contains("`path` (a string)"),
        "{wrong}"
    );

    let unknown_argument = session.refusal("entry_points", &json!({ "rule": "unused-file" }));

    assert!(unknown_argument.contains("`rule`"), "{unknown_argument}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn answers_a_request_of_the_newest_protocol_that_carries_its_version_in_place_of_a_handshake() {
    let (project, hand_off) = made("serve-newest");
    let mut session = Session::bare(&project, Some(&hand_off));
    let answer = session.request(
        "tools/call",
        &json!({
            "_meta": {
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {}
            },
            "name": "entry_points",
            "arguments": {}
        }),
    );

    assert_eq!(answer["result"]["isError"], json!(false), "{answer}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn each_tool_answers_its_command_s_document_narrowed_with_its_checkout_and_place() {
    let (project, hand_off) = made("serve-tools");
    let mut session = Session::start(&project, Some(&hand_off));

    let complexity = session.document("complexity", &json!({ "path": "src/b.ts" }));

    assert_eq!(complexity["checkout"], json!(top(&project)));
    assert_eq!(complexity["place"], json!("."));
    assert_eq!(complexity["cut"], Value::Null);
    assert!(
        complexity["functions"]
            .as_array()
            .is_some_and(|functions| functions.len() == 2 && functions.iter().all(|f| f["path"] == json!("src/b.ts"))),
        "{complexity}"
    );
    // The command prints the same document, with the same narrowing (spec CLI-1, CLI-2).
    assert_eq!(
        command_s(complexity),
        printed(&project.start("complexity", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src/b.ts"]);
        }))
    );

    let duplicates = session.document(
        "duplicates",
        &json!({ "path": "src/b.ts", "startLine": 9, "endLine": 10 }),
    );

    assert_eq!(duplicates["groups"].as_array().map(Vec::len), Some(1), "{duplicates}");
    assert_eq!(
        command_s(duplicates),
        printed(&project.start("duplication", |binary| {
            binary.args([
                "--hand-off",
                &hand_off,
                "--path",
                "src/b.ts",
                "--start-line",
                "9",
                "--end-line",
                "10",
            ]);
        }))
    );

    let outside = session.document("duplicates", &json!({ "path": "src/b.ts", "startLine": 16 }));

    assert_eq!(outside["groups"], json!([]));

    let entries = session.document("entry_points", &json!({ "path": "src" }));

    assert_eq!(entries["entries"].as_array().map(Vec::len), Some(1), "{entries}");
    assert_eq!(entries["entryFaults"], json!([]));
    assert_eq!(
        command_s(entries),
        printed(&project.start("entry-points", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src"]);
        }))
    );
    assert_eq!(
        session.document("entry_points", &json!({ "path": "lib" }))["entries"],
        json!([])
    );

    // A path that leaves the root, or holds a `\`, and a range of lines with no file or in a folder, are
    // refused (spec CHK-5, TOOL-3).
    for (tool, arguments, said) in [
        ("complexity", json!({ "path": "../elsewhere" }), "leaves the root"),
        ("complexity", json!({ "path": "src\\b.ts" }), "leaves the root"),
        ("duplicates", json!({ "startLine": 3 }), "needs the file"),
        ("duplicates", json!({ "path": "src", "endLine": 3 }), "is a folder"),
    ] {
        let refused = session.refusal(tool, &arguments);

        assert!(refused.contains(said), "{arguments}: {refused}");
    }

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn the_explain_tools_answer_their_commands_documents_and_refuse_what_they_cannot_answer() {
    let (project, hand_off) = made("serve-explain");
    let mut session = Session::start(&project, Some(&hand_off));

    let old = session.document("explain_export", &json!({ "path": "src/a.ts", "name": "old" }));

    assert_eq!(old["checkout"], json!(top(&project)));
    assert_eq!(old["place"], json!("."));
    assert_eq!(old["cut"], Value::Null);
    assert_eq!(old["exports"][0]["finding"]["rule"], json!("unused-export"), "{old}");
    assert_eq!(old["uses"], json!([]));
    // The command prints the same document (spec CLI-1).
    assert_eq!(
        command_s(old),
        printed(&project.start("explain-export", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src/a.ts", "--name", "old"]);
        }))
    );

    let used = session.document("explain_export", &json!({ "path": "src/a.ts", "name": "a" }));

    assert_eq!(used["uses"][0]["by"], json!("src/index.ts"), "{used}");

    let file = session.document("explain_file", &json!({ "path": "src/a.ts" }));

    assert_eq!(
        file["importers"],
        json!([{ "line": 1, "path": "src/index.ts", "specifier": "./a" }])
    );
    assert_eq!(
        command_s(file),
        printed(&project.start("explain-file", |binary| {
            binary.args(["--hand-off", &hand_off, "--path", "src/a.ts"]);
        }))
    );

    let path = session.document("import_path", &json!({ "from": "src/index.ts", "to": "src/b.ts" }));

    assert_eq!(path["reachable"], json!(true));
    assert_eq!(path["hops"][0]["specifier"], json!("./b"));
    assert_eq!(
        command_s(path),
        printed(&project.start("import-path", |binary| {
            binary.args(["--hand-off", &hand_off, "--from", "src/index.ts", "--to", "src/b.ts"]);
        }))
    );
    assert_eq!(
        session.document("import_path", &json!({ "from": "src/a.ts", "to": "src/b.ts" }))["reachable"],
        json!(false)
    );

    // A needed argument left out, a name the file does not export, a file the checkout does not hold and a
    // path that leaves the root are refused (spec ANS-4, CHK-5).
    for (tool, arguments, said) in [
        (
            "explain_export",
            json!({ "path": "src/a.ts" }),
            "needs the argument `name`",
        ),
        ("import_path", json!({ "to": "src/a.ts" }), "needs the argument `from`"),
        (
            "explain_export",
            json!({ "path": "src/a.ts", "name": "none" }),
            "exports no `none`",
        ),
        ("explain_file", json!({ "path": "src/none.ts" }), "holds no file"),
        (
            "import_path",
            json!({ "from": "../elsewhere.ts", "to": "src/a.ts" }),
            "leaves the root",
        ),
    ] {
        let refused = session.refusal(tool, &arguments);

        assert!(refused.contains(said), "{arguments}: {refused}");
    }

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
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
    let (project, hand_off) = made("serve-audit");
    let main = project.git(&["rev-parse", "main"]).trim().to_owned();
    let mut session = Session::start(&project, Some(&hand_off));

    let given = session.document("audit", &json!({ "base": "main", "rule": "unused-export" }));

    assert_eq!(given["base"], json!({ "commit": main, "from": "argument" }));
    assert_eq!(given["checkout"], json!(top(&project)));

    let results = given["report"]["runs"][0]["results"]
        .as_array()
        .expect("a list of results");
    let marked: Vec<(&str, &str)> = results
        .iter()
        .map(|result| {
            (
                result["ruleId"].as_str().expect("a rule"),
                result["baselineState"].as_str().expect("a state"),
            )
        })
        .collect();

    assert_eq!(marked, [("unused-export", "new"), ("unused-export", "unchanged")]);

    // The command prints the report with the same narrowing, new and unchanged in its own order (spec
    // CLI-2).
    let command = printed(&project.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off, "--base", "main", "--rule", "unused-export"]);
    }));

    assert_eq!(command["runs"][0]["results"].as_array().map(Vec::len), Some(2));

    let narrowed = session.document("audit", &json!({ "base": "main", "path": "src/a.ts" }));
    let uris: Vec<&str> = narrowed["report"]["runs"][0]["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| {
            result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                .as_str()
                .expect("a file")
        })
        .collect();

    assert_eq!(uris, ["src/a.ts", "src/a.ts"]);

    // With no base and no origin/HEAD, the call asks for one; with origin/HEAD, it takes the merge base
    // (spec TOOL-1).
    let asked = session.refusal("audit", &json!({}));

    assert!(asked.contains("`base`"), "{asked}");

    project.git(&["update-ref", "refs/remotes/origin/main", "main"]);
    project.git(&["symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main"]);

    assert_eq!(
        session.document("audit", &json!({}))["base"],
        json!({ "commit": main, "from": "merge-base" })
    );

    // A base the hand-off file states wins over the merge base, and the file is read afresh at each call
    // (spec SRV-7).
    let mut stated: Value =
        serde_json::from_str(&fs::read_to_string(&hand_off).expect("the file is there")).expect("the file is JSON");

    stated["base"] = json!(main);
    fs::write(&hand_off, stated.to_string()).expect("the file can be written");

    assert_eq!(
        session.document("audit", &json!({}))["base"],
        json!({ "commit": main, "from": "hand-off" })
    );

    let refused = session.refusal("audit", &json!({ "base": "--output=written.txt" }));

    assert!(refused.contains("name the commit another way"), "{refused}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn answers_about_another_checkout_of_the_repository_and_refuses_a_folder_that_is_not_one() {
    let (project, hand_off) = made("serve-checkouts");
    let linked = project.home.join("linked");

    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);

    let linked_top = String::from_utf8_lossy(
        &std::process::Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .current_dir(&linked)
            .output()
            .expect("git starts")
            .stdout,
    )
    .trim()
    .to_owned();
    let mut session = Session::start(&project, Some(&hand_off));

    // With no hand-off file of its own, the checkout is read with the server's declarations, with a
    // notice (spec CHK-3).
    let borrowed = session.document("complexity", &json!({ "checkout": text(&linked) }));

    assert_eq!(borrowed["checkout"], json!(linked_top));
    assert_eq!(borrowed["place"], json!("."));
    assert!(notices(&borrowed).contains(&"no-hand-off-for-checkout"), "{borrowed}");
    assert_eq!(borrowed["functions"].as_array().map(Vec::len), Some(2), "{borrowed}");

    // With its own file in the siblings folder, it is read with that file's declarations: here no limit,
    // so no function is over one.
    let siblings = project.home.join("hand-off");
    let own = json!({
        "formatVersion": 1,
        "root": text(&linked),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "siblings": text(&siblings),
    });

    fs::write(siblings.join("linked.json"), own.to_string()).expect("the file can be written");
    fs::write(siblings.join("store.json"), r#"{ "formatVersion": 2 }"#).expect("the file can be written");
    fs::write(siblings.join("broken.json"), "not JSON").expect("the file can be written");

    let read = session.document("complexity", &json!({ "checkout": text(&linked) }));

    assert!(!notices(&read).contains(&"no-hand-off-for-checkout"), "{read}");
    assert_eq!(read["functions"], json!([]));

    // Two files for one checkout are refused, naming them.
    fs::write(siblings.join("linked-again.json"), own.to_string()).expect("the file can be written");

    let twice = session.refusal("complexity", &json!({ "checkout": text(&linked) }));

    assert!(
        twice.contains("more than one hand-off file") && twice.contains("linked-again.json"),
        "{twice}"
    );

    // A folder that is not one of the repository's checkouts is refused, listing those git names (spec
    // CHK-2).
    let elsewhere = session.refusal("complexity", &json!({ "checkout": text(&project.home) }));

    assert!(
        elsewhere.contains("is not one of this repository's checkouts"),
        "{elsewhere}"
    );
    assert!(elsewhere.contains(&linked_top), "{elsewhere}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn a_root_belongs_to_the_checkout_that_holds_it_most_closely() {
    let (project, made_for_main) = made("serve-nested");
    let nested = project.root.join(".worktrees").join("nested");
    let linked = project.home.join("linked");
    let siblings = project.home.join("hand-off");

    project.write(".gitignore", ".worktrees/\n").commit();
    project.git(&["worktree", "add", "--quiet", "-b", "nested", &text(&nested)]);
    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);
    fs::remove_file(&made_for_main).expect("the main checkout's file is there");

    let written = |name: &str, root: &Path| {
        let file = siblings.join(name);
        let document = json!({
            "formatVersion": 1,
            "root": text(root),
            "detection": { "folders": ["."], "truncated": false },
            "stacks": [],
            "siblings": text(&siblings),
        });

        fs::write(&file, document.to_string()).expect("the file can be written");
        text(&file)
    };
    let own = written("linked.json", &linked);

    written("nested.json", &nested);

    // The server runs in `linked`. The file whose root is in `nested` lies inside the main checkout too,
    // but belongs to `nested`, which holds it more closely: the main checkout has no file of its own
    // (spec CHK-3).
    let mut session = Session::start(&project, Some(&own));
    let main = session.document("entry_points", &json!({ "checkout": text(&project.root) }));

    assert_eq!(main["checkout"], json!(top(&project)));
    assert!(notices(&main).contains(&"no-hand-off-for-checkout"), "{main}");

    let inner = session.document("entry_points", &json!({ "checkout": text(&nested) }));

    assert!(!notices(&inner).contains(&"no-hand-off-for-checkout"), "{inner}");

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn a_long_answer_is_cut_under_its_limit_and_says_what_it_left_out_and_how_to_narrow_it() {
    let project = Project::new("serve-cut");
    let functions = (0..600).fold(String::new(), |mut written, index| {
        let _ = writeln!(
            written,
            "export function f{index}(a: boolean) {{ if (a) {{ return 1; }} return 0; }}"
        );

        written
    });

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write("src/index.ts", &functions);

    let hand_off = project.hand_off(
        &project.root,
        &["."],
        json!([{ "name": "typescript", "interfaceVersion": 1, "pack": {}, "project": { "cyclomaticLimit": 1 } }]),
    );
    let mut session = Session::start(&project, Some(&hand_off));
    let (refused, text) = session.call("complexity", &json!({}));

    assert!(!refused, "{text}");
    assert!(text.len() <= 60_000, "{}", text.len());

    let document: Value = serde_json::from_str(&text).expect("a tool's text is one JSON document");
    let kept = document["functions"].as_array().map_or(0, Vec::len);

    assert!(kept > 0 && kept < 500, "{kept}");
    assert_eq!(document["cut"]["left"]["functions"], json!(600 - kept));
    assert_eq!(
        document["cut"]["narrow"],
        json!("narrow it with `path`, or leave out `all`")
    );
    // The command never cuts (spec ANS-3).
    assert_eq!(
        printed(&project.start("complexity", |binary| {
            binary.args(["--hand-off", &hand_off]);
        }))["functions"]
            .as_array()
            .map(Vec::len),
        Some(600)
    );

    let (status, error) = session.end();

    assert_eq!(status.code(), Some(0));
    assert_eq!(error, "");
}

#[test]
fn the_checkout_check_answers_in_process_as_git_answers_wherever_the_server_starts() {
    let project = Project::new("serve-where");
    let linked = project.home.join("linked");
    let gone = project.home.join("gone");

    project.write("app/src/main.ts", "").commit();
    project.git(&["worktree", "add", "--quiet", "-b", "linked", &text(&linked)]);
    project.git(&["worktree", "add", "--quiet", "-b", "gone", &text(&gone)]);
    // A worktree removed from disk without `git worktree remove` is still one git lists.
    fs::remove_dir_all(&gone).expect("the worktree's folder can be removed");

    let mut starts = vec![project.root.join("app"), linked.join("app")];

    #[cfg(unix)]
    {
        let through_link = project.home.join("through-link");

        std::os::unix::fs::symlink(&project.root, &through_link).expect("a link can be made");
        starts.push(through_link.join("app"));
    }

    // Where the file system ignores letter case, the same folder spelled otherwise.
    if cfg!(any(windows, target_os = "macos")) {
        starts.push(project.root.join("APP"));
    }

    for start in starts {
        let answers = |through_git: &str| {
            let mut session = Session::shaken(Session::changed(&project, None, |binary| {
                binary.current_dir(&start).env(READ_THROUGH_GIT, through_git);
            }));
            let document = session.document("entry_points", &json!({}));
            let refused = session.refusal("entry_points", &json!({ "checkout": text(&project.home) }));
            let (status, error) = session.end();

            assert_eq!(status.code(), Some(0), "{error}");

            (document, refused)
        };
        let (in_process, in_process_refused) = answers("0");
        let (through_git, through_git_refused) = answers("1");

        assert!(!notices(&in_process).contains(&"read-through-git"), "{in_process}");
        assert_eq!(
            notices(&through_git)
                .iter()
                .filter(|kind| **kind == "read-through-git")
                .count(),
            1,
            "{through_git}"
        );
        assert_eq!(in_process["checkout"], through_git["checkout"], "{}", start.display());
        assert_eq!(in_process["place"], through_git["place"], "{}", start.display());
        assert_eq!(in_process_refused, through_git_refused, "{}", start.display());
        // A checkout gone from disk is one git lists, and the refusal leaves it out either way.
        assert!(!in_process_refused.contains("gone"), "{in_process_refused}");
    }
}

#[test]
fn the_entry_points_tool_answers_with_no_git_on_the_path() {
    let project = Project::new("serve-no-git");
    let empty = project.home.join("empty-path");

    fs::create_dir_all(&empty).expect("the folder can be made");
    project
        .write("package.json", r#"{ "name": "web", "main": "src/main.ts" }"#)
        .write("src/main.ts", "")
        .commit();

    let answer = |change: &dyn Fn(&mut Command)| {
        let mut session = Session::shaken(Session::changed(&project, None, change));
        let document = session.document("entry_points", &json!({}));
        let (status, error) = session.end();

        assert_eq!(status.code(), Some(0), "{error}");

        document
    };

    assert_eq!(
        answer(&|binary| {
            binary.env("PATH", &empty);
        }),
        answer(&|_| {})
    );
}

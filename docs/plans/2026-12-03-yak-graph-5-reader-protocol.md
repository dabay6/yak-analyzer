# yak-graph 5: the reader protocol and the runner: implementation plan

**Goal:** the analyzer can read every project of a store: it lists each project's files through git, gives
each reader the files whose extensions it takes, starts each reader program the hand-off file names at
most once and speaks the reader protocol with it, and gives back each project's facts with the files it
could not read, why, and the fix.

**Architecture:** three modules under `src/readers/`, beside the interface and the built-in reader of plan 4.
`protocol` states the reader protocol, version 1: the analyzer's three messages, and the reader's messages
read into `facts::Facts`; `tests/reader/protocol.schema.json` states the same messages as a JSON Schema
(PROTO-6). `external` is a reader program behind the `Reader` trait: it starts the program with the entry's
command, with no shell, in the folder that holds the hand-off file, follows its standard output and
standard error on threads of their own, waits on each answer with the spec's limits, and puts each failure
in the analyzer's words with the fix. `run` reads a store: it lists every project's files through git,
splits them among the built-in reader and the entries by extension, reads the projects in the order of
their ids, shuts each reader down after the last project it takes, and gives each project's facts, its
skips and the kinds of link end its unread files would have supplied, which `linking::Project::unread`
takes (LINK-6). The `Reader` trait gains `finish`, a no-op for the built-in reader. `git::usable` stops the
run when git cannot be started. Nothing calls the runner yet: the last plan's commands do. This is plan 5 of
7, its own pull request stacked on plan 4's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** READ-2, READ-4, READ-6, PROTO-1 to PROTO-6, SKIP-1, SKIP-2, SKIP-3, FACT-5, FRESH-1

## Global constraints

- An external reader is a separate program that speaks the reader protocol on its standard input and
  output (READ-2). The analyzer lists each project's files through git and gives each reader the files
  whose extensions it takes, comparing extensions without regard to letter case; a file no reader takes is
  not in the graph; a reader reads only the files it is given, from the project's root (READ-4).
- The analyzer starts the readers the hand-off file names and no other program besides git, each with the
  command the file gives, with no shell, in the folder that holds the hand-off file, with the environment
  the analyzer was started with (READ-6).
- One reader process may read many projects, one after another; in this slice each reader is started at
  most once per run (PROTO-1).
- Each message is one JSON object on one line, UTF-8. The reader's standard error is kept as it comes, its
  last 20 lines only, and shown only when the reader fails; the facts of a `read` that fails or times out
  are discarded whole (PROTO-2).
- The analyzer's `hello` gives the protocol version; the reader's gives the versions it speaks, its name
  and version, and the extensions it reads. A reader that speaks none of the analyzer's versions, whose
  name or version differs from the hand-off file's, or that does not read every extension the file gives
  it, is a failed reader. Protocol version 1 is this spec's (PROTO-3).
- A `read` gives a project's root and the paths of its files the reader takes, relative to the root; the
  reader answers with its facts and then `done`, or `failed` with one line (PROTO-4). `shutdown` ends the
  session, sent once the reader has read every project it takes (PROTO-5). The protocol is written as a
  JSON Schema in `tests/reader/` (PROTO-6).
- A project whose files need a reader that cannot run is read without those files and named, with the
  language, why and the fix: skipped in part, or skipped whole when none of its files could be read
  (SKIP-1). When the hand-off file says why a reader cannot start, its reason and fix pass through as text
  (SKIP-2).
- A reader that fails gives the analyzer's own reason: the command was not found, naming the program and
  the runtime the entry states; the reader exited, timed out or broke the protocol, with its last lines of
  standard error, up to 20; or it answered `failed`, with its line. The fix for a command not found and for
  a reader that exits before its `hello` is to install the runtime, then run the update command; for every
  other failure, the update command, and to report the failure if it fails again. A reader that exits,
  times out or breaks the protocol is not started again: the project it was reading and every project it
  had still to read are skipped in part; `failed` skips only its project. Projects are read in the order of
  their ids by UTF-8 bytes. Limits: 30 seconds for the `hello`, 300 for the answer to one `read`, 10 after
  `shutdown` before the reader is ended, which is not a failure (SKIP-3).
- A project root that is not in a git work tree, or where git fails, skips the project whole; git that
  cannot be started stops the run (FACT-5, items 6, 7 and 7a).
- Every question reads every project afresh; nothing is kept between runs and no process stays running
  (FRESH-1).

## The decisions this plan makes

1. **The messages.** Each has a `type`. The analyzer writes `hello` (`protocol`: 1), `read` (`root`, an
   absolute path; `files`, sorted) and `shutdown`. The reader writes `hello` (`protocols`, `name`, `version`,
   `extensions`), then for each `read` a `file` message per file read, `unparsed` for each file it could
   not read, `published` and `dependency` for each package fact, and `done`, or else `failed` with a
   `reason`. Facts go one file to a line, so no line has to hold a whole project.
2. **The facts' JSON mirrors `src/facts.rs`,** with the same field names. A string's value
   is text for a constant, a list of text and `null` holes for a template, and `null` for a value known
   only at run time; a position is a whole number or an argument's name; a site is an object with one of
   `argument`, `attribute`, `assigned` and `declared`; an ecosystem is `npm` or `nuget`.
3. **The analyzer reads leniently, and the schema is strict.** The analyzer ignores a field it does not
   know and reads a list left out as empty, so a later reader can say more; the schema allows no field it
   does not name, so the readers' own tests (TEST-6, plan 6) catch a misspelt one. A field the analyzer
   needs that is missing or of the wrong form breaks the protocol, with a line naming it, as "in a `file`
   message, in `references[0]`, in `to`, `name` must be text that is not empty".
   **Owner, please look.**
4. **The schema is checked in the unit tests,** against every message the analyzer writes and every
   example the tests read, with the `jsonschema` development dependency, since a binary crate gives an
   integration test no code of its own to call.
5. **A reader is started when the first project with files of its extensions is read,** and is shut down
   right after the last such project, which the runner works out from every project's file list before it
   reads any. A reader that no project needs is never started. `Reader` gains `finish`, which does nothing
   for the built-in reader.
6. **The failures' lines** each begin "the reader `<name>`", then: "cannot be started: its program
   `<program>` was not found, and it comes with the <runtime>"; "exited before it said hello"; "exited while
   it read the project `<id>`"; "said no hello within 30 seconds"; "did not finish reading the project
   `<id>` within 300 seconds"; "broke the reader protocol: <what>"; "cannot be used: <how its hello
   differs>"; or "could not read the project `<id>`: <its line>". An exit adds "(exit code <n>)" where there
   is one; the last lines of standard error follow as ", and its last lines on standard error were: <a> |
   <b>"; the fix comes after the last "; ", as every stop's does. A program that cannot be started for
   another reason than not being found is fixed by the update command. A `hello` that does not match its
   entry ends the reader, as a broken protocol does.
7. **A reader that gives facts of a file it was not given breaks the protocol** (READ-4), so a reader can
   never put facts in another reader's files.
8. **The `hello`'s extensions are compared in lower case,** as the hand-off file keeps them; a reader may
   read more extensions than its entry gives it.
9. **The limits are `external::Limits`,** `Limits::STANDARD` holding the spec's numbers. The `hello`'s 30
   seconds run from when the analyzer sends its own; a `read`'s 300 cover its whole answer, every message
   up to `done`. The tests give a shorter `hello` limit to one reader that never answers.
10. **The runner lists every project before it reads any.** A project whose files git cannot list (its root
    not a folder, not in a git work tree, git failing on it, or LIST-11's spelling) is skipped whole with the
    stop's line; `git::usable` stops the run first when git cannot be started or is too old, which a
    project-by-project listing cannot tell apart from a project git fails on. The listing's notices are
    dropped: no answer has a place for them until the last plan's.
11. **Which files a reader entry takes:** a file the existing reading has no kind for (`files::Kind::Other`),
    not the root's `pnpm-workspace.yaml`, not declared data, whose name, in lower case, ends with one of the
    entry's extensions, the longest such extension deciding between entries. The built-in reader is given
    the whole list and takes what the existing reading takes, by its letter case, so `App.TS` is no
    reader's file.
12. **A skip is `Skip::Whole(line)` or `Skip::Part { reader, line }`,** the built-in reader's named `TypeScript
    and JavaScript` and an entry's by its name. A project's `unread` gains the supplies of each reader whose
    files were skipped: `route`, `call` and `package` for the built-in reader (LINK-6), the entry's own for
    an entry; a project skipped whole gains every reader's. An entry the hand-off file says cannot start
    skips only the projects with files of its extensions, with its reason, and its fix after `; `.
13. **A project's facts are every reader's, the built-in reader's first,** then the entries' in the hand-off
    file's order, each reader's in the order it sent them.
14. **Not here:** each project's folder, commit and changes not committed (IMP-5), the `impact` and `links`
    commands, `interface` listing the protocol versions (VERS-1), and the README and CONTRIBUTING changes
    (AMD-1, AMD-2) are the last plan's; the C# and SQL readers, their tests against the schema and the
    reader that exits or answers `failed` in TEST-2 are plan 6's and 7's.
15. **The tasks are applied whole,** as in plans 2 to 4: the plan format's test globs do not match
    `src/**/tests.rs`. The new modules sit under `readers`, which is already marked as not used outside its
    tests until the last plan; `git::usable` carries the same mark.

## Review focus

- **A reader that writes without end.** Standard error keeps only its last 20 lines; a line on standard
  output with no line break is held whole until it ends, which a reader could make large. Read in review.
- **A reader that closes its output and keeps running,** or a process it started that holds its standard
  error open: `Session::end` waits up to the `shutdown` limit and then ends the reader, and the last lines
  of standard error are waited for one second at most. No test starts such a program.
- **A command that names a `.cmd` or `.bat` file on Windows,** which Rust runs through `cmd.exe`: READ-6 says
  the engine writes the runtime's host and the reader's file, never a launcher script, and the analyzer does
  not check it.
- **The test of a real program that exits** relies on git exiting with 129 on an option it does not know,
  as it has since its first releases (`shows_what_a_program_that_exits_before_its_hello_wrote_on_standard_error`).
- **A file declared data among an entry's files** is left out by `marks::apply`, as the built-in reader leaves
  out its own; no test writes declarations, and the call is read in review.

### Task 1: The reader protocol's messages

**Implements:** PROTO-2, PROTO-3, PROTO-4, PROTO-6

**Test:** `cargo test --release --locked --bins -- readers::protocol::`

**Files:**
- Create: `tests/reader/protocol.schema.json`, `src/readers/protocol.rs`, `src/readers/protocol/tests.rs`
- Modify: `src/readers.rs`

**Interfaces:**
- Consumes: `facts::{Facts, File, Declaration, Reference, Target, Argument, Receiver, Given, StringUse, Site,
  Value, Piece, Relation, Published, Dependency, Unparsed, Ecosystem, SymbolKind}`; `hand_off::rules::Position`.
- Produces: `readers::protocol::{VERSION, Message, Hello, hello, read, shutdown, message}`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/readers/protocol/tests.rs
//! The reader protocol's messages, as the analyzer writes them and reads them, each checked against the
//! protocol's schema (yak-graph spec PROTO-2 to PROTO-6).

use std::path::Path;

use serde_json::{Value as Json, json};

use super::{Hello, Message, hello, message, read, shutdown};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Piece, Published, Receiver, Reference, Relation, Site,
    StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

/// The protocol's schema, which the readers' own tests check what they print against.
const SCHEMA: &str = include_str!("../../../tests/reader/protocol.schema.json");

/// Whether a message is valid against the protocol's schema.
fn valid(line: &str) -> bool {
    let schema: Json = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let instance: Json = serde_json::from_str(line).expect("the message is JSON");

    jsonschema::validator_for(&schema)
        .expect("the schema is a schema")
        .is_valid(&instance)
}

/// A target named as written and nothing more.
fn named(name: &str) -> Target {
    Target {
        name: name.to_owned(),
        full: None,
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

#[test]
fn writes_the_analyzers_messages_each_on_one_line_as_the_schema_states_them() {
    let root = Path::new("/work/api");
    let written = [hello(), read(root, &["src/Items.cs", "src/Get.cs"]), shutdown()];
    // The order of an object's fields is not part of the protocol, so the messages are compared as JSON.
    let parsed: Vec<Json> = written
        .iter()
        .map(|line| serde_json::from_str(line).expect("the message is JSON"))
        .collect();

    assert_eq!(
        parsed,
        [
            json!({ "type": "hello", "protocol": 1 }),
            json!({ "type": "read", "root": "/work/api", "files": ["src/Items.cs", "src/Get.cs"] }),
            json!({ "type": "shutdown" }),
        ]
    );

    for line in &written {
        assert!(!line.contains('\n') && valid(line), "{line}");
    }
}

/// The string uses of the file `reads_a_files_facts_of_every_kind` reads, one of each site.
fn strings_of_items() -> Vec<StringUse> {
    vec![
        StringUse {
            within: Some("Api.Items".to_owned()),
            value: Value::Template(vec![Piece::Literal("items/".to_owned()), Piece::Hole]),
            site: Site::Argument(Argument {
                call: named("MapGet"),
                position: Position::Index(0),
                receiver: Some(Box::new(Receiver {
                    call: named("MapGroup"),
                    strings: vec![Given {
                        position: Position::Index(0),
                        value: Value::Constant("/v1".to_owned()),
                    }],
                    outer: None,
                })),
            }),
            line: 4,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
            value: Value::Constant("items".to_owned()),
            site: Site::Attribute {
                name: named("Route"),
                position: Position::Index(0),
            },
            line: 2,
        },
        StringUse {
            within: Some("Api.Items.Get".to_owned()),
            value: Value::Unknown,
            site: Site::Assigned("CommandText".to_owned()),
            line: 7,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
            value: Value::Constant("x".to_owned()),
            site: Site::Declared("Name".to_owned()),
            line: 8,
        },
    ]
}

#[test]
fn reads_a_files_facts_of_every_kind() {
    let line = concat!(
        r#"{"type":"file","path":"src/Items.cs","#,
        r#""declarations":[{"kind":"type","name":"Items","namespace":"Api","line":3},"#,
        r#"{"kind":"member","name":"Get","within":"Api.Items","arity":1,"line":5}],"#,
        r#""references":[{"within":"Api.Items.Get","to":{"name":"GetItem","full":"Api.GetItem"},"#,
        r#""call":{"call":{"name":"Send"},"position":0},"line":6}],"#,
        r#""strings":[{"within":"Api.Items","value":["items/",null],"#,
        r#""site":{"argument":{"call":{"name":"MapGet"},"position":0,"#,
        r#""receiver":{"call":{"name":"MapGroup"},"strings":[{"position":0,"value":"/v1"}]}}},"line":4},"#,
        r#"{"within":"Api.Items","value":"items","site":{"attribute":{"name":{"name":"Route"},"position":0}},"line":2},"#,
        r#"{"within":"Api.Items.Get","value":null,"site":{"assigned":"CommandText"},"line":7},"#,
        r#"{"within":"Api.Items","value":"x","site":{"declared":"Name"},"line":8}],"#,
        r#""relations":[{"from":"Api.Items","to":{"name":"IHandler","namespaces":["Api"],"arity":1},"#,
        r#""arguments":[{"name":"GetItem"}]}]}"#
    );

    assert!(valid(line));
    assert_eq!(
        message(line),
        Ok(Message::File(File {
            path: "src/Items.cs".to_owned(),
            declarations: vec![
                Declaration {
                    kind: SymbolKind::Type,
                    name: "Items".to_owned(),
                    namespace: Some("Api".to_owned()),
                    within: None,
                    arity: 0,
                    line: 3,
                },
                Declaration {
                    kind: SymbolKind::Member,
                    name: "Get".to_owned(),
                    namespace: None,
                    within: Some("Api.Items".to_owned()),
                    arity: 1,
                    line: 5,
                },
            ],
            references: vec![Reference {
                within: Some("Api.Items.Get".to_owned()),
                to: Target {
                    full: Some("Api.GetItem".to_owned()),
                    ..named("GetItem")
                },
                call: Some(Argument {
                    call: named("Send"),
                    position: Position::Index(0),
                    receiver: None,
                }),
                line: 6,
            }],
            strings: strings_of_items(),
            relations: vec![Relation {
                from: "Api.Items".to_owned(),
                to: Target {
                    namespaces: vec!["Api".to_owned()],
                    arity: 1,
                    ..named("IHandler")
                },
                arguments: vec![named("GetItem")],
            }],
        }))
    );
}

#[test]
fn reads_the_readers_other_messages() {
    let lines = [
        r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"]}"#,
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
        r#"{"type":"done"}"#,
        r#"{"type":"failed","reason":"the project file cannot be read"}"#,
    ];

    for line in lines {
        assert!(valid(line), "{line}");
    }

    assert_eq!(
        lines.map(message),
        [
            Ok(Message::Hello(Hello {
                protocols: vec![1],
                name: "csharp".to_owned(),
                version: "1.0.0".to_owned(),
                extensions: vec![".cs".to_owned()],
            })),
            Ok(Message::Unparsed(Unparsed {
                path: "src/Broken.cs".to_owned(),
                reason: "line 3: ; expected".to_owned(),
            })),
            Ok(Message::Published(Published {
                ecosystem: Ecosystem::NuGet,
                name: "Acme.Api".to_owned(),
                version: Some("2.1.0".to_owned()),
                file: "Api.csproj".to_owned(),
                line: 4,
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
                name: "left-pad".to_owned(),
                range: None,
                file: "package.json".to_owned(),
                line: 9,
            })),
            Ok(Message::Done),
            Ok(Message::Failed("the project file cannot be read".to_owned())),
        ]
    );
}

#[test]
fn ignores_a_field_it_does_not_know_and_reads_a_list_left_out_as_empty() {
    assert_eq!(
        message(r#"{"type":"file","path":"src/A.cs","later":true}"#),
        Ok(Message::File(File {
            path: "src/A.cs".to_owned(),
            ..File::default()
        }))
    );
}

#[test]
fn names_the_field_a_line_that_breaks_the_protocol_gets_wrong() {
    let broken = [
        "hello",
        "[1]",
        r#"{"name":"csharp"}"#,
        r#"{"type":"goodbye"}"#,
        r#"{"type":"hello","protocols":[],"name":"csharp","version":"1.0.0","extensions":[]}"#,
        r#"{"type":"file","path":"src/A.cs","declarations":[{"kind":"class","name":"A","line":1}]}"#,
        r#"{"type":"file","path":"src/A.cs","references":[{"to":{"name":""},"line":1}]}"#,
        r#"{"type":"file","path":"src/A.cs","strings":[{"value":7,"site":{"declared":"A"},"line":1}]}"#,
        r#"{"type":"file","path":"src/A.cs","strings":[{"value":"a","site":{"declared":"A","assigned":"B"},"line":1}]}"#,
        r#"{"type":"published","ecosystem":"pypi","name":"a","file":"a","line":1}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"a","file":"package.json","line":0}"#,
    ];

    assert_eq!(
        broken.map(message),
        [
            Err("a line is not JSON (expected value at line 1 column 1)".to_owned()),
            Err("a line is not one JSON object".to_owned()),
            Err("a message has no `type`".to_owned()),
            Err("`goodbye` is not a message of protocol version 1".to_owned()),
            Err("in a `hello` message, `protocols` must be a list of at least one whole number".to_owned()),
            Err(
                "in a `file` message, in `declarations[0]`, `kind` must be `type`, `member`, `procedure`, `object` \
                 or `export`"
                    .to_owned()
            ),
            Err("in a `file` message, in `references[0]`, in `to`, `name` must be text that is not empty".to_owned()),
            Err(
                "in a `file` message, in `strings[0]`, `value` must be text, a list of text and `null` holes, or \
                 `null`"
                    .to_owned()
            ),
            Err(
                "in a `file` message, in `strings[0]`, in `site`, a site must have one of `argument`, `attribute`, \
                 `assigned` and `declared`"
                    .to_owned()
            ),
            Err("in a `published` message, `ecosystem` must be `npm` or `nuget`".to_owned()),
            Err("in a `dependency` message, `line` must be a whole number from 1".to_owned()),
        ]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- readers::protocol::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 15).

- [ ] **Step 3: Write the code**

```json path=tests/reader/protocol.schema.json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "yak-analyzer reader protocol, version 1",
  "description": "One message of the reader protocol: one JSON object on one line, UTF-8, on a reader's standard input (from the analyzer: `hello`, `read`, `shutdown`) or its standard output (from the reader: `hello`, then for each `read` its facts and `done`, or `failed`). The reader's standard error is free text. The analyzer ignores a field it does not know; this schema, which the readers' own tests check what they print against, does not allow one.",
  "oneOf": [
    { "$ref": "#/$defs/analyzerHello" },
    { "$ref": "#/$defs/read" },
    { "$ref": "#/$defs/shutdown" },
    { "$ref": "#/$defs/readerHello" },
    { "$ref": "#/$defs/file" },
    { "$ref": "#/$defs/unparsed" },
    { "$ref": "#/$defs/published" },
    { "$ref": "#/$defs/dependency" },
    { "$ref": "#/$defs/done" },
    { "$ref": "#/$defs/failed" }
  ],
  "$defs": {
    "text": {
      "type": "string",
      "minLength": 1
    },
    "optionalText": {
      "type": ["string", "null"]
    },
    "line": {
      "type": "integer",
      "minimum": 1,
      "maximum": 4294967295,
      "description": "A line, from 1."
    },
    "count": {
      "type": "integer",
      "minimum": 0,
      "maximum": 4294967295
    },
    "analyzerHello": {
      "type": "object",
      "description": "From the analyzer, first: the protocol version it speaks.",
      "properties": {
        "type": { "const": "hello" },
        "protocol": { "type": "integer", "minimum": 1 }
      },
      "required": ["type", "protocol"],
      "additionalProperties": false
    },
    "read": {
      "type": "object",
      "description": "From the analyzer: read these files of one project, each by its path from the project's root with `/` between folders. The reader answers with the files' facts, then `done`, or with `failed`.",
      "properties": {
        "type": { "const": "read" },
        "root": { "$ref": "#/$defs/text", "description": "The project's root, an absolute path." },
        "files": { "type": "array", "items": { "$ref": "#/$defs/text" } }
      },
      "required": ["type", "root", "files"],
      "additionalProperties": false
    },
    "shutdown": {
      "type": "object",
      "description": "From the analyzer, last: the reader exits.",
      "properties": {
        "type": { "const": "shutdown" }
      },
      "required": ["type"],
      "additionalProperties": false
    },
    "readerHello": {
      "type": "object",
      "description": "From the reader, first: the protocol versions it speaks, its name and version, and the extensions it reads.",
      "properties": {
        "type": { "const": "hello" },
        "protocols": { "type": "array", "minItems": 1, "items": { "type": "integer", "minimum": 1 } },
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/text" },
        "extensions": { "type": "array", "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" } }
      },
      "required": ["type", "protocols", "name", "version", "extensions"],
      "additionalProperties": false
    },
    "file": {
      "type": "object",
      "description": "The facts of one file the reader was given and read. A list left out is empty.",
      "properties": {
        "type": { "const": "file" },
        "path": { "$ref": "#/$defs/text" },
        "declarations": { "type": "array", "items": { "$ref": "#/$defs/declaration" } },
        "references": { "type": "array", "items": { "$ref": "#/$defs/reference" } },
        "strings": { "type": "array", "items": { "$ref": "#/$defs/stringUse" } },
        "relations": { "type": "array", "items": { "$ref": "#/$defs/relation" } }
      },
      "required": ["type", "path"],
      "additionalProperties": false
    },
    "unparsed": {
      "type": "object",
      "description": "A file the reader was given and could not read, with why.",
      "properties": {
        "type": { "const": "unparsed" },
        "path": { "$ref": "#/$defs/text" },
        "reason": { "$ref": "#/$defs/text" }
      },
      "required": ["type", "path", "reason"],
      "additionalProperties": false
    },
    "published": {
      "type": "object",
      "description": "A package the project publishes.",
      "properties": {
        "type": { "const": "published" },
        "ecosystem": { "$ref": "#/$defs/ecosystem" },
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/optionalText" },
        "file": { "$ref": "#/$defs/text" },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
    },
    "dependency": {
      "type": "object",
      "description": "A package the project depends on.",
      "properties": {
        "type": { "const": "dependency" },
        "ecosystem": { "$ref": "#/$defs/ecosystem" },
        "name": { "$ref": "#/$defs/text" },
        "range": { "$ref": "#/$defs/optionalText" },
        "file": { "$ref": "#/$defs/text" },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
    },
    "done": {
      "type": "object",
      "description": "The end of a `read`'s facts.",
      "properties": {
        "type": { "const": "done" }
      },
      "required": ["type"],
      "additionalProperties": false
    },
    "failed": {
      "type": "object",
      "description": "The reader could not read the project, with one line saying why.",
      "properties": {
        "type": { "const": "failed" },
        "reason": { "$ref": "#/$defs/text" }
      },
      "required": ["type", "reason"],
      "additionalProperties": false
    },
    "ecosystem": {
      "enum": ["npm", "nuget"]
    },
    "declaration": {
      "type": "object",
      "description": "A symbol the file declares.",
      "properties": {
        "kind": { "enum": ["type", "member", "procedure", "object", "export"] },
        "name": { "$ref": "#/$defs/text" },
        "namespace": { "$ref": "#/$defs/optionalText", "description": "For a symbol declared in no other, its namespace or, in SQL, its schema." },
        "within": { "$ref": "#/$defs/optionalText", "description": "The full name of the symbol it is declared in." },
        "arity": { "$ref": "#/$defs/count", "description": "How many type parameters it takes; 0 when left out." },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["kind", "name", "line"],
      "additionalProperties": false
    },
    "target": {
      "type": "object",
      "description": "A symbol as a use names it, resolved where the reader could resolve it.",
      "properties": {
        "name": { "$ref": "#/$defs/text", "description": "The name as the code writes it." },
        "full": { "$ref": "#/$defs/optionalText", "description": "Its full name, when resolved." },
        "namespaces": { "type": "array", "items": { "$ref": "#/$defs/text" }, "description": "When not resolved, the namespaces its file brings in." },
        "arity": { "$ref": "#/$defs/count" },
        "package": { "$ref": "#/$defs/optionalText", "description": "The package that holds it, when it is nothing in the project." }
      },
      "required": ["name"],
      "additionalProperties": false
    },
    "position": {
      "oneOf": [
        { "type": "integer", "minimum": 0, "maximum": 4294967295 },
        { "$ref": "#/$defs/text" }
      ],
      "description": "An argument's position, from 0, or its name."
    },
    "value": {
      "oneOf": [
        { "type": "string" },
        { "type": "null" },
        { "type": "array", "items": { "type": ["string", "null"] } }
      ],
      "description": "A string's value: text for a constant; a list of text and `null` holes for a template; `null` for a value known only at run time."
    },
    "argument": {
      "type": "object",
      "description": "The call a string or a reference is an argument of.",
      "properties": {
        "call": { "$ref": "#/$defs/target" },
        "position": { "$ref": "#/$defs/position" },
        "receiver": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] }
      },
      "required": ["call", "position"],
      "additionalProperties": false
    },
    "receiver": {
      "type": "object",
      "description": "The call whose result a call is made on, with its string arguments and its own receiver.",
      "properties": {
        "call": { "$ref": "#/$defs/target" },
        "strings": { "type": "array", "items": { "$ref": "#/$defs/given" } },
        "outer": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] }
      },
      "required": ["call"],
      "additionalProperties": false
    },
    "given": {
      "type": "object",
      "properties": {
        "position": { "$ref": "#/$defs/position" },
        "value": { "$ref": "#/$defs/value" }
      },
      "required": ["position", "value"],
      "additionalProperties": false
    },
    "reference": {
      "type": "object",
      "description": "A use of a symbol.",
      "properties": {
        "within": { "$ref": "#/$defs/optionalText", "description": "The full name of the symbol the use is in; `null` or left out outside every symbol." },
        "to": { "$ref": "#/$defs/target" },
        "call": { "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }] },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["to", "line"],
      "additionalProperties": false
    },
    "stringUse": {
      "type": "object",
      "description": "A string constant the code uses, and where.",
      "properties": {
        "within": { "$ref": "#/$defs/optionalText" },
        "value": { "$ref": "#/$defs/value" },
        "site": { "$ref": "#/$defs/site" },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["value", "site", "line"],
      "additionalProperties": false
    },
    "site": {
      "description": "How a string is used: as a call's argument, as an attribute's argument, as the value assigned to a member, or as a declared value.",
      "oneOf": [
        {
          "type": "object",
          "properties": { "argument": { "$ref": "#/$defs/argument" } },
          "required": ["argument"],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": {
            "attribute": {
              "type": "object",
              "properties": {
                "name": { "$ref": "#/$defs/target" },
                "position": { "$ref": "#/$defs/position" }
              },
              "required": ["name", "position"],
              "additionalProperties": false
            }
          },
          "required": ["attribute"],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": { "assigned": { "$ref": "#/$defs/text" } },
          "required": ["assigned"],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": { "declared": { "$ref": "#/$defs/text" } },
          "required": ["declared"],
          "additionalProperties": false
        }
      ]
    },
    "relation": {
      "type": "object",
      "description": "A type's relation to a type it implements or extends, or a member's to the member it implements or overrides.",
      "properties": {
        "from": { "$ref": "#/$defs/text" },
        "to": { "$ref": "#/$defs/target" },
        "arguments": { "type": "array", "items": { "$ref": "#/$defs/target" } }
      },
      "required": ["from", "to"],
      "additionalProperties": false
    }
  }
}
```

```rust edit path=src/readers.rs
<<<<<<< find
pub mod built_in;
=======
pub mod built_in;
pub mod protocol;
>>>>>>> replace
```

```rust path=src/readers/protocol.rs
//! The reader protocol, version 1: the messages the analyzer writes to a reader program and those it reads
//! back, each one JSON object on one line, and the facts a reader's messages carry (yak-graph spec PROTO-2
//! to PROTO-6). `tests/reader/protocol.schema.json` states the same messages as a JSON Schema.
//!
//! A field the analyzer does not know is ignored, and a list left out is empty, so a reader may say more
//! than this version asks for; a field this version asks for that is missing or of the wrong form breaks
//! the protocol, with a line naming the field.

#[cfg(test)]
mod tests;

use std::path::Path;

use serde_json::{Map, Value as Json, json};

use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Piece, Published, Receiver, Reference, Relation, Site,
    StringUse, SymbolKind, Target, Unparsed, Value,
};
use crate::hand_off::rules::Position;

/// The protocol version the analyzer speaks (yak-graph spec PROTO-3).
pub const VERSION: u64 = 1;

/// A message from a reader.
#[derive(Debug, PartialEq)]
pub enum Message {
    /// The reader's `hello`, which opens the session.
    Hello(Hello),
    /// The facts of one file it was given.
    File(File),
    /// A file it was given and could not read (yak-graph spec FACT-5).
    Unparsed(Unparsed),
    /// A package the project publishes (yak-graph spec FACT-6).
    Published(Published),
    /// A package the project depends on (yak-graph spec FACT-6).
    Dependency(Dependency),
    /// The end of the facts of a `read`.
    Done,
    /// The reader could not read the project, with its one line saying why.
    Failed(String),
}

/// What a reader says of itself in its `hello` (yak-graph spec PROTO-3).
#[derive(Debug, PartialEq)]
pub struct Hello {
    /// The protocol versions it speaks.
    pub protocols: Vec<u64>,
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The extensions it reads, as it writes them.
    pub extensions: Vec<String>,
}

/// The analyzer's `hello`, which gives the protocol version it speaks.
pub fn hello() -> String {
    json!({ "type": "hello", "protocol": VERSION }).to_string()
}

/// A `read` request: the project's root, and the paths from it of the files the reader takes.
pub fn read(root: &Path, files: &[&str]) -> String {
    json!({ "type": "read", "root": root.display().to_string(), "files": files }).to_string()
}

/// The `shutdown` request, which ends the session.
pub fn shutdown() -> String {
    json!({ "type": "shutdown" }).to_string()
}

/// Reads one line a reader wrote, or says how it breaks the protocol.
pub fn message(line: &str) -> Result<Message, String> {
    let parsed: Json = serde_json::from_str(line).map_err(|error| format!("a line is not JSON ({error})"))?;
    let fields = parsed
        .as_object()
        .ok_or_else(|| "a line is not one JSON object".to_owned())?;
    let kind = fields
        .get("type")
        .and_then(Json::as_str)
        .ok_or_else(|| "a message has no `type`".to_owned())?;
    let within = |problem: String| format!("in a `{kind}` message, {problem}");

    match kind {
        "hello" => reader_hello(fields).map(Message::Hello).map_err(within),
        "file" => file(fields).map(Message::File).map_err(within),
        "unparsed" => unparsed(fields).map(Message::Unparsed).map_err(within),
        "published" => published(fields).map(Message::Published).map_err(within),
        "dependency" => dependency(fields).map(Message::Dependency).map_err(within),
        "done" => Ok(Message::Done),
        "failed" => text(fields, "reason").map(Message::Failed).map_err(within),
        other => Err(format!("`{other}` is not a message of protocol version {VERSION}")),
    }
}

/// A reader's `hello`.
fn reader_hello(fields: &Map<String, Json>) -> Result<Hello, String> {
    let protocols = list(fields, "protocols")?
        .iter()
        .map(Json::as_u64)
        .collect::<Option<Vec<u64>>>()
        .filter(|protocols| !protocols.is_empty())
        .ok_or_else(|| "`protocols` must be a list of at least one whole number".to_owned())?;

    Ok(Hello {
        protocols,
        name: text(fields, "name")?,
        version: text(fields, "version")?,
        extensions: texts(fields, "extensions")?,
    })
}

/// The facts of one file.
fn file(fields: &Map<String, Json>) -> Result<File, String> {
    Ok(File {
        path: text(fields, "path")?,
        declarations: each(fields, "declarations", declaration)?,
        references: each(fields, "references", reference)?,
        strings: each(fields, "strings", string_use)?,
        relations: each(fields, "relations", relation)?,
    })
}

/// A file the reader could not read.
fn unparsed(fields: &Map<String, Json>) -> Result<Unparsed, String> {
    Ok(Unparsed {
        path: text(fields, "path")?,
        reason: text(fields, "reason")?,
    })
}

/// A package the project publishes.
fn published(fields: &Map<String, Json>) -> Result<Published, String> {
    Ok(Published {
        ecosystem: ecosystem(fields)?,
        name: text(fields, "name")?,
        version: optional_text(fields, "version")?,
        file: text(fields, "file")?,
        line: line(fields)?,
    })
}

/// A package the project depends on.
fn dependency(fields: &Map<String, Json>) -> Result<Dependency, String> {
    Ok(Dependency {
        ecosystem: ecosystem(fields)?,
        name: text(fields, "name")?,
        range: optional_text(fields, "range")?,
        file: text(fields, "file")?,
        line: line(fields)?,
    })
}

/// A symbol a file declares.
fn declaration(fields: &Map<String, Json>) -> Result<Declaration, String> {
    let kind = match fields.get("kind").and_then(Json::as_str) {
        Some("type") => SymbolKind::Type,
        Some("member") => SymbolKind::Member,
        Some("procedure") => SymbolKind::Procedure,
        Some("object") => SymbolKind::Object,
        Some("export") => SymbolKind::Export,
        _ => return Err("`kind` must be `type`, `member`, `procedure`, `object` or `export`".to_owned()),
    };

    Ok(Declaration {
        kind,
        name: text(fields, "name")?,
        namespace: optional_text(fields, "namespace")?,
        within: optional_text(fields, "within")?,
        arity: count(fields, "arity")?,
        line: line(fields)?,
    })
}

/// A use of a symbol.
fn reference(fields: &Map<String, Json>) -> Result<Reference, String> {
    Ok(Reference {
        within: optional_text(fields, "within")?,
        to: nested(fields, "to", target)?,
        call: optional(fields, "call", argument)?,
        line: line(fields)?,
    })
}

/// A symbol as a use names it.
fn target(fields: &Map<String, Json>) -> Result<Target, String> {
    Ok(Target {
        name: text(fields, "name")?,
        full: optional_text(fields, "full")?,
        namespaces: texts(fields, "namespaces")?,
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
    })
}

/// The call a string or a reference is an argument of.
fn argument(fields: &Map<String, Json>) -> Result<Argument, String> {
    Ok(Argument {
        call: nested(fields, "call", target)?,
        position: position(fields)?,
        receiver: optional(fields, "receiver", receiver)?.map(Box::new),
    })
}

/// A call whose result another call is made on.
fn receiver(fields: &Map<String, Json>) -> Result<Receiver, String> {
    Ok(Receiver {
        call: nested(fields, "call", target)?,
        strings: each(fields, "strings", given)?,
        outer: optional(fields, "outer", receiver)?.map(Box::new),
    })
}

/// A string argument of a receiver's call.
fn given(fields: &Map<String, Json>) -> Result<Given, String> {
    Ok(Given {
        position: position(fields)?,
        value: value(fields)?,
    })
}

/// A string constant the code uses, and where.
fn string_use(fields: &Map<String, Json>) -> Result<StringUse, String> {
    Ok(StringUse {
        within: optional_text(fields, "within")?,
        value: value(fields)?,
        site: nested(fields, "site", site)?,
        line: line(fields)?,
    })
}

/// How a string is used: the one field of `argument`, `attribute`, `assigned` and `declared` its site has.
fn site(fields: &Map<String, Json>) -> Result<Site, String> {
    let mut kinds = fields
        .keys()
        .filter(|key| matches!(key.as_str(), "argument" | "attribute" | "assigned" | "declared"));
    let (Some(kind), None) = (kinds.next(), kinds.next()) else {
        return Err("a site must have one of `argument`, `attribute`, `assigned` and `declared`".to_owned());
    };

    match kind.as_str() {
        "argument" => nested(fields, "argument", argument).map(Site::Argument),
        "attribute" => nested(fields, "attribute", attribute),
        "assigned" => text(fields, "assigned").map(Site::Assigned),
        _ => text(fields, "declared").map(Site::Declared),
    }
}

/// An attribute's argument.
fn attribute(fields: &Map<String, Json>) -> Result<Site, String> {
    Ok(Site::Attribute {
        name: nested(fields, "name", target)?,
        position: position(fields)?,
    })
}

/// A type's or member's relation to what it implements, extends or overrides.
fn relation(fields: &Map<String, Json>) -> Result<Relation, String> {
    Ok(Relation {
        from: text(fields, "from")?,
        to: nested(fields, "to", target)?,
        arguments: each(fields, "arguments", target)?,
    })
}

/// A package's ecosystem.
fn ecosystem(fields: &Map<String, Json>) -> Result<Ecosystem, String> {
    match fields.get("ecosystem").and_then(Json::as_str) {
        Some("npm") => Ok(Ecosystem::Npm),
        Some("nuget") => Ok(Ecosystem::NuGet),
        _ => Err("`ecosystem` must be `npm` or `nuget`".to_owned()),
    }
}

/// An argument's position: a whole number from 0, or its name.
fn position(fields: &Map<String, Json>) -> Result<Position, String> {
    match fields.get("position") {
        Some(Json::Number(number)) => number
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .map(Position::Index)
            .ok_or_else(|| "`position` must be a whole number from 0, or the argument's name".to_owned()),
        Some(Json::String(name)) if !name.is_empty() => Ok(Position::Name(name.clone())),
        _ => Err("`position` must be a whole number from 0, or the argument's name".to_owned()),
    }
}

/// A string's value: text for a constant, a list of text and `null` holes for a template, `null` for a
/// value known only at run time (yak-graph spec FACT-4).
fn value(fields: &Map<String, Json>) -> Result<Value, String> {
    let wrong = || "`value` must be text, a list of text and `null` holes, or `null`".to_owned();

    match fields.get("value") {
        Some(Json::String(constant)) => Ok(Value::Constant(constant.clone())),
        Some(Json::Null) => Ok(Value::Unknown),
        Some(Json::Array(pieces)) => pieces
            .iter()
            .map(|piece| match piece {
                Json::String(literal) => Some(Piece::Literal(literal.clone())),
                Json::Null => Some(Piece::Hole),
                _ => None,
            })
            .collect::<Option<Vec<Piece>>>()
            .map(Value::Template)
            .ok_or_else(wrong),
        _ => Err(wrong()),
    }
}

/// A field's text, which must not be empty.
fn text(fields: &Map<String, Json>, name: &str) -> Result<String, String> {
    fields
        .get(name)
        .and_then(Json::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("`{name}` must be text that is not empty"))
}

/// A field's text, where it has one: left out or `null`, it has none.
fn optional_text(fields: &Map<String, Json>, name: &str) -> Result<Option<String>, String> {
    match fields.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("`{name}` must be text or `null`")),
    }
}

/// A field's list of text; left out, it is empty.
fn texts(fields: &Map<String, Json>, name: &str) -> Result<Vec<String>, String> {
    list(fields, name)?
        .iter()
        .map(|item| item.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()
        .ok_or_else(|| format!("`{name}` must be a list of text"))
}

/// A field's whole number; left out, it is 0.
fn count(fields: &Map<String, Json>, name: &str) -> Result<u32, String> {
    match fields.get(name) {
        None => Ok(0),
        Some(number) => number
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .ok_or_else(|| format!("`{name}` must be a whole number from 0")),
    }
}

/// The line a fact is on, from 1.
fn line(fields: &Map<String, Json>) -> Result<u32, String> {
    fields
        .get("line")
        .and_then(Json::as_u64)
        .and_then(|line| u32::try_from(line).ok())
        .filter(|line| *line >= 1)
        .ok_or_else(|| "`line` must be a whole number from 1".to_owned())
}

/// A field's list; left out, it is empty.
fn list<'f>(fields: &'f Map<String, Json>, name: &str) -> Result<&'f [Json], String> {
    match fields.get(name) {
        None => Ok(&[]),
        Some(Json::Array(items)) => Ok(items),
        Some(_) => Err(format!("`{name}` must be a list")),
    }
}

/// Reads each object of a field's list, naming the item in a problem.
fn each<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    list(fields, name)?
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let at = format!("{name}[{index}]");
            let item = item.as_object().ok_or_else(|| format!("`{at}` must be an object"))?;

            read(item).map_err(|problem| format!("in `{at}`, {problem}"))
        })
        .collect()
}

/// Reads the object a field holds, naming the field in a problem.
fn nested<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<T, String> {
    let object = fields
        .get(name)
        .and_then(Json::as_object)
        .ok_or_else(|| format!("`{name}` must be an object"))?;

    read(object).map_err(|problem| format!("in `{name}`, {problem}"))
}

/// Reads the object a field holds, where it holds one: left out or `null`, it holds none.
fn optional<T>(
    fields: &Map<String, Json>,
    name: &str,
    read: fn(&Map<String, Json>) -> Result<T, String>,
) -> Result<Option<T>, String> {
    match fields.get(name) {
        None | Some(Json::Null) => Ok(None),
        Some(_) => nested(fields, name, read).map(Some),
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- readers::protocol::
```

Expected: the five tests in `readers::protocol::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add tests/reader src/readers.rs src/readers/protocol.rs src/readers/protocol
git commit -m "feat(graph): state the reader protocol and read its messages"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-runner`.

### Task 2: A reader program, through the protocol

**Implements:** READ-2, READ-6, PROTO-1, PROTO-2, PROTO-3, PROTO-4, PROTO-5, SKIP-2, SKIP-3

**Test:** `cargo test --release --locked --bins -- readers::external::`

**Files:**
- Create: `src/readers/external.rs`, `src/readers/external/tests.rs`
- Modify: `src/readers.rs`

**Interfaces:**
- Consumes: `readers::protocol::{VERSION, Message, Hello, hello, read, shutdown, message}` (task 1);
  `readers::{Reader, Request, Outcome}`; `hand_off::store::{Reader, Start}`; `facts::Facts`.
- Produces: `readers::external::{External, Limits}`; `Reader::finish`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/readers/external/tests.rs
//! A reader program's session, with readers played by a thread over pipes and with real programs that are
//! not found or exit (yak-graph spec PROTO-1 to PROTO-5, SKIP-2, SKIP-3).

use std::env;
use std::io::{self, BufRead as _, BufReader, PipeReader, PipeWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use super::{External, Limits, Session, State};
use crate::facts::Ecosystem;
use crate::facts::{Declaration, Facts, File, Published, SymbolKind, Unparsed};
use crate::files::{File as Listed, Kind, Listing};
use crate::hand_off::store::{self, Project, Start, Supply};
use crate::readers::protocol::{hello, read, shutdown};
use crate::readers::{Outcome, Reader, Request};

/// The `hello` of the reader the tests' entry names, its extension written in upper case.
const HELLO: &str = r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".CS"]}"#;

/// The fix for a failure after the `hello`.
const UPDATE: &str = "run `yak tools update csharp`, and if it fails again, report the failure with the lines shown";

/// The fix for a reader that is not found or exits before its `hello`.
const RUNTIME: &str = "install the .NET 10 runtime, then run `yak tools update csharp`";

/// A reader played by a thread: what it hears from the analyzer, and what it says back.
struct Played {
    /// The analyzer's messages.
    input: BufReader<PipeReader>,
    /// The reader's standard output.
    output: PipeWriter,
    /// The reader's standard error.
    errors: PipeWriter,
    /// Where each message heard is sent, for the test to read.
    heard: Sender<String>,
}

impl Played {
    /// The analyzer's next message, or nothing once it closed the reader's input.
    fn hear(&mut self) -> Option<String> {
        let mut line = String::new();

        match self.input.read_line(&mut line) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                let line = line.trim_end().to_owned();
                let _ = self.heard.send(line.clone());

                Some(line)
            }
        }
    }

    /// Hears every message until the analyzer closes the reader's input.
    fn hear_to_the_end(&mut self) {
        while self.hear().is_some() {}
    }

    /// Writes a line on standard output.
    fn say(&mut self, line: &str) {
        let _ = writeln!(self.output, "{line}");
    }

    /// Writes a line on standard error.
    fn complain(&mut self, line: &str) {
        let _ = writeln!(self.errors, "{line}");
    }
}

/// A session with a reader the script given plays, and the messages it hears.
fn played(script: impl FnOnce(&mut Played) + Send + 'static) -> (Session, Receiver<String>) {
    let (input, analyzer_input) = io::pipe().expect("a pipe can be made");
    let (analyzer_output, output) = io::pipe().expect("a pipe can be made");
    let (analyzer_errors, errors) = io::pipe().expect("a pipe can be made");
    let (heard, messages) = mpsc::channel();

    thread::spawn(move || {
        script(&mut Played {
            input: BufReader::new(input),
            output,
            errors,
            heard,
        });
    });

    (
        Session::over(analyzer_input, analyzer_output, analyzer_errors, None),
        messages,
    )
}

/// The hand-off file's entry for the reader `csharp` 1.0.0, started with the command given.
fn entry(command: &[&str]) -> store::Reader {
    store::Reader {
        name: "csharp".to_owned(),
        version: "1.0.0".to_owned(),
        extensions: vec![".cs".to_owned()],
        runtime: ".NET 10 runtime".to_owned(),
        supplies: vec![Supply::Route, Supply::Package],
        start: Start::Command {
            command: command.iter().map(|word| (*word).to_owned()).collect(),
            update: "yak tools update csharp".to_owned(),
        },
    }
}

/// The reader of an entry, started with the session given.
fn external(entry: &store::Reader, session: Session, limits: Limits) -> External<'_> {
    External {
        entry,
        home: PathBuf::new(),
        limits,
        state: State::Started(session),
    }
}

/// A project of the id and root given.
fn project(id: &str, root: &str) -> Project {
    Project {
        id: id.to_owned(),
        root: PathBuf::from(root),
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    }
}

/// A file list of the paths given.
fn listing(paths: &[&str]) -> Listing {
    Listing {
        files: paths
            .iter()
            .map(|path| Listed {
                path: (*path).to_owned(),
                kind: Kind::Other,
                tracked: true,
            })
            .collect(),
        ..Listing::default()
    }
}

/// What the reader given makes of one project, `acme/api` at `/work/api`, with the files given.
fn ask(reader: &mut dyn Reader, paths: &[&str]) -> Outcome {
    reader.read(&Request {
        project: &project("acme/api", "/work/api"),
        listing: &listing(paths),
    })
}

#[test]
fn reads_each_project_in_one_session_and_shuts_it_down_after_the_last() {
    let entry = entry(&["csharp-reader"]);
    let (session, heard) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(
            r#"{"type":"file","path":"src/Items.cs","declarations":[{"kind":"type","name":"Items","namespace":"Api","line":3}]}"#,
        );
        reader.say(r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 2: } expected"}"#);
        reader.say(r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","file":"Api.csproj","line":4}"#);
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
        reader.say(r#"{"type":"done"}"#);
        reader.hear();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let first = ask(&mut reader, &["src/Items.cs", "src/Broken.cs"]);
    let second = reader.read(&Request {
        project: &project("acme/jobs", "/work/jobs"),
        listing: &listing(&["src/Run.cs"]),
    });

    reader.finish();

    assert_eq!(
        first,
        Outcome::Read(Facts {
            files: vec![File {
                path: "src/Items.cs".to_owned(),
                declarations: vec![Declaration {
                    kind: SymbolKind::Type,
                    name: "Items".to_owned(),
                    namespace: Some("Api".to_owned()),
                    within: None,
                    arity: 0,
                    line: 3,
                }],
                ..File::default()
            }],
            published: vec![Published {
                ecosystem: Ecosystem::NuGet,
                name: "Acme.Api".to_owned(),
                version: None,
                file: "Api.csproj".to_owned(),
                line: 4,
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
                path: "src/Broken.cs".to_owned(),
                reason: "line 2: } expected".to_owned(),
            }],
        })
    );
    assert_eq!(second, Outcome::Read(Facts::default()));
    assert_eq!(
        heard.iter().collect::<Vec<String>>(),
        [
            hello(),
            read(Path::new("/work/api"), &["src/Broken.cs", "src/Items.cs"]),
            read(Path::new("/work/jobs"), &["src/Run.cs"]),
            shutdown(),
        ]
    );
}

#[test]
fn skips_only_the_project_a_failed_answer_names() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(r#"{"type":"failed","reason":"the project file cannot be read"}"#);
        reader.hear();
        reader.say(r#"{"type":"done"}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [
            Outcome::Skipped(format!(
                "the reader `csharp` could not read the project `acme/api`: the project file cannot be read; {UPDATE}"
            )),
            Outcome::Read(Facts::default()),
        ]
    );
}

#[test]
fn ends_a_reader_that_breaks_the_protocol_and_skips_each_project_after_with_the_same_line() {
    let entry = entry(&["csharp-reader"]);
    let (session, heard) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.complain("reading src/Items.cs");
        reader.say("{not json");
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let line = format!(
        "the reader `csharp` broke the reader protocol: a line is not JSON (key must be a string at line 1 column \
         2), and its last lines on standard error were: reading src/Items.cs; {UPDATE}"
    );

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [Outcome::Skipped(line.clone()), Outcome::Skipped(line)]
    );
    assert_eq!(
        heard.iter().collect::<Vec<String>>(),
        [hello(), read(Path::new("/work/api"), &["src/Items.cs"])]
    );
}

#[test]
fn breaks_off_a_reader_that_gives_facts_of_a_file_it_was_not_given() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(HELLO);
        reader.hear();
        reader.say(r#"{"type":"file","path":"src/Other.cs"}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` broke the reader protocol: it gave facts of `src/Other.cs`, a file it was not given; \
             {UPDATE}"
        ))
    );
}

#[test]
fn ends_a_reader_that_says_no_hello_in_time() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(Played::hear_to_the_end);
    let limits = Limits {
        hello: Duration::from_millis(100),
        ..Limits::STANDARD
    };
    let mut reader = external(&entry, session, limits);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` said no hello within 100 milliseconds; {UPDATE}"
        ))
    );
}

#[test]
fn keeps_the_last_twenty_lines_of_standard_error_of_a_reader_that_exits_before_its_hello() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();

        for number in 1..=25 {
            reader.complain(&format!("line {number}"));
        }
    });
    let mut reader = external(&entry, session, Limits::STANDARD);
    let kept: Vec<String> = (6..=25).map(|number| format!("line {number}")).collect();

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` exited before it said hello, and its last lines on standard error were: {}; \
             {RUNTIME}",
            kept.join(" | ")
        ))
    );
}

#[test]
fn refuses_a_reader_whose_hello_does_not_match_its_entry() {
    let entry = entry(&["csharp-reader"]);
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(r#"{"type":"hello","protocols":[1],"name":"csharp","version":"2.0.0","extensions":[".cs"]}"#);
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be used: it says it is `csharp` 2.0.0, and the hand-off file names `csharp` \
             1.0.0; {UPDATE}"
        ))
    );
}

#[test]
fn names_the_program_and_its_runtime_when_it_is_not_found() {
    let entry = entry(&["yak-analyzer-test-no-such-reader"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be started: its program `yak-analyzer-test-no-such-reader` was not found, \
             and it comes with the .NET 10 runtime; {RUNTIME}"
        ))
    );
}

#[test]
fn shows_what_a_program_that_exits_before_its_hello_wrote_on_standard_error() {
    let entry = entry(&["git", "--no-such-option"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
    let Outcome::Skipped(line) = ask(&mut reader, &["src/Items.cs"]) else {
        panic!("git is no reader");
    };

    assert!(
        line.starts_with(
            "the reader `csharp` exited before it said hello (exit code 129), and its last lines on standard error \
             were: "
        ),
        "{line}"
    );
    assert!(line.contains("--no-such-option"), "{line}");
    assert!(line.ends_with(&format!("; {RUNTIME}")), "{line}");
}

#[test]
fn passes_on_why_a_reader_cannot_be_started_for_each_project() {
    let entry = store::Reader {
        start: Start::Unavailable {
            reason: "the reader `csharp` is not installed".to_owned(),
            fix: Some("run `yak tools install csharp`".to_owned()),
        },
        ..entry(&[])
    };
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
    let line = "the reader `csharp` is not installed; run `yak tools install csharp`".to_owned();

    assert_eq!(
        [ask(&mut reader, &["src/Items.cs"]), ask(&mut reader, &["src/Items.cs"])],
        [Outcome::Skipped(line.clone()), Outcome::Skipped(line)]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- readers::external::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 15).

- [ ] **Step 3: Write the code**

```rust edit path=src/readers.rs
<<<<<<< find
pub mod built_in;
pub mod protocol;
=======
pub mod built_in;
pub mod external;
pub mod protocol;
>>>>>>> replace
<<<<<<< find
    /// Reads the files of the project asked for that the reader takes.
    fn read(&mut self, request: &Request<'_>) -> Outcome;
}
=======
    /// Reads the files of the project asked for that the reader takes.
    fn read(&mut self, request: &Request<'_>) -> Outcome;

    /// Ends the reader once it has read every project it takes (yak-graph spec PROTO-5); a reader with no
    /// process has nothing to end.
    fn finish(&mut self) {}
}
>>>>>>> replace
```

```rust path=src/readers/external.rs
//! A reader that is a program of its own, spoken to through the reader protocol on its standard input and
//! output (yak-graph spec READ-2, READ-6, PROTO-1 to PROTO-5, SKIP-2, SKIP-3).
//!
//! It is started with the command the hand-off file gives, with no shell, in the folder that holds the
//! hand-off file, with the environment the analyzer was started with, when the first project with files of
//! its extensions is read, and at most once in a run. Its standard error is kept as it comes, its last 20
//! lines only, and shown when it fails. Each failure is put in the analyzer's own words, with the fix: a
//! program that is not found, or that exits before its `hello`, is fixed first by installing the runtime
//! the entry names, then by the command that updates the reader; any other failure by that command. Once
//! the reader exits, times out, breaks the protocol or says a `hello` that does not match its entry, it is
//! not started again, and each project still to read is skipped in part with the same line; a `failed`
//! answer skips only the project it was reading.

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, VecDeque};
use std::io::{self, BufRead as _, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::protocol::{self, Hello, Message};
use super::{Outcome, Reader, Request};
use crate::facts::Facts;
use crate::hand_off::store::{self, Start};

/// How many of a reader's last lines on standard error are kept (yak-graph spec PROTO-2).
const KEPT_LINES: usize = 20;

/// How long the last of a reader's standard error is waited for once it has ended.
const TAIL_WAIT: Duration = Duration::from_secs(1);

/// How often a reader that is ending is looked at.
const POLL: Duration = Duration::from_millis(10);

/// How long a reader is waited on (yak-graph spec SKIP-3).
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// For its `hello`.
    pub hello: Duration,
    /// For its whole answer to one `read`.
    pub read: Duration,
    /// For it to exit after `shutdown`, before it is ended, which is not a failure.
    pub shutdown: Duration,
}

impl Limits {
    /// The spec's limits: 30 seconds for the `hello`, 300 for the answer to one `read`, 10 to exit after
    /// `shutdown`.
    pub const STANDARD: Self = Self {
        hello: Duration::from_secs(30),
        read: Duration::from_secs(300),
        shutdown: Duration::from_secs(10),
    };
}

/// A reader program, as one entry of the hand-off file names it.
pub struct External<'e> {
    /// The hand-off file's entry.
    entry: &'e store::Reader,
    /// The folder it is started in: the one that holds the hand-off file.
    home: PathBuf,
    /// How long it is waited on.
    limits: Limits,
    /// Where its session stands.
    state: State,
}

/// Where a reader's session stands.
enum State {
    /// Not started.
    Waiting,
    /// Started, its `hello` not yet read.
    Started(Session),
    /// Started, with a `hello` that matches its entry.
    Open(Session),
    /// It could not be started, or it ended: the line each project still to read is skipped with.
    Ended(String),
}

impl<'e> External<'e> {
    /// The reader of the hand-off file's entry given, started in the folder given when it is first asked to
    /// read.
    pub fn new(entry: &'e store::Reader, home: &Path, limits: Limits) -> Self {
        Self {
            entry,
            home: home.to_path_buf(),
            limits,
            state: State::Waiting,
        }
    }

    /// The session, started and greeted, or the line every project is skipped with when it cannot be.
    fn session(&mut self) -> Result<Session, String> {
        match std::mem::replace(&mut self.state, State::Waiting) {
            State::Waiting => {
                let session = self.start()?;

                self.greet(session)
            }
            State::Started(session) => self.greet(session),
            State::Open(session) => Ok(session),
            State::Ended(line) => Err(line),
        }
    }

    /// Starts the program, or says why it cannot be started, with the fix (yak-graph spec SKIP-2, SKIP-3).
    fn start(&self) -> Result<Session, String> {
        let name = &self.entry.name;
        let command = match &self.entry.start {
            Start::Command { command, .. } => command,
            Start::Unavailable { reason, fix } => {
                return Err(fix
                    .as_ref()
                    .map_or_else(|| reason.clone(), |fix| format!("{reason}; {fix}")));
            }
        };
        let program = command.first().map_or("", String::as_str);

        Session::spawn(command, &self.home).map_err(|error| {
            if error.kind() == io::ErrorKind::NotFound {
                format!(
                    "the reader `{name}` cannot be started: its program `{program}` was not found, and it comes with \
                     the {}; {}",
                    self.entry.runtime,
                    self.runtime_fix()
                )
            } else {
                format!(
                    "the reader `{name}` cannot be started: its program `{program}` gave the error `{error}`; {}",
                    self.update_fix()
                )
            }
        })
    }

    /// Sends the analyzer's `hello` and reads the reader's, which must speak the analyzer's protocol
    /// version, be the reader its entry names, and read every extension its entry gives it (yak-graph spec
    /// PROTO-3).
    fn greet(&self, mut session: Session) -> Result<Session, String> {
        let deadline = Instant::now() + self.limits.hello;

        if session.send(&protocol::hello()).is_err() {
            return Err(self.ended(&mut session, &Ending::Exited, During::Hello));
        }

        let ending = match session.next(deadline) {
            Ok(Message::Hello(hello)) => match self.matches(&hello) {
                Ok(()) => return Ok(session),
                Err(problem) => Ending::Refused(problem),
            },
            Ok(_) => Ending::Broke("its first message is not `hello`".to_owned()),
            Err(ending) => ending,
        };

        Err(self.ended(&mut session, &ending, During::Hello))
    }

    /// Whether a reader's `hello` matches its entry, or how it does not.
    fn matches(&self, hello: &Hello) -> Result<(), String> {
        let entry = self.entry;

        if !hello.protocols.contains(&protocol::VERSION) {
            let spoken: Vec<String> = hello.protocols.iter().map(u64::to_string).collect();

            return Err(format!(
                "it speaks protocol versions {}, and the analyzer speaks version {}",
                spoken.join(", "),
                protocol::VERSION
            ));
        }

        if hello.name != entry.name || hello.version != entry.version {
            return Err(format!(
                "it says it is `{}` {}, and the hand-off file names `{}` {}",
                hello.name, hello.version, entry.name, entry.version
            ));
        }

        let read: Vec<String> = hello
            .extensions
            .iter()
            .map(|extension| extension.to_lowercase())
            .collect();

        match entry.extensions.iter().find(|extension| !read.contains(extension)) {
            Some(missing) => Err(format!(
                "it does not read `{missing}`, which the hand-off file gives it"
            )),
            None => Ok(()),
        }
    }

    /// Asks the reader to read one project, and gathers its facts until `done` (yak-graph spec PROTO-4).
    fn ask(&self, session: &mut Session, request: &Request<'_>) -> Answer {
        let id = request.project.id.as_str();
        let given: BTreeSet<&str> = request.listing.files.iter().map(|file| file.path.as_str()).collect();
        let files: Vec<&str> = given.iter().copied().collect();
        let deadline = Instant::now() + self.limits.read;
        let mut facts = Facts::default();

        if session.send(&protocol::read(&request.project.root, &files)).is_err() {
            return Answer::Ended(self.ended(session, &Ending::Exited, During::Read(id)));
        }

        let ending = loop {
            let path = match session.next(deadline) {
                Ok(Message::File(file)) => {
                    let path = file.path.clone();

                    facts.files.push(file);
                    path
                }
                Ok(Message::Unparsed(unparsed)) => {
                    let path = unparsed.path.clone();

                    facts.unparsed.push(unparsed);
                    path
                }
                Ok(Message::Published(published)) => {
                    facts.published.push(published);

                    continue;
                }
                Ok(Message::Dependency(dependency)) => {
                    facts.dependencies.push(dependency);

                    continue;
                }
                Ok(Message::Done) => return Answer::Read(facts),
                Ok(Message::Failed(line)) => {
                    return Answer::Failed(format!(
                        "the reader `{}` could not read the project `{id}`: {line}; {}",
                        self.entry.name,
                        self.update_fix()
                    ));
                }
                Ok(Message::Hello(_)) => break Ending::Broke("it said `hello` a second time".to_owned()),
                Err(ending) => break ending,
            };

            // A reader reads only the files it is given (yak-graph spec READ-4).
            if !given.contains(path.as_str()) {
                break Ending::Broke(format!("it gave facts of `{path}`, a file it was not given"));
            }
        };

        Answer::Ended(self.ended(session, &ending, During::Read(id)))
    }

    /// Ends a session that failed, and says why, with the fix (yak-graph spec SKIP-3).
    fn ended(&self, session: &mut Session, ending: &Ending, during: During<'_>) -> String {
        let name = &self.entry.name;
        let status = match ending {
            Ending::Exited => session.end(self.limits.shutdown),
            Ending::TimedOut | Ending::Broke(_) | Ending::Refused(_) => {
                session.end(Duration::ZERO);

                None
            }
        };
        let status = status.map_or_else(String::new, |status| format!(" ({status})"));
        let lines = said(&session.errors.lines(TAIL_WAIT));

        match (ending, during) {
            (Ending::Exited, During::Hello) => {
                format!(
                    "the reader `{name}` exited before it said hello{status}{lines}; {}",
                    self.runtime_fix()
                )
            }
            (Ending::Exited, During::Read(id)) => format!(
                "the reader `{name}` exited while it read the project `{id}`{status}{lines}; {}",
                self.update_fix()
            ),
            (Ending::TimedOut, During::Hello) => format!(
                "the reader `{name}` said no hello within {}{lines}; {}",
                span(self.limits.hello),
                self.update_fix()
            ),
            (Ending::TimedOut, During::Read(id)) => format!(
                "the reader `{name}` did not finish reading the project `{id}` within {}{lines}; {}",
                span(self.limits.read),
                self.update_fix()
            ),
            (Ending::Broke(problem), _) => format!(
                "the reader `{name}` broke the reader protocol: {problem}{lines}; {}",
                self.update_fix()
            ),
            (Ending::Refused(problem), _) => {
                format!("the reader `{name}` cannot be used: {problem}; {}", self.update_fix())
            }
        }
    }

    /// The fix for a reader that is not found or exits before its `hello`: install its runtime, then
    /// update it (yak-graph spec SKIP-3).
    fn runtime_fix(&self) -> String {
        format!("install the {}, then run `{}`", self.entry.runtime, self.update())
    }

    /// The fix for every other failure: update the reader, and report it if it fails again (yak-graph spec
    /// SKIP-3).
    fn update_fix(&self) -> String {
        format!(
            "run `{}`, and if it fails again, report the failure with the lines shown",
            self.update()
        )
    }

    /// The command that updates the reader.
    fn update(&self) -> &str {
        match &self.entry.start {
            Start::Command { update, .. } => update,
            Start::Unavailable { .. } => "",
        }
    }
}

impl Reader for External<'_> {
    /// Reads the project's files the reader takes, starting it first when it is not started.
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let mut session = match self.session() {
            Ok(session) => session,
            Err(line) => {
                self.state = State::Ended(line.clone());

                return Outcome::Skipped(line);
            }
        };

        match self.ask(&mut session, request) {
            Answer::Read(facts) => {
                self.state = State::Open(session);

                Outcome::Read(facts)
            }
            Answer::Failed(line) => {
                self.state = State::Open(session);

                Outcome::Skipped(line)
            }
            Answer::Ended(line) => {
                self.state = State::Ended(line.clone());

                Outcome::Skipped(line)
            }
        }
    }

    /// Sends `shutdown`, and ends the reader when it has not exited after the limit, which is not a failure
    /// (yak-graph spec PROTO-5, SKIP-3).
    fn finish(&mut self) {
        let finished = format!("the reader `{}` was shut down", self.entry.name);

        if let State::Open(mut session) = std::mem::replace(&mut self.state, State::Ended(finished)) {
            let _ = session.send(&protocol::shutdown());

            session.end(self.limits.shutdown);
        }
    }
}

/// What came of a `read` request.
enum Answer {
    /// The reader's facts.
    Read(Facts),
    /// The reader answered `failed`, and goes on to the next project: the line the project is skipped with.
    Failed(String),
    /// The reader ended: the line this project and every one after it is skipped with.
    Ended(String),
}

/// How a reader's session ended.
enum Ending {
    /// It closed its output: it exited.
    Exited,
    /// It did not answer in time.
    TimedOut,
    /// It wrote what the protocol does not allow.
    Broke(String),
    /// Its `hello` does not match its entry.
    Refused(String),
}

/// When a reader's session ended.
#[derive(Clone, Copy)]
enum During<'a> {
    /// Before or at its `hello`.
    Hello,
    /// While it read the project of this id.
    Read(&'a str),
}

/// A reader's session: its input, the lines of its output, its last lines on standard error and, for a
/// program, its process.
struct Session {
    /// Its standard input.
    input: Box<dyn Write + Send>,
    /// Each line of its standard output, as it comes; closed when its output is.
    lines: Receiver<io::Result<String>>,
    /// Its last lines on standard error.
    errors: Tail,
    /// The process, for a program.
    process: Option<Child>,
}

impl Session {
    /// Starts the program a command names, with no shell, in the folder given, with every stream piped.
    fn spawn(command: &[String], home: &Path) -> io::Result<Self> {
        let (program, arguments) = command
            .split_first()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "the command is empty"))?;
        let mut process = Command::new(program)
            .args(arguments)
            .current_dir(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let piped = || io::Error::other("a stream of the reader was not piped");
        let input = process.stdin.take().ok_or_else(piped)?;
        let output = process.stdout.take().ok_or_else(piped)?;
        let errors = process.stderr.take().ok_or_else(piped)?;

        Ok(Self::over(input, output, errors, Some(process)))
    }

    /// A session over the streams given, each followed on a thread of its own.
    fn over(
        input: impl Write + Send + 'static,
        output: impl Read + Send + 'static,
        errors: impl Read + Send + 'static,
        process: Option<Child>,
    ) -> Self {
        Self {
            input: Box::new(input),
            lines: follow(output),
            errors: Tail::follow(errors),
            process,
        }
    }

    /// Writes one message on a line of its own.
    fn send(&mut self, message: &str) -> io::Result<()> {
        self.input.write_all(message.as_bytes())?;
        self.input.write_all(b"\n")?;
        self.input.flush()
    }

    /// The reader's next message, by the deadline given.
    fn next(&self, deadline: Instant) -> Result<Message, Ending> {
        match self
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(Ok(line)) => protocol::message(line.trim_end_matches(['\n', '\r'])).map_err(Ending::Broke),
            Ok(Err(_)) => Err(Ending::Broke("a line is not UTF-8".to_owned())),
            Err(RecvTimeoutError::Timeout) => Err(Ending::TimedOut),
            Err(RecvTimeoutError::Disconnected) => Err(Ending::Exited),
        }
    }

    /// Closes the reader's input, waits for its process to exit for as long as given, and ends it after;
    /// for a process, says how it exited.
    fn end(&mut self, wait: Duration) -> Option<String> {
        self.input = Box::new(io::sink());

        let mut process = self.process.take()?;
        let deadline = Instant::now() + wait;

        loop {
            match process.try_wait() {
                Ok(Some(status)) => {
                    return Some(status.code().map_or_else(
                        || "it was ended by a signal".to_owned(),
                        |code| format!("exit code {code}"),
                    ));
                }
                Ok(None) if Instant::now() < deadline => thread::sleep(POLL),
                _ => {
                    let _ = process.kill();
                    let _ = process.wait();

                    return None;
                }
            }
        }
    }
}

impl Drop for Session {
    /// Ends a reader that is still running when its session is dropped.
    fn drop(&mut self) {
        if let Some(mut process) = self.process.take() {
            let _ = process.kill();
            let _ = process.wait();
        }
    }
}

/// Reads a stream's lines on a thread of its own, each sent as it comes, until the stream closes.
fn follow(stream: impl Read + Send + 'static) -> Receiver<io::Result<String>> {
    let (sender, lines) = mpsc::channel();

    thread::spawn(move || {
        let mut stream = BufReader::new(stream);

        loop {
            let mut line = String::new();

            match stream.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    if sender.send(Ok(line)).is_err() {
                        break;
                    }
                }
                Err(error) => {
                    let _ = sender.send(Err(error));

                    break;
                }
            }
        }
    });

    lines
}

/// A reader's last lines on standard error, kept as they come so that the reader never blocks on them
/// (yak-graph spec PROTO-2).
#[derive(Clone, Default)]
struct Tail(Arc<(Mutex<Kept>, Condvar)>);

/// The lines kept, and whether the stream closed.
#[derive(Default)]
struct Kept {
    /// The last lines, at most `KEPT_LINES`.
    lines: VecDeque<String>,
    /// Whether the stream closed.
    closed: bool,
}

impl Tail {
    /// Keeps the last lines of a stream, read on a thread of its own until it closes.
    fn follow(stream: impl Read + Send + 'static) -> Self {
        let tail = Self::default();
        let kept = tail.clone();

        thread::spawn(move || {
            let mut stream = BufReader::new(stream);
            let mut line = Vec::new();

            loop {
                line.clear();

                match stream.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => kept.push(String::from_utf8_lossy(&line).trim_end().to_owned()),
                }
            }

            kept.close();
        });

        tail
    }

    /// Keeps a line, dropping the oldest past `KEPT_LINES`; a blank line is not kept.
    fn push(&self, line: String) {
        if line.is_empty() {
            return;
        }

        let mut kept = self.0.0.lock().unwrap_or_else(PoisonError::into_inner);

        kept.lines.push_back(line);

        if kept.lines.len() > KEPT_LINES {
            kept.lines.pop_front();
        }
    }

    /// Notes that the stream closed.
    fn close(&self) {
        let (kept, closed) = &*self.0;

        kept.lock().unwrap_or_else(PoisonError::into_inner).closed = true;
        closed.notify_all();
    }

    /// The lines kept, once the stream closed or the wait given passed.
    fn lines(&self, wait: Duration) -> Vec<String> {
        let (kept, closed) = &*self.0;
        let kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = closed
            .wait_timeout_while(kept, wait, |kept| !kept.closed)
            .map_or_else(|poisoned| poisoned.into_inner().0, |(kept, _)| kept);

        kept.lines.iter().cloned().collect()
    }
}

/// A reader's last lines on standard error, as they follow the reason, or nothing when it wrote none.
fn said(lines: &[String]) -> String {
    if lines.is_empty() {
        String::new()
    } else {
        format!(", and its last lines on standard error were: {}", lines.join(" | "))
    }
}

/// A limit as a person reads it.
fn span(limit: Duration) -> String {
    match limit.as_secs() {
        0 => format!("{} milliseconds", limit.as_millis()),
        1 => "1 second".to_owned(),
        seconds => format!("{seconds} seconds"),
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- readers::external::
```

Expected: the ten tests in `readers::external::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/readers.rs src/readers/external.rs src/readers/external
git commit -m "feat(graph): start a reader program and speak the protocol with it"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-runner`.

### Task 3: Reading every project of a store

**Implements:** READ-4, READ-6, PROTO-1, PROTO-5, SKIP-1, SKIP-2, SKIP-3, FACT-5, FRESH-1

**Test:** `cargo test --release --locked --bins -- readers::run::`

**Files:**
- Create: `src/readers/run.rs`, `src/readers/run/tests.rs`
- Modify: `src/readers.rs`, `src/git.rs`, `src/packages.rs`

**Interfaces:**
- Consumes: `readers::external::{External, Limits}` and `Reader::finish` (task 2); `readers::built_in::BuiltIn`;
  `files::{list, Kind, Listing}`; `marks::apply`; `hand_off::store::{Store, Project, Reader, Supply}`.
- Produces: `readers::run::{read, Read, Skip, BUILT_IN}`, which the last plan's commands call, giving
  `linking::Project` each `Read`'s `id`, `facts` and `unread`; `git::usable`; `packages::PNPM_LIST`, now public.

- [ ] **Step 1: Write the failing tests**

```rust path=src/readers/run/tests.rs
//! Reading a store's projects: which files each reader is given, in which order the projects are read,
//! when each reader is shut down, and how a project is skipped (yak-graph spec READ-4, PROTO-5, SKIP-1 to
//! SKIP-3, FACT-5).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use super::{Read, Skip, read, read_with};
use crate::facts::{Facts, File};
use crate::hand_off::store::{self, Project, Start, Store, Supply};
use crate::readers::{Outcome, Reader, Request};

/// A git repository of the test's own under the system's temporary folder, removed when the test ends.
struct Repository(PathBuf);

impl Repository {
    /// A new repository named for the test and this process, holding the files given, none committed.
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let path = std::env::temp_dir().join(format!("yak-analyzer-run-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).expect("the folder can be made");

        for (file, content) in files {
            let full = path.join(file);

            fs::create_dir_all(full.parent().expect("a file has a folder")).expect("the folders can be made");
            fs::write(full, content).expect("the file can be written");
        }

        let made = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(&path)
            .status()
            .expect("git can be started");

        assert!(made.success(), "git can make a repository");

        Self(path)
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A reader that records each project and files it is asked to read, and answers as its function says.
struct Fake {
    /// Each project asked for, with the paths of the files it was given.
    asked: Vec<(String, Vec<String>)>,
    /// How many projects it had been asked for when it was shut down, once it was.
    finished_after: Option<usize>,
    /// Its answer for the project of an id.
    answer: fn(&str) -> Outcome,
}

impl Fake {
    /// A reader that answers as the function given says.
    fn new(answer: fn(&str) -> Outcome) -> Self {
        Self {
            asked: Vec::new(),
            finished_after: None,
            answer,
        }
    }

    /// The ids of the projects it was asked for.
    fn ids(&self) -> Vec<&str> {
        self.asked.iter().map(|(id, _)| id.as_str()).collect()
    }
}

impl Reader for Fake {
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        self.asked.push((
            request.project.id.clone(),
            request.listing.files.iter().map(|file| file.path.clone()).collect(),
        ));

        (self.answer)(&request.project.id)
    }

    fn finish(&mut self) {
        self.finished_after = Some(self.asked.len());
    }
}

/// An answer of no facts.
fn nothing(_: &str) -> Outcome {
    Outcome::Read(Facts::default())
}

/// A project of the id given, read from the folder given.
fn project(id: &str, root: PathBuf) -> Project {
    Project {
        id: id.to_owned(),
        root,
        folders: vec![".".to_owned()],
        truncated: false,
        stacks: Vec::new(),
        rules: Vec::new(),
    }
}

/// A reader entry of the name, extensions and supplies given.
fn entry(name: &str, extensions: &[&str], supplies: &[Supply]) -> store::Reader {
    store::Reader {
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        extensions: extensions.iter().map(|extension| (*extension).to_owned()).collect(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: supplies.to_vec(),
        start: Start::Command {
            command: vec![format!("{name}-reader")],
            update: format!("yak tools update {name}"),
        },
    }
}

/// A store of the projects and readers given.
fn store(projects: Vec<Project>, readers: Vec<store::Reader>) -> Store {
    Store {
        name: "acme".to_owned(),
        projects,
        readers,
    }
}

/// A project and files asked for: the id and the paths.
fn asked(id: &str, paths: &[&str]) -> (String, Vec<String>) {
    (id.to_owned(), paths.iter().map(|path| (*path).to_owned()).collect())
}

#[test]
fn gives_each_reader_the_files_its_extensions_take_in_the_order_of_the_projects() {
    let api = Repository::new(
        "takes-api",
        &[
            ("src/Items.CS", "class Items {}"),
            ("db/get_item.sql", "create procedure get_item as select 1"),
            ("db/items.seed.sql", "insert into items values (1)"),
            ("deploy/app.yaml", "name: api"),
            ("pnpm-workspace.yaml", "packages: []"),
            ("notes.txt", "notes"),
        ],
    );
    let web = Repository::new(
        "takes-web",
        &[
            ("src/app.ts", "export const a = 1;\n"),
            ("src/Page.cs", "class Page {}"),
        ],
    );
    let store = store(
        vec![project("acme/web", web.0.clone()), project("acme/api", api.0.clone())],
        vec![
            entry("csharp", &[".cs"], &[Supply::Route, Supply::Package]),
            entry("sql", &[".sql"], &[Supply::Procedure]),
            entry("seed", &[".seed.sql"], &[]),
            entry("yaml", &[".yaml"], &[]),
            entry("python", &[".py"], &[]),
        ],
    );
    let mut built_in = Fake::new(nothing);
    let mut readers: Vec<Fake> = (0..5).map(|_| Fake::new(nothing)).collect();
    let reads = {
        let mut asked: Vec<&mut dyn Reader> = readers.iter_mut().map(|reader| reader as &mut dyn Reader).collect();

        read_with(&store, &mut built_in, &mut asked)
    };

    assert_eq!(
        reads.iter().map(|read| read.id.as_str()).collect::<Vec<_>>(),
        ["acme/api", "acme/web"]
    );
    assert!(reads.iter().all(|read| read.skips.is_empty() && read.unread.is_empty()));
    assert_eq!(built_in.ids(), ["acme/api", "acme/web"]);
    assert_eq!(
        readers.iter().map(|reader| reader.asked.clone()).collect::<Vec<_>>(),
        [
            vec![
                asked("acme/api", &["src/Items.CS"]),
                asked("acme/web", &["src/Page.cs"])
            ],
            vec![asked("acme/api", &["db/get_item.sql"])],
            vec![asked("acme/api", &["db/items.seed.sql"])],
            vec![asked("acme/api", &["deploy/app.yaml"])],
            Vec::new(),
        ]
    );
    // Each reader is shut down once it has read the last project it takes; one no project needs never is.
    assert_eq!(
        readers.iter().map(|reader| reader.finished_after).collect::<Vec<_>>(),
        [Some(2), Some(1), Some(1), Some(1), None]
    );
}

#[test]
fn skips_a_project_in_part_for_a_reader_that_cannot_read_it_and_keeps_the_rest() {
    let api = Repository::new("part-api", &[("src/Items.cs", "class Items {}")]);
    let web = Repository::new("part-web", &[("src/Page.cs", "class Page {}")]);
    let store = store(
        vec![project("acme/api", api.0.clone()), project("acme/web", web.0.clone())],
        vec![entry("csharp", &[".cs"], &[Supply::Route, Supply::Package])],
    );
    let mut built_in = Fake::new(nothing);
    let mut csharp = Fake::new(|id| {
        if id == "acme/api" {
            Outcome::Skipped("the reader `csharp` could not read the project `acme/api`: no project file".to_owned())
        } else {
            Outcome::Read(Facts {
                files: vec![File {
                    path: "src/Page.cs".to_owned(),
                    ..File::default()
                }],
                ..Facts::default()
            })
        }
    });
    let reads = read_with(&store, &mut built_in, &mut [&mut csharp as &mut dyn Reader]);

    assert_eq!(
        reads,
        [
            Read {
                id: "acme/api".to_owned(),
                facts: Facts::default(),
                skips: vec![Skip::Part {
                    reader: "csharp".to_owned(),
                    line: "the reader `csharp` could not read the project `acme/api`: no project file".to_owned(),
                }],
                unread: vec![Supply::Route, Supply::Package],
            },
            Read {
                id: "acme/web".to_owned(),
                facts: Facts {
                    files: vec![File {
                        path: "src/Page.cs".to_owned(),
                        ..File::default()
                    }],
                    ..Facts::default()
                },
                skips: Vec::new(),
                unread: Vec::new(),
            },
        ]
    );
}

#[test]
fn skips_a_project_whole_when_git_cannot_list_its_files() {
    let missing = std::env::temp_dir().join(format!("yak-analyzer-run-missing-{}", std::process::id()));
    let store = store(
        vec![project("acme/api", missing.clone())],
        vec![entry("sql", &[".sql"], &[Supply::Procedure])],
    );
    let mut built_in = Fake::new(nothing);
    let mut sql = Fake::new(nothing);
    let reads = read_with(&store, &mut built_in, &mut [&mut sql as &mut dyn Reader]);

    assert_eq!(
        reads,
        [Read {
            id: "acme/api".to_owned(),
            facts: Facts::default(),
            skips: vec![Skip::Whole(format!(
                "the root {} is not a folder; run the analyzer in a checkout, or hand it a hand-off file that names \
                 one",
                missing.display()
            ))],
            unread: vec![Supply::Route, Supply::Call, Supply::Package, Supply::Procedure],
        }]
    );
    assert!(built_in.asked.is_empty() && sql.asked.is_empty());
}

#[test]
fn reads_with_the_built_in_reader_and_passes_on_why_a_reader_cannot_be_started() {
    let web = Repository::new(
        "built-in",
        &[
            ("src/app.ts", "export const a = 1;\n"),
            ("tools/build.py", "print('built')\n"),
        ],
    );
    let python = store::Reader {
        start: Start::Unavailable {
            reason: "no reader reads Python yet".to_owned(),
            fix: None,
        },
        ..entry("python", &[".py"], &[])
    };
    let store = store(vec![project("acme/web", web.0.clone())], vec![python]);
    let reads = read(&store, &std::env::temp_dir()).expect("git can be started");

    assert_eq!(reads.len(), 1);
    assert_eq!(
        reads[0]
            .facts
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        ["src/app.ts"]
    );
    assert_eq!(
        reads[0].skips,
        [Skip::Part {
            reader: "python".to_owned(),
            line: "no reader reads Python yet".to_owned(),
        }]
    );
    assert_eq!(reads[0].unread, Vec::<Supply>::new());
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- readers::run::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 15).

- [ ] **Step 3: Write the code**

```rust edit path=src/readers.rs
<<<<<<< find
pub mod protocol;
=======
pub mod protocol;
pub mod run;
>>>>>>> replace
```

```rust edit path=src/packages.rs
<<<<<<< find
const PNPM_LIST: &str = "pnpm-workspace.yaml";
=======
pub const PNPM_LIST: &str = "pnpm-workspace.yaml";
>>>>>>> replace
```

```rust edit path=src/git.rs
<<<<<<< find
/// The files git stores at a commit under the root, each with its mode, its type, its object and its
/// path from the root (dead-code spec COMMIT-2).
=======
/// Stops the run when git cannot be started, or is older than the oldest the analyzer works with: a
/// store's reading skips a project git cannot read, which only a git that runs can tell (yak-graph spec
/// FACT-5).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub fn usable() -> Result<(), Stop> {
    Command::new("git")
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(not_started)?;

    let (oldest_major, oldest_minor) = OLDEST;

    match older_than(OLDEST) {
        Some(version) => Err(Stop::new(format!(
            "git {version} is older than {oldest_major}.{oldest_minor}, the oldest the analyzer works with; \
             update git"
        ))),
        None => Ok(()),
    }
}

/// The files git stores at a commit under the root, each with its mode, its type, its object and its
/// path from the root (dead-code spec COMMIT-2).
>>>>>>> replace
```

```rust path=src/readers/run.rs
//! Reads every project of a store afresh: lists each project's files through git, gives each reader the
//! files whose extensions it takes, and reads the projects in the order of their ids, each reader started
//! at most once and shut down once it has read the last project it takes (yak-graph spec READ-4, READ-6,
//! PROTO-1, PROTO-5, SKIP-1 to SKIP-3, FACT-5, FRESH-1).
//!
//! The built-in reader takes every file the existing reading takes, with each `package.json`, tsconfig and
//! the root's workspace list, which no other reader is given. Every other file goes to the reader entry
//! with the longest extension its name ends with, letter case aside; a file no entry takes, or one the
//! declarations mark as data, is not in the graph. A project whose files git cannot list is skipped whole;
//! a reader that cannot read a project skips the files it takes, and the project is skipped in part.

#[cfg(test)]
mod tests;

use std::path::Path;

use super::built_in::BuiltIn;
use super::external::{External, Limits};
use super::{Outcome, Reader, Request};
use crate::facts::Facts;
use crate::files::{self, Kind, Listing};
use crate::git;
use crate::hand_off::HandOff;
use crate::hand_off::store::{self, Project, Store, Supply};
use crate::marks;
use crate::packages::PNPM_LIST;
use crate::stop::Stop;

/// The language a skip of the built-in reader's files names (yak-graph spec SKIP-1).
pub const BUILT_IN: &str = "TypeScript and JavaScript";

/// The kinds of link end the built-in reader's files supply (yak-graph spec LINK-6).
const BUILT_IN_SUPPLIES: [Supply; 3] = [Supply::Route, Supply::Call, Supply::Package];

/// What was read of one project.
#[derive(Debug, PartialEq)]
pub struct Read {
    /// The project's id.
    pub id: String,
    /// Every reader's facts of its files, the built-in reader's first, then each entry's in the hand-off
    /// file's order.
    pub facts: Facts,
    /// The project's files that were not read, with why and the fix (yak-graph spec SKIP-1).
    pub skips: Vec<Skip>,
    /// The kinds of link end the files not read would have supplied, each once (yak-graph spec LINK-6).
    pub unread: Vec<Supply>,
}

/// Files of a project that were not read, with why and the fix (yak-graph spec SKIP-1).
#[derive(Debug, PartialEq)]
pub enum Skip {
    /// None of its files: git could not list them (yak-graph spec FACT-5).
    Whole(String),
    /// The files one reader takes.
    Part {
        /// The reader's name, or `BUILT_IN`.
        reader: String,
        /// Why, and the fix.
        line: String,
    },
}

/// A project's files, as the readers take them.
struct Listed {
    /// The whole list, from which the built-in reader takes what it reads.
    all: Listing,
    /// For each reader entry, in the hand-off file's order, the files whose extensions it takes.
    taken: Vec<Listing>,
}

/// Reads every project of the store, starting the reader programs it names in the folder given, the one
/// that holds the hand-off file (yak-graph spec READ-6). A git that cannot be started, or is too old,
/// stops the run.
pub fn read(store: &Store, home: &Path) -> Result<Vec<Read>, Stop> {
    git::usable()?;

    let mut built_in = BuiltIn;
    let mut externals: Vec<External<'_>> = store
        .readers
        .iter()
        .map(|entry| External::new(entry, home, Limits::STANDARD))
        .collect();
    let mut readers: Vec<&mut dyn Reader> = externals
        .iter_mut()
        .map(|external| external as &mut dyn Reader)
        .collect();

    Ok(read_with(store, &mut built_in, &mut readers))
}

/// Reads every project of the store with the readers given: the built-in one, and one for each of the
/// store's reader entries, in the entries' order.
fn read_with(store: &Store, built_in: &mut dyn Reader, readers: &mut [&mut dyn Reader]) -> Vec<Read> {
    let mut projects: Vec<&Project> = store.projects.iter().collect();

    // By UTF-8 bytes, so which projects a failure skips is the same on every run (yak-graph spec SKIP-3).
    projects.sort_by(|one, other| one.id.cmp(&other.id));

    let listed: Vec<Result<Listed, String>> = projects.iter().map(|project| listed(project, store)).collect();
    // The last project each reader takes, after which it is shut down; a reader no project needs is never
    // started.
    let last: Vec<Option<usize>> = (0..readers.len())
        .map(|reader| {
            listed.iter().rposition(|listed| {
                listed
                    .as_ref()
                    .is_ok_and(|listed| !listed.taken[reader].files.is_empty())
            })
        })
        .collect();
    let mut reads = Vec::with_capacity(projects.len());

    for (index, (project, listed)) in projects.iter().zip(listed).enumerate() {
        reads.push(match listed {
            Ok(listed) => read_project(project, store, &listed, built_in, readers),
            Err(line) => skipped_whole(project, store, line),
        });

        for (reader, last) in readers.iter_mut().zip(&last) {
            if *last == Some(index) {
                reader.finish();
            }
        }
    }

    reads
}

/// A project's files through git, the whole list and each reader entry's, or the line it is skipped with
/// when git cannot list them (yak-graph spec READ-4, FACT-5).
fn listed(project: &Project, store: &Store) -> Result<Listed, String> {
    let mut notices = Vec::new();
    let all = files::list(&project.root, &mut notices).map_err(|stop| stop.text().to_owned())?;
    let handed = HandOff {
        root: project.root.clone(),
        folders: project.folders.clone(),
        truncated: project.truncated,
        stacks: project.stacks.clone(),
    };
    let marks = marks::apply(&all.files, Some(&handed), &mut notices).map_err(|stop| stop.text().to_owned())?;
    let mut taken: Vec<Listing> = store.readers.iter().map(|_| Listing::default()).collect();

    for file in &all.files {
        // The built-in reader's files, the root's workspace list among them, are never another reader's
        // (yak-graph spec HO-2); a file declared data is not in the graph.
        if file.kind != Kind::Other || file.path == PNPM_LIST || marks.data.contains(&file.path) {
            continue;
        }

        if let Some(reader) = taker(&store.readers, &file.path) {
            taken[reader].files.push(file.clone());
        }
    }

    Ok(Listed { all, taken })
}

/// The reader entry that takes a file: the one with the longest extension its name ends with, letter case
/// aside (yak-graph spec READ-4).
fn taker(readers: &[store::Reader], path: &str) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();

    readers
        .iter()
        .enumerate()
        .flat_map(|(index, reader)| reader.extensions.iter().map(move |extension| (index, extension)))
        .filter(|(_, extension)| name.len() > extension.len() && name.ends_with(extension.as_str()))
        .max_by_key(|(_, extension)| extension.len())
        .map(|(index, _)| index)
}

/// Reads one project with each reader that takes files of it.
fn read_project(
    project: &Project,
    store: &Store,
    listed: &Listed,
    built_in: &mut dyn Reader,
    readers: &mut [&mut dyn Reader],
) -> Read {
    let mut read = Read {
        id: project.id.clone(),
        facts: Facts::default(),
        skips: Vec::new(),
        unread: Vec::new(),
    };
    let outcome = built_in.read(&Request {
        project,
        listing: &listed.all,
    });

    read.take(outcome, BUILT_IN, &BUILT_IN_SUPPLIES);

    for ((reader, entry), taken) in readers.iter_mut().zip(&store.readers).zip(&listed.taken) {
        if taken.files.is_empty() {
            continue;
        }

        let outcome = reader.read(&Request {
            project,
            listing: taken,
        });

        read.take(outcome, &entry.name, &entry.supplies);
    }

    read
}

/// A project none of whose files could be read: every reader's kinds of link end are unread.
fn skipped_whole(project: &Project, store: &Store, line: String) -> Read {
    let mut read = Read {
        id: project.id.clone(),
        facts: Facts::default(),
        skips: vec![Skip::Whole(line)],
        unread: Vec::new(),
    };

    read.not_read(&BUILT_IN_SUPPLIES);

    for entry in &store.readers {
        read.not_read(&entry.supplies);
    }

    read
}

impl Read {
    /// Takes in what one reader made of the project: its facts, or its skip with what its files supply.
    fn take(&mut self, outcome: Outcome, reader: &str, supplies: &[Supply]) {
        match outcome {
            Outcome::Read(facts) => {
                self.facts.files.extend(facts.files);
                self.facts.published.extend(facts.published);
                self.facts.dependencies.extend(facts.dependencies);
                self.facts.unparsed.extend(facts.unparsed);
            }
            Outcome::Skipped(line) => {
                self.skips.push(Skip::Part {
                    reader: reader.to_owned(),
                    line,
                });
                self.not_read(supplies);
            }
        }
    }

    /// Notes the kinds of link end that files not read would have supplied, each once.
    fn not_read(&mut self, supplies: &[Supply]) {
        for supply in supplies {
            if !self.unread.contains(supply) {
                self.unread.push(*supply);
            }
        }
    }
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- readers::run::
```

Expected: the four tests in `readers::run::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/readers.rs src/readers/run.rs src/readers/run src/git.rs src/packages.rs
git commit -m "feat(graph): read every project of a store with each reader"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-runner`.

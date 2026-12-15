# yak-graph Python 1: the analyzer side: implementation plan

**Goal:** the analyzer takes a Python reader's facts and links them: a reader may take files by name,
the protocol carries Python's kinds and fields, route and call rules gain the fields Flask, `FastAPI`,
`requests` and `fetch` need, and the links and the impact answer read them, so plan 2's reader has a
core ready for it.

**Architecture:** every change is in the analyzer and is tested with facts written in the tests; no
Python runs yet. The hand-off file gains a reader entry's file names, matched before extensions; the
reader protocol gains two symbol kinds, the ecosystem `python`, and optional fields on a target, a
reference, a receiver, an argument site and a published package. Route rules gain decorators only,
registrations and a methods argument; call rules a method argument and same origin. The linking reads
them, gains Flask's placeholders and the own-project-first match, lands a Python import on the
publishing project's module, and the impact walk marks a place reached through a use with several
candidates ambiguous. This is plan 1 of 3, its own pull request: plan 2 (the reader) and plan 3 (the
proof and the release) stack on it.

**Spec:** docs/specs/2026-12-06-yak-graph-python-reader-design.md

**Implements:** HOX-1, HOX-2, HOX-2a, HOX-3, PYF-1a, PYF-5, PYF-7, PYF-9, PKG-1, PKG-3, PKG-4, RT-1 to RT-6, CALL-2, CALL-3, LNK-1, LNK-2, LNK-3, TST-3

## Global constraints

- The analyzer's interface version stays 1 (VERS-1): the hand-off schema and the reader protocol only
  add. An analyzer from before refuses a rule field it does not have (RULE-15).
- A rule's data names every call, helper and client; the analyzer names none (RULE-1, RT-5).
- Package names are compared as PEP 503 normalises them: lower case, each run of `-`, `_` and `.` as
  one `-` (PKG-3).
- Every test uses made-up names and projects; no private name goes into a committed file.
- Gates run on the pinned toolchain, 1.100.0: `cargo fmt`, `cargo clippy --release --all-targets
  --locked -- -D warnings`, and the tests.

## The decisions this plan makes

1. **Eight tasks, by requirement:** file names (1), Python's facts in the protocol (2), the rule fields
   (3), route ends (4), call ends and the own-project match (5), Flask's placeholders (6), package
   landing (7), and candidates in the impact walk (8). PEP 503's comparison goes with task 2, where the
   ecosystem `python` first exists.
2. **The field names.** In the hand-off file: a reader entry's `fileNames`; an HTTP route rule's
   `decoratorsOnly`, and `registrations`, each `{ name, receiver, argument, replaces }`; a call entry's
   `methodArgument`, for both rule kinds, whose own `method` is then the method when the argument is
   absent; an HTTP call rule's `sameOrigin`. In the protocol: a hello's `fileNames`; the kinds `module`
   and `function`; the ecosystem `python`; a target's `module`; a reference's `candidates`; a receiver's
   `bound`; an argument site's `decorator`, held on the string use as `passed` is (plan 13's precedent);
   a published package's `modules`, as paths from the root. `interface` prints `"readerFeatures":
   ["fileNames", "python"]`.
3. **A file name that could name a file the analyzer's own reader takes** (`package.json`,
   `tsconfig*.json`, `jsconfig.json`, the pnpm list) stops the run, as two readers' names that could
   name one file do (HOX-2).
4. **A call's other arguments are found by the same line, symbol, call and receiver.** The reader gives
   every argument of a call the call's own line; plan 2's reader keeps that contract, and `routes.rs`'s
   module comment records it. A methods argument and a method argument both read this way.
5. **Identical route ends are kept once:** a receiver registered twice with the same prefix gives one end.
6. **A registration's prefix replaces the receiver's own only when the call gives one;** with none, the
   receiver keeps its own prefix.
7. **Same origin is a flag on a call end,** not printed in the links' JSON: it changes which routes a
   call matches, not what the call is.
8. **A call with no host** is a constant or a template with no scheme, no `//` host and no hole before
   its first constant `/` (the spec's Terms). It matches its own project's routes alone when the project
   declares any it matches.
9. **A spanning parameter** (`<path:p>`, `{p:path}`) is `Segment::Spanning`, written `{*}` in a path's
   text, and matches one or more of a call's segments. Paths otherwise still compare segment for segment.
10. **A Python import lands by the publisher's top-level module paths:** the import's first name is the
    last part of a module path (`src/shared` for `shared`), and the dotted name in the publisher is that
    path with `/` as `.` followed by the rest of the import (`src.shared.models.Item`). The longest
    declared name out to the module wins, else the package as a whole.
11. **A use with several candidates is the step `How::Candidate { others }`,** written `candidate` with
    the others' places in the JSON answer and "may reference the step before, one of several candidates
    with ..." in the text; with one candidate left it says "the one candidate the reader could not
    confirm". A use through an interface reached from such a use stays ambiguous.
12. **A changed `.py` file or `pyproject.toml` is part of the project's Python package** in the impact
    walk (IMP-7), as a `.cs` file is part of its `.csproj`'s.

## Review focus

- **The one-line contract on a call's arguments (decision 4):** a Python call written over several lines
  gives each argument its own line unless the reader says otherwise. No test here can catch a reader that
  breaks it; plan 2's reader tests pin it with a call split over lines.
- **A spanning parameter before other segments** (`files/<path:p>/raw`): the match tries every split, so
  several spanning parameters in one path cost more; `a_spanning_parameter_reaches_one_or_more_segments_of_a_calls_path`
  pins the one-spanning cases.
- **Same origin across languages (LNK-2):** a C# client's call has no same origin, so it keeps matching
  across projects; `links_a_same_origin_call_with_no_host_to_its_own_projects_route_alone_and_others_across_projects`
  checks a rule without it alongside.
- **Two dependencies whose publishers both hold one top-level module:** each dependency lands the import
  on its own publishers, so the import gets a landing from each. No test writes it.

### Task 1: a reader entry takes files by name

**Implements:** HOX-1, HOX-2, HOX-2a, HOX-3

**Test:** `cargo test --release --locked --bins -- hand_off:: readers:: && cargo test --release --locked --test cli`

**Files:**
- Modify: `src/hand_off/store.rs`
- Modify: `src/hand_off/store/tests.rs`
- Modify: `src/main.rs`
- Modify: `src/readers/external.rs`
- Modify: `src/readers/external/tests.rs`
- Modify: `src/readers/protocol.rs`
- Modify: `src/readers/protocol/tests.rs`
- Modify: `src/readers/run.rs`
- Modify: `src/readers/run/tests.rs`
- Modify: `tests/cli.test.rs`
- Modify: `tests/hand-off/hand-off-2.schema.json`
- Modify: `tests/reader/protocol.schema.json`

**Interfaces:**
- Consumes: `hand_off::store::Reader`, `readers::protocol::Hello`, `readers::run::taker`.
- Produces: `Reader::file_names: Vec<String>`, `store::names_file(given: &str, name: &str) -> bool`, `Hello::file_names: Vec<String>`, and `interface`'s `readerFeatures`.

A reader entry's `fileNames` are read and checked when the hand-off file is read, a file whose name an entry names goes to that reader before any that takes its extension, a reader's hello must list them, and `interface` says the analyzer reads them.

- [ ] **Step 1: Write the failing tests**

The store's tests give the document's Python reader file names and check the misshapen and overlapping ones; the run's, the external reader's and the protocol's tests check the taking and the hello; the schemas gain the field; and the CLI test expects `readerFeatures`.

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find

use serde_json::{Map, Value, json};

use super::{Project, Reader, Start, Store, Supply, checked, read};
use crate::hand_off::Stack;
use crate::hand_off::rules::{Kind, Mapped, Method, Name, Position, Route, Rule};

=======

use serde_json::{Map, Value, json};

use super::{Project, Reader, Start, Store, Supply, checked, names_file, read};
use crate::hand_off::Stack;
use crate::hand_off::rules::{Kind, Mapped, Method, Name, Position, Route, Rule};

>>>>>>> replace
<<<<<<< find
                "name": "python",
                "version": "0.0.0",
                "extensions": [".py"],
                "runtime": "Python 3",
                "supplies": ["route", "call", "procedure"],
                "unavailable": { "reason": "no reader exists yet for Python" }
=======
                "name": "python",
                "version": "0.0.0",
                "extensions": [".py"],
                "fileNames": ["pyproject.toml", "Requirements*.txt"],
                "runtime": "Python 3",
                "supplies": ["route", "call", "procedure"],
                "unavailable": { "reason": "no reader exists yet for Python" }
>>>>>>> replace
<<<<<<< find
                version: "0.1.0".to_owned(),
                // An extension is kept in lower case, since files are given to readers by it whatever its case.
                extensions: words(&[".cs", ".csproj", ".props"]),
                runtime: ".NET 10 runtime".to_owned(),
                supplies: vec![Supply::Route, Supply::Package],
                start: Start::Command {
=======
                version: "0.1.0".to_owned(),
                // An extension is kept in lower case, since files are given to readers by it whatever its case.
                extensions: words(&[".cs", ".csproj", ".props"]),
                file_names: Vec::new(),
                runtime: ".NET 10 runtime".to_owned(),
                supplies: vec![Supply::Route, Supply::Package],
                start: Start::Command {
>>>>>>> replace
<<<<<<< find
                name: "python".to_owned(),
                version: "0.0.0".to_owned(),
                extensions: words(&[".py"]),
                runtime: "Python 3".to_owned(),
                supplies: vec![Supply::Route, Supply::Call, Supply::Procedure],
                start: Start::Unavailable {
=======
                name: "python".to_owned(),
                version: "0.0.0".to_owned(),
                extensions: words(&[".py"]),
                // A file name is kept in lower case too.
                file_names: words(&["pyproject.toml", "requirements*.txt"]),
                runtime: "Python 3".to_owned(),
                supplies: vec![Supply::Route, Supply::Call, Supply::Procedure],
                start: Start::Unavailable {
>>>>>>> replace
<<<<<<< find
}

#[test]
fn checks_each_stacks_interface_version_and_declarations_as_a_checkouts_file_does() {
    let mut newer = document();
    let mut wrong = document();
=======
}

#[test]
fn stops_on_a_readers_file_names_that_are_misshapen_or_could_name_another_readers_file() {
    let misshapen = "in `readers[1]`, `fileNames[0]` must be a file's name with no `/`, `\\`, space, `?` or `[`, and \
                     at most one `*`";

    stops_with(&[
        (
            |handed| handed["readers"][1]["fileNames"] = json!("pyproject.toml"),
            "in `readers[1]`, `fileNames` must be a list of file names",
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["requirements/*.txt"]),
            misshapen,
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["*-*.txt"]),
            misshapen,
        ),
        (|handed| handed["readers"][1]["fileNames"] = json!(["*"]), misshapen),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["setup.cfg", "SETUP.CFG"]),
            "in `readers[1]`, `fileNames[1]` takes `setup.cfg` a second time",
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["Package.json"]),
            "the reader `python` names the file name `package.json`, which can name a file the analyzer's own \
             reader takes",
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["tsconfig.base.json"]),
            "the reader `python` names the file name `tsconfig.base.json`, which can name a file the analyzer's \
             own reader takes",
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["*-workspace.yaml"]),
            "the reader `python` names the file name `*-workspace.yaml`, which can name a file the analyzer's own \
             reader takes",
        ),
        (
            |handed| handed["readers"][1]["fileNames"] = json!(["gen*.ts"]),
            "the reader `python` names the file name `gen*.ts`, which can name a file the analyzer's own reader \
             takes",
        ),
        (
            // `*s` names `app.ts`.
            |handed| handed["readers"][1]["fileNames"] = json!(["*s"]),
            "the reader `python` names the file name `*s`, which can name a file the analyzer's own reader takes",
        ),
        (
            |handed| handed["readers"][0]["fileNames"] = json!(["requirements.txt"]),
            "the readers `csharp` and `python` name the file names `requirements.txt` and `requirements*.txt`, \
             which can name one file",
        ),
        (
            |handed| handed["readers"][0]["fileNames"] = json!(["Req*.txt"]),
            "the readers `csharp` and `python` name the file names `req*.txt` and `requirements*.txt`, which can \
             name one file",
        ),
        (
            |handed| handed["readers"][0]["fileNames"] = json!(["*-dev.txt"]),
            "the readers `csharp` and `python` name the file names `*-dev.txt` and `requirements*.txt`, which can \
             name one file",
        ),
    ]);
}

#[test]
fn keeps_file_names_that_cannot_name_one_file_and_one_that_names_another_readers_extension() {
    let mut handed = document();

    // `requirements*.txt` names files of an extension another reader takes, and the name wins (yak-graph
    // Python spec HOX-2); it and `constraints*.txt` start differently.
    handed["readers"][0]["extensions"] = json!([".cs", ".txt"]);
    handed["readers"][0]["fileNames"] = json!(["constraints*.txt", "setup.cfg"]);

    let store = checked(&handed, SHOWN).expect("the file can be used");

    assert_eq!(store.readers[0].file_names, words(&["constraints*.txt", "setup.cfg"]));
    assert!(accepted(&handed));
}

#[test]
fn a_file_name_with_a_star_names_each_name_with_its_start_and_its_end() {
    assert!(names_file("requirements*.txt", "requirements.txt"));
    assert!(names_file("requirements*.txt", "requirements-dev.txt"));
    assert!(names_file("pyproject.toml", "pyproject.toml"));
    // The start and the end may not share their letters: `ab*ba` does not name `aba`.
    assert!(!names_file("ab*ba", "aba"));
    assert!(!names_file("requirements*.txt", "requirements.in"));
    assert!(!names_file("pyproject.toml", "pyproject.toml.bak"));
}

#[test]
fn checks_each_stacks_interface_version_and_declarations_as_a_checkouts_file_does() {
    let mut newer = document();
    let mut wrong = document();
>>>>>>> replace
<<<<<<< find
        assert!(checked(&handed, SHOWN).is_ok(), "{name}");
    }

    let wrong: [(&str, Change); 11] = [
        ("a checkout's format", |handed| {
            handed["formatVersion"] = json!(1);
        }),
=======
        assert!(checked(&handed, SHOWN).is_ok(), "{name}");
    }

    let wrong: [(&str, Change); 12] = [
        ("a checkout's format", |handed| {
            handed["formatVersion"] = json!(1);
        }),
>>>>>>> replace
<<<<<<< find
        }),
        ("an extension with no dot", |handed| {
            handed["readers"][0]["extensions"] = json!(["cs"]);
        }),
        ("a supply the format does not name", |handed| {
            handed["readers"][0]["supplies"] = json!(["table"]);
=======
        }),
        ("an extension with no dot", |handed| {
            handed["readers"][0]["extensions"] = json!(["cs"]);
        }),
        ("a file name with two stars", |handed| {
            handed["readers"][0]["fileNames"] = json!(["*-*.txt"]);
        }),
        ("a supply the format does not name", |handed| {
            handed["readers"][0]["supplies"] = json!(["table"]);
>>>>>>> replace
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find
        name: "csharp".to_owned(),
        version: "1.0.0".to_owned(),
        extensions: vec![".cs".to_owned()],
        runtime: ".NET 10 runtime".to_owned(),
        supplies: vec![Supply::Route, Supply::Package],
        start: Start::Command {
=======
        name: "csharp".to_owned(),
        version: "1.0.0".to_owned(),
        extensions: vec![".cs".to_owned()],
        file_names: Vec::new(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: vec![Supply::Route, Supply::Package],
        start: Start::Command {
>>>>>>> replace
<<<<<<< find
}

#[test]
fn names_the_program_and_its_runtime_when_it_is_not_found() {
    let entry = entry(&["yak-analyzer-test-no-such-reader"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
=======
}

#[test]
fn refuses_a_reader_that_does_not_read_a_file_name_its_entry_gives_it() {
    let entry = store::Reader {
        file_names: vec!["pyproject.toml".to_owned(), "requirements*.txt".to_owned()],
        ..entry(&["csharp-reader"])
    };
    let (session, _) = played(|reader| {
        reader.hear();
        reader.say(
            r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"],"fileNames":["PyProject.toml"]}"#,
        );
        reader.hear_to_the_end();
    });
    let mut reader = external(&entry, session, Limits::STANDARD);

    assert_eq!(
        ask(&mut reader, &["src/Items.cs"]),
        Outcome::Skipped(format!(
            "the reader `csharp` cannot be used: it does not read `requirements*.txt`, which the hand-off file \
             gives it; {UPDATE}"
        ))
    );
}

#[test]
fn names_the_program_and_its_runtime_when_it_is_not_found() {
    let entry = entry(&["yak-analyzer-test-no-such-reader"]);
    let mut reader = External::new(&entry, &env::temp_dir(), Limits::STANDARD);
>>>>>>> replace
```

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find
#[test]
fn reads_the_readers_other_messages() {
    let lines = [
        r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"]}"#,
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
=======
#[test]
fn reads_the_readers_other_messages() {
    let lines = [
        r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"],"fileNames":["pyproject.toml"]}"#,
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
>>>>>>> replace
<<<<<<< find
                name: "csharp".to_owned(),
                version: "1.0.0".to_owned(),
                extensions: vec![".cs".to_owned()],
            })),
            Ok(Message::Unparsed(Unparsed {
                path: "src/Broken.cs".to_owned(),
=======
                name: "csharp".to_owned(),
                version: "1.0.0".to_owned(),
                extensions: vec![".cs".to_owned()],
                file_names: vec!["pyproject.toml".to_owned()],
            })),
            Ok(Message::Unparsed(Unparsed {
                path: "src/Broken.cs".to_owned(),
>>>>>>> replace
```

```rust edit path=src/readers/run/tests.rs
<<<<<<< find
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        extensions: extensions.iter().map(|extension| (*extension).to_owned()).collect(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: supplies.to_vec(),
        start: Start::Command {
=======
        name: name.to_owned(),
        version: "1.0.0".to_owned(),
        extensions: extensions.iter().map(|extension| (*extension).to_owned()).collect(),
        file_names: Vec::new(),
        runtime: ".NET 10 runtime".to_owned(),
        supplies: supplies.to_vec(),
        start: Start::Command {
>>>>>>> replace
<<<<<<< find
}

#[test]
fn reads_with_the_built_in_reader_and_passes_on_why_a_reader_cannot_be_started() {
    let web = Repository::new(
        "built-in",
=======
}

#[test]
fn gives_a_file_a_readers_file_names_name_to_that_reader_before_any_that_takes_its_extension() {
    let api = Repository::new(
        "takes-names",
        &[
            ("pyproject.toml", "[project]\nname = \"api\"\n"),
            ("requirements.txt", "flask\n"),
            ("deploy/Requirements-Dev.TXT", "pytest\n"),
            ("Cargo.toml", "[package]\n"),
            ("notes.txt", "notes"),
            ("app.py", "print('api')\n"),
        ],
    );
    let python = store::Reader {
        file_names: vec!["pyproject.toml".to_owned(), "requirements*.txt".to_owned()],
        ..entry("python", &[".py"], &[])
    };
    let store = store(
        vec![project("acme/api", api.0.clone())],
        vec![entry("text", &[".txt", ".toml"], &[]), python],
    );
    let mut built_in = Fake::new(nothing);
    let mut readers: Vec<Fake> = (0..2).map(|_| Fake::new(nothing)).collect();

    {
        let mut asked: Vec<&mut dyn Reader> = readers.iter_mut().map(|reader| reader as &mut dyn Reader).collect();

        read_with(&store, &mut built_in, &mut asked);
    }

    // A name is compared letter case aside, and wins over an extension another entry takes (yak-graph
    // Python spec HOX-1).
    assert_eq!(
        readers.iter().map(|reader| reader.asked.clone()).collect::<Vec<_>>(),
        [
            vec![asked("acme/api", &["Cargo.toml", "notes.txt"])],
            vec![asked(
                "acme/api",
                &[
                    "app.py",
                    "deploy/Requirements-Dev.TXT",
                    "pyproject.toml",
                    "requirements.txt"
                ]
            )],
        ]
    );
}

#[test]
fn reads_with_the_built_in_reader_and_passes_on_why_a_reader_cannot_be_started() {
    let web = Repository::new(
        "built-in",
>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1,2],\
         \"interfaceVersion\":1,\"readerProtocols\":[1],\
         \"ruleKinds\":[\"httpRoute\",\"httpCall\",\"dispatch\",\"procedure\"]}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
=======
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1,2],\
         \"interfaceVersion\":1,\"readerFeatures\":[\"fileNames\"],\"readerProtocols\":[1],\
         \"ruleKinds\":[\"httpRoute\",\"httpCall\",\"dispatch\",\"procedure\"]}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-2.schema.json
<<<<<<< find
          "uniqueItems": true,
          "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" },
          "description": "The extensions of the files the reader takes, compared without regard to letter case. No two readers take one, and none takes one the analyzer's own reader takes."
        },
        "runtime": {
          "$ref": "#/$defs/text",
=======
          "uniqueItems": true,
          "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" },
          "description": "The extensions of the files the reader takes, compared without regard to letter case. No two readers take one, and none takes one the analyzer's own reader takes."
        },
        "fileNames": {
          "type": "array",
          "uniqueItems": true,
          "items": { "type": "string", "pattern": "^[^/\\\\\\s?\\[*]*(\\*[^/\\\\\\s?\\[*]*)?$", "not": { "enum": ["", "*"] } },
          "description": "The names of the files the reader takes besides those of its extensions, each exact or with one `*` standing for any characters, compared with a file's last path part without regard to letter case. A file one of them names goes to this reader even when another takes its extension. No two readers' names can name one file, and none can name a file the analyzer's own reader takes. An analyzer whose `interface` lists `fileNames` among its `readerFeatures` reads them."
        },
        "runtime": {
          "$ref": "#/$defs/text",
>>>>>>> replace
```

```json edit path=tests/reader/protocol.schema.json
<<<<<<< find
        "protocols": { "type": "array", "minItems": 1, "items": { "type": "integer", "minimum": 1 } },
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/text" },
        "extensions": { "type": "array", "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" } }
      },
      "required": ["type", "protocols", "name", "version", "extensions"],
      "additionalProperties": false
=======
        "protocols": { "type": "array", "minItems": 1, "items": { "type": "integer", "minimum": 1 } },
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/text" },
        "extensions": { "type": "array", "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" } },
        "fileNames": { "type": "array", "items": { "$ref": "#/$defs/text" } }
      },
      "required": ["type", "protocols", "name", "version", "extensions"],
      "additionalProperties": false
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- hand_off:: readers:: && cargo test --release --locked --test cli
```

Expected: the build fails: `Reader` has no field `file_names` and `names_file` is not found.

- [ ] **Step 3: Write the code**

The store reads and checks the names; `taker` tries file names before extensions; the hello reads `fileNames`; the external reader checks both lists; `interface` prints the features.

```rust edit path=src/hand_off/store.rs
<<<<<<< find
};
use crate::declarations;
use crate::files::{DECLARATION_ENDINGS, SCRIPT_ENDINGS};
use crate::stop::Stop;

/// The endings the built-in reader takes besides a script's and a type declaration's, which no reader
/// entry may name (yak-graph spec HO-2).
const PAGE_ENDINGS: [&str; 3] = [".vue", ".mdx", ".html"];

/// The words for what a reader's files supply, in the order the format lists them (yak-graph spec
/// LINK-6).
=======
};
use crate::declarations;
use crate::files::{DECLARATION_ENDINGS, SCRIPT_ENDINGS};
use crate::packages::PNPM_LIST;
use crate::stop::Stop;

/// The endings the built-in reader takes besides a script's and a type declaration's, which no reader
/// entry may name (yak-graph spec HO-2).
const PAGE_ENDINGS: [&str; 3] = [".vue", ".mdx", ".html"];

/// The file names the built-in reader takes, as a reader entry's file names are written, which no reader
/// entry's file names may match (yak-graph Python spec HOX-2).
const BUILT_IN_NAMES: [&str; 4] = ["package.json", "tsconfig*.json", "jsconfig.json", PNPM_LIST];

/// The words for what a reader's files supply, in the order the format lists them (yak-graph spec
/// LINK-6).
>>>>>>> replace
<<<<<<< find
    pub version: String,
    /// The extensions of the files it takes, in lower case.
    pub extensions: Vec<String>,
    /// The runtime it needs, as a person names it.
    pub runtime: String,
    /// The kinds of link end its files supply.
=======
    pub version: String,
    /// The extensions of the files it takes, in lower case.
    pub extensions: Vec<String>,
    /// The names of the files it takes besides, each exact or with one `*`, in lower case (yak-graph Python
    /// spec HOX-1).
    pub file_names: Vec<String>,
    /// The runtime it needs, as a person names it.
    pub runtime: String,
    /// The kinds of link end its files supply.
>>>>>>> replace
<<<<<<< find
            name: text(reader, "name").map_err(within)?,
            version: text(reader, "version").map_err(within)?,
            extensions: extensions(reader).map_err(within)?,
            runtime: text(reader, "runtime").map_err(within)?,
            supplies: supplies(reader).map_err(within)?,
            start: start(reader).map_err(within)?,
=======
            name: text(reader, "name").map_err(within)?,
            version: text(reader, "version").map_err(within)?,
            extensions: extensions(reader).map_err(within)?,
            file_names: file_names(reader).map_err(within)?,
            runtime: text(reader, "runtime").map_err(within)?,
            supplies: supplies(reader).map_err(within)?,
            start: start(reader).map_err(within)?,
>>>>>>> replace
<<<<<<< find
/// Whether text is an extension: `.` and a name with no `/`, `\` or white space.
fn is_extension(text: &str) -> bool {
    text.len() > 1 && text.starts_with('.') && !text.contains(['/', '\\']) && !text.chars().any(char::is_whitespace)
}

/// What a reader's files supply, each word once.
=======
/// Whether text is an extension: `.` and a name with no `/`, `\` or white space.
fn is_extension(text: &str) -> bool {
    text.len() > 1 && text.starts_with('.') && !text.contains(['/', '\\']) && !text.chars().any(char::is_whitespace)
}

/// A reader's file names, which it may leave out: each a file's name, or one with a `*` in it, kept in
/// lower case, none twice (yak-graph Python spec HOX-1).
fn file_names(reader: &Map<String, Value>) -> Result<Vec<String>, String> {
    let Some(listed) = reader.get("fileNames") else {
        return Ok(Vec::new());
    };
    let listed = listed
        .as_array()
        .ok_or_else(|| "`fileNames` must be a list of file names".to_owned())?;
    let mut names: Vec<String> = Vec::with_capacity(listed.len());

    for (index, name) in listed.iter().enumerate() {
        let name = name
            .as_str()
            .filter(|name| is_file_name(name))
            .map(str::to_lowercase)
            .ok_or_else(|| {
                format!(
                    "`fileNames[{index}]` must be a file's name with no `/`, `\\`, space, `?` or `[`, and at most \
                     one `*`"
                )
            })?;

        if names.contains(&name) {
            return Err(format!("`fileNames[{index}]` takes `{name}` a second time"));
        }

        names.push(name);
    }

    Ok(names)
}

/// Whether text is a file name a reader entry may give: not empty and not only a `*`, with no `/`, `\`,
/// white space, `?` or `[`, and at most one `*`.
fn is_file_name(text: &str) -> bool {
    !text.is_empty()
        && text != "*"
        && !text.contains(['/', '\\', '?', '['])
        && !text.chars().any(char::is_whitespace)
        && text.matches('*').count() <= 1
}

/// Whether a file's name, in lower case, is one a reader entry's file name gives: the same name, or, for
/// a name with a `*`, one that starts with what is before it and ends with what is after it (yak-graph
/// Python spec HOX-1).
pub fn names_file(given: &str, name: &str) -> bool {
    match given.split_once('*') {
        Some((start, end)) => name.len() >= start.len() + end.len() && name.starts_with(start) && name.ends_with(end),
        None => given == name,
    }
}

/// Whether two file names a reader entry gives could both match one file's name, each in lower case: two
/// exact names that are the same, an exact name the other matches, or two names with a `*` whose starts
/// agree and whose ends agree, one starting or ending the other (yak-graph Python spec HOX-2).
fn overlap(one: &str, other: &str) -> bool {
    match (one.split_once('*'), other.split_once('*')) {
        (None, None) => one == other,
        (None, Some(_)) => names_file(other, one),
        (Some(_), None) => names_file(one, other),
        (Some((one_start, one_end)), Some((other_start, other_end))) => {
            (one_start.starts_with(other_start) || other_start.starts_with(one_start))
                && (one_end.ends_with(other_end) || other_end.ends_with(one_end))
        }
    }
}

/// Whether a file name a reader entry gives could match a file whose name ends with the ending given: an
/// exact name that ends with it, or a name with a `*` whose end ends with it or ends it.
fn ends_with(given: &str, ending: &str) -> bool {
    match given.split_once('*') {
        Some((_, end)) => end.ends_with(ending) || ending.ends_with(end),
        None => given.ends_with(ending),
    }
}

/// What a reader's files supply, each word once.
>>>>>>> replace
<<<<<<< find
    }
}

/// Refuses two projects with one id, a reader naming an extension the built-in reader takes, and two
/// readers taking one extension (yak-graph spec HO-2, HO-3).
fn distinct(projects: &[Listed<'_>], readers: &[Reader]) -> Result<(), String> {
    let mut ids = BTreeSet::new();

=======
    }
}

/// Refuses two projects with one id, a reader naming an extension or a file name the built-in reader
/// takes, two readers taking one extension, and two readers' file names that could match one file
/// (yak-graph spec HO-2, HO-3; yak-graph Python spec HOX-2).
fn distinct(projects: &[Listed<'_>], readers: &[Reader]) -> Result<(), String> {
    let mut ids = BTreeSet::new();

>>>>>>> replace
<<<<<<< find
        }
    }

    Ok(())
}

=======
        }
    }

    let mut named: Vec<(&str, &str)> = Vec::new();

    for reader in readers {
        for name in &reader.file_names {
            let built_in = BUILT_IN_NAMES.iter().any(|built_in| overlap(name, built_in))
                || SCRIPT_ENDINGS
                    .iter()
                    .chain(&DECLARATION_ENDINGS)
                    .chain(&PAGE_ENDINGS)
                    .any(|ending| ends_with(name, ending));

            if built_in {
                return Err(format!(
                    "the reader `{}` names the file name `{name}`, which can name a file the analyzer's own reader \
                     takes",
                    reader.name
                ));
            }

            if let Some((other, given)) = named.iter().find(|(_, given)| overlap(name, given)) {
                return Err(format!(
                    "the readers `{other}` and `{}` name the file names `{given}` and `{name}`, which can name one \
                     file",
                    reader.name
                ));
            }

            named.push((&reader.name, name));
        }
    }

    Ok(())
}

>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
/// yak-graph spec HO-1, VERS-1).
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
/// (dead-code spec LIFE-3). It is reserved, and the system gives it memory only as it is used.
=======
/// yak-graph spec HO-1, VERS-1).
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// What the analyzer reads that yak checks for before it hands a reader's entry over: a reader entry's
/// file names (yak-graph Python spec HOX-3).
const READER_FEATURES: [&str; 1] = ["fileNames"];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
/// (dead-code spec LIFE-3). It is reserved, and the system gives it memory only as it is used.
>>>>>>> replace
<<<<<<< find
                    "declarationKeys": declarations::names(),
                    "handOffFormats": HAND_OFF_FORMATS,
                    "interfaceVersion": INTERFACE_VERSION,
                    "readerProtocols": [readers::protocol::VERSION],
                    "ruleKinds": hand_off::rules::KINDS,
                })
=======
                    "declarationKeys": declarations::names(),
                    "handOffFormats": HAND_OFF_FORMATS,
                    "interfaceVersion": INTERFACE_VERSION,
                    "readerFeatures": READER_FEATURES,
                    "readerProtocols": [readers::protocol::VERSION],
                    "ruleKinds": hand_off::rules::KINDS,
                })
>>>>>>> replace
```

```rust edit path=src/readers/external.rs
<<<<<<< find
        let read: Vec<String> = hello
            .extensions
            .iter()
            .map(|extension| extension.to_lowercase())
            .collect();

        match entry.extensions.iter().find(|extension| !read.contains(extension)) {
            Some(missing) => Err(format!(
                "it does not read `{missing}`, which the hand-off file gives it"
            )),
=======
        let read: Vec<String> = hello
            .extensions
            .iter()
            .chain(&hello.file_names)
            .map(|given| given.to_lowercase())
            .collect();

        match entry
            .extensions
            .iter()
            .chain(&entry.file_names)
            .find(|given| !read.contains(given))
        {
            Some(missing) => Err(format!(
                "it does not read `{missing}`, which the hand-off file gives it"
            )),
>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
    pub version: String,
    /// The extensions it reads, as it writes them.
    pub extensions: Vec<String>,
}

/// The analyzer's `hello`, which gives the protocol version it speaks.
=======
    pub version: String,
    /// The extensions it reads, as it writes them.
    pub extensions: Vec<String>,
    /// The names of the files it reads besides, as it writes them (yak-graph Python spec HOX-2a).
    pub file_names: Vec<String>,
}

/// The analyzer's `hello`, which gives the protocol version it speaks.
>>>>>>> replace
<<<<<<< find
        name: text(fields, "name")?,
        version: text(fields, "version")?,
        extensions: texts(fields, "extensions")?,
    })
}

=======
        name: text(fields, "name")?,
        version: text(fields, "version")?,
        extensions: texts(fields, "extensions")?,
        file_names: texts(fields, "fileNames")?,
    })
}

>>>>>>> replace
```

```rust edit path=src/readers/run.rs
<<<<<<< find
//!
//! The built-in reader takes every file the existing reading takes, with each `package.json`, tsconfig and
//! the root's workspace list, which no other reader is given. Every other file goes to the reader entry
//! with the longest extension its name ends with, letter case aside; a file no entry takes, or one the
//! declarations mark as data, is not in the graph. A project whose files git cannot list is skipped whole;
//! a reader that cannot read a project skips the files it takes, and the project is skipped in part.

#[cfg(test)]
mod tests;
=======
//!
//! The built-in reader takes every file the existing reading takes, with each `package.json`, tsconfig and
//! the root's workspace list, which no other reader is given. Every other file goes to the reader entry
//! one of whose file names names it, else to the one with the longest extension its name ends with, letter
//! case aside; a file no entry takes, or one the declarations mark as data, is not in the graph. A project
//! whose files git cannot list is skipped whole; a reader that cannot read a project skips the files it
//! takes, and the project is skipped in part.

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
    Ok(Listed { all, taken })
}

/// The reader entry that takes a file: the one with the longest extension its name ends with, letter case
/// aside (yak-graph spec READ-4).
fn taker(readers: &[store::Reader], path: &str) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();

    readers
        .iter()
=======
    Ok(Listed { all, taken })
}

/// The reader entry that takes a file: the one one of whose file names names it, else the one with the
/// longest extension its name ends with, letter case aside (yak-graph spec READ-4; yak-graph Python spec
/// HOX-1).
fn taker(readers: &[store::Reader], path: &str) -> Option<usize> {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();

    if let Some(index) = readers
        .iter()
        .position(|reader| reader.file_names.iter().any(|given| store::names_file(given, &name)))
    {
        return Some(index);
    }

    readers
        .iter()
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- hand_off:: readers:: && cargo test --release --locked --test cli
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the five new tests among them, and the CLI's `interface` test; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/hand_off/store.rs src/hand_off/store/tests.rs src/main.rs src/readers/external.rs src/readers/external/tests.rs src/readers/protocol.rs src/readers/protocol/tests.rs src/readers/run.rs src/readers/run/tests.rs tests/cli.test.rs tests/hand-off/hand-off-2.schema.json tests/reader/protocol.schema.json
git commit -m "feat(hand-off): let a reader entry take files by name"
```

Expected: one commit, the hooks passing.

### Task 2: Python's facts in the reader protocol

**Implements:** PYF-1a, PYF-5, PYF-7, PYF-9, PKG-1, PKG-3

**Test:** `cargo test --release --locked --bins && cargo test --release --locked --test cli`

**Files:**
- Modify: `src/facts.rs`
- Modify: `src/impact/possible/tests.rs`
- Modify: `src/impact/tests.rs`
- Modify: `src/imports/tests.rs`
- Modify: `src/linking/calls/tests.rs`
- Modify: `src/linking/dispatch/tests.rs`
- Modify: `src/linking/json.rs`
- Modify: `src/linking/names/tests.rs`
- Modify: `src/linking/packages.rs`
- Modify: `src/linking/packages/tests.rs`
- Modify: `src/linking/procedures/tests.rs`
- Modify: `src/linking/routes/tests.rs`
- Modify: `src/linking/sample.rs`
- Modify: `src/linking/tests.rs`
- Modify: `src/main.rs`
- Modify: `src/readers/built_in.rs`
- Modify: `src/readers/built_in/tests.rs`
- Modify: `src/readers/external/tests.rs`
- Modify: `src/readers/protocol.rs`
- Modify: `src/readers/protocol/tests.rs`
- Modify: `src/store_reading.rs`
- Modify: `src/store_reading/tests.rs`
- Modify: `src/strings.rs`
- Modify: `src/strings/tests.rs`
- Modify: `tests/cli.test.rs`
- Modify: `tests/reader/protocol.schema.json`

**Interfaces:**
- Consumes: `facts::{SymbolKind, Ecosystem, Target, Reference, Receiver, StringUse, Published}`, `readers::protocol`.
- Produces: `SymbolKind::{Module, Function}`, `Ecosystem::Python`, `Target::module`, `Reference::candidates`, `Receiver::bound`, `StringUse::decorator`, `Published::modules`, and PEP 503's comparison in `linking::packages::same_name`.

The facts and the protocol gain what a Python reader reports. Every literal of a changed struct gains the new field's empty value, and a use of a module outside the project or with several candidates is not counted as unresolved.

- [ ] **Step 1: Write the failing tests**

The protocol's tests read a Python file's and a package's new fields and refuse a decorator that is not true or false; the store reading's test counts no external module use or candidate use; the packages test links by the normalised name; the other test files gain the new fields in their literals.

```rust edit path=src/impact/possible/tests.rs
<<<<<<< find
                    to: resolved("repository.GetItem", "Acme.Api.Items.ItemRepository.GetItem"),
                    call: None,
                    line: 7,
                }],
                strings: vec![string(
                    "Acme.Api.Items.Endpoints.Map",
=======
                    to: resolved("repository.GetItem", "Acme.Api.Items.ItemRepository.GetItem"),
                    call: None,
                    line: 7,
                    candidates: Vec::new(),
                }],
                strings: vec![string(
                    "Acme.Api.Items.Endpoints.Map",
>>>>>>> replace
```

```rust edit path=src/impact/tests.rs
<<<<<<< find
        to,
        call: None,
        line,
    }
}

=======
        to,
        call: None,
        line,
        candidates: Vec::new(),
    }
}

>>>>>>> replace
```

```rust edit path=src/imports/tests.rs
<<<<<<< find
                arity: 0,
                package: None,
                subpath: None,
            },
            position: Position::Index(position),
            receiver: None,
=======
                arity: 0,
                package: None,
                subpath: None,
                module: None,
            },
            position: Position::Index(position),
            receiver: None,
>>>>>>> replace
```

```rust edit path=src/linking/calls/tests.rs
<<<<<<< find
    };
    let result = |line: u32, made_by: Option<Helper>| StringUse {
        helper: made_by,
        ..string("load", Value::Unknown, Site::Argument(get()), line)
    };
    let given = |value: Value, call: &str, position: u32, line: u32, to: Argument| StringUse {
        passed: Some(to),
        ..string("load", value, argument(unresolved(call, &[]), position), line)
    };
    let facts = Facts {
=======
    };
    let result = |line: u32, made_by: Option<Helper>| StringUse {
        helper: made_by,
        decorator: false,
        ..string("load", Value::Unknown, Site::Argument(get()), line)
    };
    let given = |value: Value, call: &str, position: u32, line: u32, to: Argument| StringUse {
        passed: Some(to),
        decorator: false,
        ..string("load", value, argument(unresolved(call, &[]), position), line)
    };
    let facts = Facts {
>>>>>>> replace
<<<<<<< find
        call: unresolved("client.extend", &[]),
        strings: Vec::new(),
        outer: None,
    }));
    let facts = Facts {
        files: vec![File {
=======
        call: unresolved("client.extend", &[]),
        strings: Vec::new(),
        outer: None,
        bound: None,
    }));
    let facts = Facts {
        files: vec![File {
>>>>>>> replace
```

```rust edit path=src/linking/dispatch/tests.rs
<<<<<<< find
                        receiver: None,
                    }),
                    line: 8,
                }],
                ..file("Items/GetItemEndpoint.cs")
            },
=======
                        receiver: None,
                    }),
                    line: 8,
                    candidates: Vec::new(),
                }],
                ..file("Items/GetItemEndpoint.cs")
            },
>>>>>>> replace
<<<<<<< find
                    to: query(),
                    call: None,
                    line: 12,
                }],
                ..file("Tests/GetItemTests.cs")
            },
=======
                    to: query(),
                    call: None,
                    line: 12,
                    candidates: Vec::new(),
                }],
                ..file("Tests/GetItemTests.cs")
            },
>>>>>>> replace
```

```rust edit path=src/linking/names/tests.rs
<<<<<<< find
        call,
        strings: Vec::new(),
        outer,
    };
    let extend = on(unresolved("client.extend", &[]), None);
    let post = unresolved("post", &[]);
=======
        call,
        strings: Vec::new(),
        outer,
        bound: None,
    };
    let extend = on(unresolved("client.extend", &[]), None);
    let post = unresolved("post", &[]);
>>>>>>> replace
```

```rust edit path=src/linking/packages/tests.rs
<<<<<<< find
        file: file.to_owned(),
        line,
        entries: Vec::new(),
    }
}

=======
        file: file.to_owned(),
        line,
        entries: Vec::new(),
        modules: Vec::new(),
    }
}

>>>>>>> replace
<<<<<<< find
}

#[test]
fn marks_a_dependency_ambiguous_when_two_projects_publish_its_name() {
    let (web, ui, next) = (web(), ui("1.4.0"), ui("2.0.0"));
    let graph = link(&[
=======
}

#[test]
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalises() {
    let app = Facts {
        dependencies: vec![
            dependency(Ecosystem::Python, "Acme_Shared.Models", ">=1.0", "requirements.txt", 3),
            // An npm package of the same name is another package.
            dependency(Ecosystem::Npm, "acme-shared-models", "^1.0.0", "package.json", 4),
        ],
        ..Facts::default()
    };
    let shared = Facts {
        published: vec![published(
            Ecosystem::Python,
            "acme--shared-models",
            "1.2.0",
            "pyproject.toml",
            2,
        )],
        ..Facts::default()
    };
    let graph = link(&[project("acme/app", &[], &app), project("acme/shared", &[], &shared)]);

    assert_eq!(
        graph.links,
        vec![Link {
            from: place("acme/app", "requirements.txt", None, 3),
            to: place("acme/shared", "pyproject.toml", None, 2),
            kind: package(">=1.0", "1.2.0"),
            state: State::Exact,
        }]
    );
    assert_eq!(graph.unmatched.len(), 1);
    assert_eq!(graph.unmatched[0].end.place, place("acme/app", "package.json", None, 4));
}

#[test]
fn marks_a_dependency_ambiguous_when_two_projects_publish_its_name() {
    let (web, ui, next) = (web(), ui("1.4.0"), ui("2.0.0"));
    let graph = link(&[
>>>>>>> replace
<<<<<<< find
        },
        call: None,
        line,
    };
    let client = Facts {
        files: vec![File {
=======
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let client = Facts {
        files: vec![File {
>>>>>>> replace
<<<<<<< find
        },
        call: None,
        line,
    };
    let export = |path: &str, name: &str, line: u32| Declaration {
        kind: SymbolKind::Export,
=======
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let export = |path: &str, name: &str, line: u32| Declaration {
        kind: SymbolKind::Export,
>>>>>>> replace
<<<<<<< find
                ),
                entry("./button", "src/button.ts", &[("Button", "src/button.ts.Button")]),
            ],
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
=======
                ),
                entry("./button", "src/button.ts", &[("Button", "src/button.ts.Button")]),
            ],
            modules: Vec::new(),
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
>>>>>>> replace
<<<<<<< find
                },
                call: None,
                line: 3,
            }],
            ..file("src/app.ts")
        }],
=======
                },
                call: None,
                line: 3,
                candidates: Vec::new(),
            }],
            ..file("src/app.ts")
        }],
>>>>>>> replace
<<<<<<< find
                ],
                passes: true,
            }],
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
=======
                ],
                passes: true,
            }],
            modules: Vec::new(),
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
>>>>>>> replace
<<<<<<< find
                },
                call: None,
                line: 14,
            }],
            ..file("Client/Loader.cs")
        }],
=======
                },
                call: None,
                line: 14,
                candidates: Vec::new(),
            }],
            ..file("Client/Loader.cs")
        }],
>>>>>>> replace
<<<<<<< find
                },
                call: None,
                line: 15,
            }],
            ..file("Client/Loader.cs")
        }],
=======
                },
                call: None,
                line: 15,
                candidates: Vec::new(),
            }],
            ..file("Client/Loader.cs")
        }],
>>>>>>> replace
```

```rust edit path=src/linking/procedures/tests.rs
<<<<<<< find
        to: unresolved("CommandType.StoredProcedure", &["System", "System.Data"]),
        call: None,
        line,
    };
    let run = |value: Value, line: u32| {
        string(
=======
        to: unresolved("CommandType.StoredProcedure", &["System", "System.Data"]),
        call: None,
        line,
        candidates: Vec::new(),
    };
    let run = |value: Value, line: u32| {
        string(
>>>>>>> replace
```

```rust edit path=src/linking/routes/tests.rs
<<<<<<< find
        call: unresolved(call, &[]),
        strings,
        outer,
    })
}

=======
        call: unresolved(call, &[]),
        strings,
        outer,
        bound: None,
    })
}

>>>>>>> replace
```

```rust edit path=src/linking/tests.rs
<<<<<<< find
                value: constant("v1"),
            }],
            outer: None,
        })
    });

=======
                value: constant("v1"),
            }],
            outer: None,
            bound: None,
        })
    });

>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find
        to,
        call: None,
        line,
    }
}

=======
        to,
        call: None,
        line,
        candidates: Vec::new(),
    }
}

>>>>>>> replace
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
        arity: 0,
        package: package.map(str::to_owned),
        subpath: None,
    }
}

=======
        arity: 0,
        package: package.map(str::to_owned),
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
        line,
        passed: None,
        helper: None,
    };

    assert_eq!(
=======
        line,
        passed: None,
        helper: None,
        decorator: false,
    };

    assert_eq!(
>>>>>>> replace
<<<<<<< find
            file: "package.json".to_owned(),
            line: 2,
            entries: Vec::new(),
        }]
    );
    assert_eq!(
=======
            file: "package.json".to_owned(),
            line: 2,
            entries: Vec::new(),
            modules: Vec::new(),
        }]
    );
    assert_eq!(
>>>>>>> replace
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
=======
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
                modules: Vec::new(),
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
>>>>>>> replace
```

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
                        value: Value::Constant("/v1".to_owned()),
                    }],
                    outer: None,
                })),
            }),
            line: 4,
            passed: None,
            helper: None,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
=======
                        value: Value::Constant("/v1".to_owned()),
                    }],
                    outer: None,
                    bound: None,
                })),
            }),
            line: 4,
            passed: None,
            helper: None,
            decorator: false,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
>>>>>>> replace
<<<<<<< find
            line: 2,
            passed: None,
            helper: None,
        },
        StringUse {
            within: Some("Api.Items.Get".to_owned()),
=======
            line: 2,
            passed: None,
            helper: None,
            decorator: false,
        },
        StringUse {
            within: Some("Api.Items.Get".to_owned()),
>>>>>>> replace
<<<<<<< find
            line: 7,
            passed: None,
            helper: None,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
=======
            line: 7,
            passed: None,
            helper: None,
            decorator: false,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
>>>>>>> replace
<<<<<<< find
            line: 8,
            passed: None,
            helper: None,
        },
    ]
}
=======
            line: 8,
            passed: None,
            helper: None,
            decorator: false,
        },
    ]
}
>>>>>>> replace
<<<<<<< find
                    receiver: None,
                }),
                line: 6,
            }],
            strings: strings_of_items(),
            relations: vec![Relation {
=======
                    receiver: None,
                }),
                line: 6,
                candidates: Vec::new(),
            }],
            strings: strings_of_items(),
            relations: vec![Relation {
>>>>>>> replace
<<<<<<< find
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
=======
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
                modules: Vec::new(),
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
>>>>>>> replace
<<<<<<< find
            Err("`goodbye` is not a message of protocol version 1".to_owned()),
            Err("in a `hello` message, `protocols` must be a list of at least one whole number".to_owned()),
            Err(
                "in a `file` message, in `declarations[0]`, `kind` must be `type`, `member`, `procedure`, `object` \
                 or `export`"
                    .to_owned()
            ),
            Err("in a `file` message, in `references[0]`, in `to`, `name` must be text that is not empty".to_owned()),
=======
            Err("`goodbye` is not a message of protocol version 1".to_owned()),
            Err("in a `hello` message, `protocols` must be a list of at least one whole number".to_owned()),
            Err(
                "in a `file` message, in `declarations[0]`, `kind` must be `type`, `member`, `procedure`, `object`, \
                 `export`, `module` or `function`"
                    .to_owned()
            ),
            Err("in a `file` message, in `references[0]`, in `to`, `name` must be text that is not empty".to_owned()),
>>>>>>> replace
<<<<<<< find
                 `assigned` and `declared`"
                    .to_owned()
            ),
            Err("in a `published` message, `ecosystem` must be `npm` or `nuget`".to_owned()),
            Err("in a `dependency` message, `line` must be a whole number from 1".to_owned()),
        ]
    );
}

=======
                 `assigned` and `declared`"
                    .to_owned()
            ),
            Err("in a `published` message, `ecosystem` must be `npm`, `nuget` or `python`".to_owned()),
            Err("in a `dependency` message, `line` must be a whole number from 1".to_owned()),
        ]
    );
}

#[test]
fn reads_a_python_files_modules_functions_candidates_bound_receivers_and_decorators() {
    let line = concat!(
        r#"{"type":"file","path":"app/views.py","#,
        r#""declarations":[{"kind":"module","name":"app.views","line":1},"#,
        r#"{"kind":"function","name":"show","within":"app.views","line":5}],"#,
        r#""references":[{"within":"app.views.show","to":{"name":"save"},"line":6,"#,
        r#""candidates":["app.models.Item.save","app.models.User.save"]},"#,
        r#"{"within":"app.views.show","to":{"name":"shared.models.Foo.save","module":"shared.models"},"line":7}],"#,
        r#""strings":[{"within":"app.views.show","value":"/items","site":{"argument":{"call":{"name":"route"},"#,
        r#""position":0,"receiver":{"call":{"name":"flask.Blueprint"},"strings":[],"bound":"app.views.bp"},"#,
        r#""decorator":true}},"line":4}]}"#
    );

    assert!(valid(line));
    assert_eq!(
        message(line),
        Ok(Message::File(File {
            path: "app/views.py".to_owned(),
            declarations: vec![
                Declaration {
                    kind: SymbolKind::Module,
                    name: "app.views".to_owned(),
                    namespace: None,
                    within: None,
                    arity: 0,
                    line: 1,
                },
                Declaration {
                    kind: SymbolKind::Function,
                    name: "show".to_owned(),
                    namespace: None,
                    within: Some("app.views".to_owned()),
                    arity: 0,
                    line: 5,
                },
            ],
            references: vec![
                Reference {
                    within: Some("app.views.show".to_owned()),
                    to: named("save"),
                    call: None,
                    line: 6,
                    candidates: vec!["app.models.Item.save".to_owned(), "app.models.User.save".to_owned()],
                },
                Reference {
                    within: Some("app.views.show".to_owned()),
                    to: Target {
                        module: Some("shared.models".to_owned()),
                        ..named("shared.models.Foo.save")
                    },
                    call: None,
                    line: 7,
                    candidates: Vec::new(),
                },
            ],
            strings: vec![StringUse {
                within: Some("app.views.show".to_owned()),
                value: Value::Constant("/items".to_owned()),
                site: Site::Argument(Argument {
                    call: named("route"),
                    position: Position::Index(0),
                    receiver: Some(Box::new(Receiver {
                        call: named("flask.Blueprint"),
                        strings: Vec::new(),
                        outer: None,
                        bound: Some("app.views.bp".to_owned()),
                    })),
                }),
                line: 4,
                passed: None,
                helper: None,
                decorator: true,
            }],
            relations: Vec::new(),
        }))
    );
}

#[test]
fn reads_a_python_packages_modules_and_refuses_a_decorator_that_is_not_true_or_false() {
    let published = concat!(
        r#"{"type":"published","ecosystem":"python","name":"shared","version":"dynamic","#,
        r#""file":"pyproject.toml","line":2,"modules":["src/shared","src/tool.py"]}"#
    );

    assert!(valid(published));
    assert_eq!(
        message(published),
        Ok(Message::Published(Published {
            ecosystem: Ecosystem::Python,
            name: "shared".to_owned(),
            version: Some("dynamic".to_owned()),
            file: "pyproject.toml".to_owned(),
            line: 2,
            entries: Vec::new(),
            modules: vec!["src/shared".to_owned(), "src/tool.py".to_owned()],
        }))
    );
    assert_eq!(
        message(concat!(
            r#"{"type":"file","path":"a.py","strings":[{"value":"a","site":{"argument":{"#,
            r#""call":{"name":"route"},"position":0,"decorator":"yes"}},"line":1}]}"#
        )),
        Err(
            "in a `file` message, in `strings[0]`, in `site`, in `argument`, `decorator` must be true or false"
                .to_owned()
        )
    );
}

>>>>>>> replace
<<<<<<< find
                    line: 2,
                    passed: Some(site("client.get")),
                    helper: None,
                },
                StringUse {
                    within: Some("load".to_owned()),
=======
                    line: 2,
                    passed: Some(site("client.get")),
                    helper: None,
                    decorator: false,
                },
                StringUse {
                    within: Some("load".to_owned()),
>>>>>>> replace
<<<<<<< find
                        receiver: None,
                        strings: vec![Position::Index(0), Position::Name("values".to_owned())],
                    }),
                },
            ],
            relations: Vec::new(),
=======
                        receiver: None,
                        strings: vec![Position::Index(0), Position::Name("values".to_owned())],
                    }),
                    decorator: false,
                },
            ],
            relations: Vec::new(),
>>>>>>> replace
```

```rust edit path=src/store_reading/tests.rs
<<<<<<< find
        to,
        call: None,
        line: 1,
    }
}

=======
        to,
        call: None,
        line: 1,
        candidates: Vec::new(),
    }
}

>>>>>>> replace
<<<<<<< find
    };

    assert_eq!(unresolved(&facts), 2);
}

#[test]
=======
    };

    assert_eq!(unresolved(&facts), 2);
}

#[test]
fn counts_no_python_use_of_a_module_outside_the_project_nor_one_with_several_candidates() {
    let mut outside = unresolved_target("yaml.safe_load", &[]);

    outside.module = Some("yaml".to_owned());

    let mut guessed = reference(unresolved_target("save", &[]));

    guessed.candidates = vec!["app.models.Item.save".to_owned()];

    let mut views = file("app/views.py");

    views.references = vec![
        reference(outside),
        guessed,
        reference(unresolved_target("missing", &[])),
    ];

    let facts = Facts {
        files: vec![views],
        ..Facts::default()
    };

    // A name used in a module that nothing gives should have been the project's (yak-graph Python spec
    // PYF-7).
    assert_eq!(unresolved(&facts), 1);
}

#[test]
>>>>>>> replace
```

```rust edit path=src/strings/tests.rs
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
                value: constant(prefix),
            }],
            outer,
        }))
    };
    let get = |receiver: Option<Box<Receiver>>| {
=======
                value: constant(prefix),
            }],
            outer,
            bound: None,
        }))
    };
    let get = |receiver: Option<Box<Receiver>>| {
>>>>>>> replace
<<<<<<< find
                        value: constant("/items"),
                    }],
                    outer: group("/v1", None),
                }))),
                3,
                &["routes"]
=======
                        value: constant("/items"),
                    }],
                    outer: group("/v1", None),
                    bound: None,
                }))),
                3,
                &["routes"]
>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1,2],\
         \"interfaceVersion\":1,\"readerFeatures\":[\"fileNames\"],\"readerProtocols\":[1],\
         \"ruleKinds\":[\"httpRoute\",\"httpCall\",\"dispatch\",\"procedure\"]}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
=======
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1,2],\
         \"interfaceVersion\":1,\"readerFeatures\":[\"fileNames\",\"python\"],\"readerProtocols\":[1],\
         \"ruleKinds\":[\"httpRoute\",\"httpCall\",\"dispatch\",\"procedure\"]}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
>>>>>>> replace
```

```json edit path=tests/reader/protocol.schema.json
<<<<<<< find
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/optionalText" },
        "file": { "$ref": "#/$defs/text" },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
=======
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/optionalText" },
        "file": { "$ref": "#/$defs/text" },
        "line": { "$ref": "#/$defs/line" },
        "modules": {
          "type": "array",
          "items": { "$ref": "#/$defs/text" },
          "description": "For a Python package, its top-level modules, each by its path from the project's root: a folder holding a package, or a module's `.py` file."
        }
      },
      "required": ["type", "ecosystem", "name", "file", "line"],
      "additionalProperties": false
>>>>>>> replace
<<<<<<< find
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
=======
      "additionalProperties": false
    },
    "ecosystem": {
      "enum": ["npm", "nuget", "python"]
    },
    "declaration": {
      "type": "object",
      "description": "A symbol the file declares.",
      "properties": {
        "kind": { "enum": ["type", "member", "procedure", "object", "export", "module", "function"] },
        "name": { "$ref": "#/$defs/text" },
        "namespace": { "$ref": "#/$defs/optionalText", "description": "For a symbol declared in no other, its namespace or, in SQL, its schema." },
        "within": { "$ref": "#/$defs/optionalText", "description": "The full name of the symbol it is declared in." },
>>>>>>> replace
<<<<<<< find
        "full": { "$ref": "#/$defs/optionalText", "description": "Its full name, when resolved." },
        "namespaces": { "type": "array", "items": { "$ref": "#/$defs/text" }, "description": "When not resolved, the namespaces its file brings in." },
        "arity": { "$ref": "#/$defs/count" },
        "package": { "$ref": "#/$defs/optionalText", "description": "The package that holds it, when it is nothing in the project." }
      },
      "required": ["name"],
      "additionalProperties": false
=======
        "full": { "$ref": "#/$defs/optionalText", "description": "Its full name, when resolved." },
        "namespaces": { "type": "array", "items": { "$ref": "#/$defs/text" }, "description": "When not resolved, the namespaces its file brings in." },
        "arity": { "$ref": "#/$defs/count" },
        "package": { "$ref": "#/$defs/optionalText", "description": "The package that holds it, when it is nothing in the project." },
        "module": {
          "$ref": "#/$defs/optionalText",
          "description": "For a use outside the project reached through a Python import, the module the import names, dotted; `name` is then the full dotted name as imported. Such a use is never unresolved."
        }
      },
      "required": ["name"],
      "additionalProperties": false
>>>>>>> replace
<<<<<<< find
        "passed": {
          "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }],
          "description": "For a string that is an argument of a helper call, the call the helper call is passed to."
        }
      },
      "required": ["call", "position"],
=======
        "passed": {
          "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }],
          "description": "For a string that is an argument of a helper call, the call the helper call is passed to."
        },
        "decorator": {
          "type": "boolean",
          "description": "For a string, whether the call is a decorator, as Python's `@bp.route(\"/x\")`; false when left out."
        }
      },
      "required": ["call", "position"],
>>>>>>> replace
<<<<<<< find
      "properties": {
        "call": { "$ref": "#/$defs/target" },
        "strings": { "type": "array", "items": { "$ref": "#/$defs/given" } },
        "outer": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] }
      },
      "required": ["call"],
      "additionalProperties": false
=======
      "properties": {
        "call": { "$ref": "#/$defs/target" },
        "strings": { "type": "array", "items": { "$ref": "#/$defs/given" } },
        "outer": { "oneOf": [{ "$ref": "#/$defs/receiver" }, { "type": "null" }] },
        "bound": {
          "$ref": "#/$defs/optionalText",
          "description": "When the call's result is bound to a name bound once, the full name of the symbol that name is."
        }
      },
      "required": ["call"],
      "additionalProperties": false
>>>>>>> replace
<<<<<<< find
        "within": { "$ref": "#/$defs/optionalText", "description": "The full name of the symbol the use is in; `null` or left out outside every symbol." },
        "to": { "$ref": "#/$defs/target" },
        "call": { "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }] },
        "line": { "$ref": "#/$defs/line" }
      },
      "required": ["to", "line"],
      "additionalProperties": false
=======
        "within": { "$ref": "#/$defs/optionalText", "description": "The full name of the symbol the use is in; `null` or left out outside every symbol." },
        "to": { "$ref": "#/$defs/target" },
        "call": { "oneOf": [{ "$ref": "#/$defs/argument" }, { "type": "null" }] },
        "line": { "$ref": "#/$defs/line" },
        "candidates": {
          "type": "array",
          "items": { "$ref": "#/$defs/text" },
          "description": "When the reader could not pin the symbol down, the full name of each symbol of the project it may be, sorted; such a use is always ambiguous, even with one left, and `to.full` is then `null`."
        }
      },
      "required": ["to", "line"],
      "additionalProperties": false
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins && cargo test --release --locked --test cli
```

Expected: the build fails: `SymbolKind` has no variant `Module`, and `Target` has no field `module`.

- [ ] **Step 3: Write the code**

The facts gain the fields, the protocol reads them, the JSON names the ecosystem, `same_name` normalises Python's names, and `unresolved` skips the new uses.

```rust edit path=src/facts.rs
<<<<<<< find
    pub relations: Vec<Relation>,
}

/// A symbol a file declares.
#[derive(Debug, PartialEq)]
pub struct Declaration {
    /// What kind of symbol it is.
=======
    pub relations: Vec<Relation>,
}

/// A symbol a file declares. A Python module is named by its dotted name, and a symbol at its top level
/// has that name as its namespace (yak-graph Python spec PYF-1a).
#[derive(Debug, PartialEq)]
pub struct Declaration {
    /// What kind of symbol it is.
>>>>>>> replace
<<<<<<< find
    Object,
    /// A script's export.
    Export,
}

/// A use of a symbol.
=======
    Object,
    /// A script's export.
    Export,
    /// A Python module, which is its file (yak-graph Python spec PYF-1a).
    Module,
    /// A Python function at a module's top level (yak-graph Python spec PYF-1a).
    Function,
}

/// A use of a symbol.
>>>>>>> replace
<<<<<<< find
    pub call: Option<Argument>,
    /// The line it is on.
    pub line: u32,
}

/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
=======
    pub call: Option<Argument>,
    /// The line it is on.
    pub line: u32,
    /// When the reader could not pin the symbol down to one, the full name of each symbol of the project
    /// it may be, sorted: such a use is always ambiguous, even with one left (yak-graph Python spec PYF-7).
    pub candidates: Vec<String>,
}

/// A symbol as a use names it, resolved where the reader could resolve it (yak-graph spec FACT-3).
>>>>>>> replace
<<<<<<< find
    /// With a package, the entry point of it the use's import names, as a `package.json`'s `exports`
    /// writes it: `.` for the package itself, `./utils` for its subpath `utils` (yak-graph spec LINK-4).
    pub subpath: Option<String>,
}

/// The call a string or a reference is an argument of.
=======
    /// With a package, the entry point of it the use's import names, as a `package.json`'s `exports`
    /// writes it: `.` for the package itself, `./utils` for its subpath `utils` (yak-graph spec LINK-4).
    pub subpath: Option<String>,
    /// For a use outside the project reached through a Python import, the module the import names, by its
    /// dotted name, as `shared.models`; the name is then the use's full dotted name as imported, as
    /// `shared.models.Foo.save`, the module and the path within it. Such a use is never unresolved
    /// (yak-graph Python spec PYF-3, PKG-4).
    pub module: Option<String>,
}

/// The call a string or a reference is an argument of.
>>>>>>> replace
<<<<<<< find
    pub strings: Vec<Given>,
    /// The call whose result this one is made on, in turn.
    pub outer: Option<Box<Receiver>>,
}

/// A string argument of a receiver's call.
=======
    pub strings: Vec<Given>,
    /// The call whose result this one is made on, in turn.
    pub outer: Option<Box<Receiver>>,
    /// When the call's result is bound to a name that is bound once, the full name of the symbol that name
    /// is, as a Python module's `bp` (yak-graph Python spec PYF-5).
    pub bound: Option<String>,
}

/// A string argument of a receiver's call.
>>>>>>> replace
<<<<<<< find
    /// When it is a helper call's result, a value known only at run time, that helper call (yak-graph spec
    /// FACT-13).
    pub helper: Option<Helper>,
}

/// A helper call whose result is a call's argument (yak-graph spec FACT-13).
=======
    /// When it is a helper call's result, a value known only at run time, that helper call (yak-graph spec
    /// FACT-13).
    pub helper: Option<Helper>,
    /// Whether the call it is an argument of is a decorator, as Python's `@bp.route("/x")` (yak-graph
    /// Python spec PYF-9).
    pub decorator: bool,
}

/// A helper call whose result is a call's argument (yak-graph spec FACT-13).
>>>>>>> replace
<<<<<<< find
    /// The source files each of its entry points leads to, where the reader can tell (yak-graph spec
    /// LINK-4).
    pub entries: Vec<Entry>,
}

/// An entry point of a published package, the source files it leads to, and the export that declares
=======
    /// The source files each of its entry points leads to, where the reader can tell (yak-graph spec
    /// LINK-4).
    pub entries: Vec<Entry>,
    /// For a Python package, its top-level modules, each by its path from the root: a folder holding a
    /// package, or a module's `.py` file, sorted (yak-graph Python spec PKG-1).
    pub modules: Vec<String>,
}

/// An entry point of a published package, the source files it leads to, and the export that declares
>>>>>>> replace
<<<<<<< find
    Npm,
    /// `NuGet`'s, named in a `.csproj`.
    NuGet,
}
=======
    Npm,
    /// `NuGet`'s, named in a `.csproj`.
    NuGet,
    /// Python's, named in a `pyproject.toml` or a requirements file (yak-graph Python spec PKG-3).
    Python,
}
>>>>>>> replace
```

```rust edit path=src/linking/json.rs
<<<<<<< find
    match ecosystem {
        Ecosystem::Npm => "npm",
        Ecosystem::NuGet => "nuget",
    }
}
=======
    match ecosystem {
        Ecosystem::Npm => "npm",
        Ecosystem::NuGet => "nuget",
        Ecosystem::Python => "python",
    }
}
>>>>>>> replace
```

```rust edit path=src/linking/packages.rs
<<<<<<< find
    published.ecosystem == dependency.ecosystem && same_name(dependency.ecosystem, &published.name, &dependency.name)
}

/// Whether two package names are one, as the ecosystem compares them.
fn same_name(ecosystem: Ecosystem, one: &str, other: &str) -> bool {
    match ecosystem {
        Ecosystem::Npm => one == other,
        Ecosystem::NuGet => one.eq_ignore_ascii_case(other),
    }
}
=======
    published.ecosystem == dependency.ecosystem && same_name(dependency.ecosystem, &published.name, &dependency.name)
}

/// Whether two package names are one, as the ecosystem compares them: Python's as PEP 503 normalises them
/// (yak-graph Python spec PKG-3).
fn same_name(ecosystem: Ecosystem, one: &str, other: &str) -> bool {
    match ecosystem {
        Ecosystem::Npm => one == other,
        Ecosystem::NuGet => one.eq_ignore_ascii_case(other),
        Ecosystem::Python => normalised(one) == normalised(other),
    }
}

/// A Python package's name as PEP 503 normalises it: in lower case, with each run of `-`, `_` and `.` as one
/// `-`.
fn normalised(name: &str) -> String {
    let mut normal = String::with_capacity(name.len());

    for character in name.chars() {
        if matches!(character, '-' | '_' | '.') {
            if !normal.ends_with('-') {
                normal.push('-');
            }
        } else {
            normal.extend(character.to_lowercase());
        }
    }

    normal
}
>>>>>>> replace
```

```rust edit path=src/linking/sample.rs
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
        line,
        passed: None,
        helper: None,
    }
}

=======
        line,
        passed: None,
        helper: None,
        decorator: false,
    }
}

>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// What the analyzer reads that yak checks for before it hands a reader's entry over: a reader entry's
/// file names (yak-graph Python spec HOX-3).
const READER_FEATURES: [&str; 1] = ["fileNames"];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
=======
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// What the analyzer reads that yak checks for before it hands a reader's entry over: a reader entry's
/// file names, and the Python reader's facts (yak-graph Python spec HOX-3).
const READER_FEATURES: [&str; 2] = ["fileNames", "python"];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find
                    site: text.site.clone(),
                    line: line(text.line),
                    passed: text.passed.clone(),
                    helper: text.helper.clone(),
                })
            })
=======
                    site: text.site.clone(),
                    line: line(text.line),
                    passed: text.passed.clone(),
                    decorator: false,
                    helper: text.helper.clone(),
                })
            })
>>>>>>> replace
<<<<<<< find
                to,
                call: call.cloned(),
                line,
            });
        }
    }
=======
                to,
                call: call.cloned(),
                line,
                candidates: Vec::new(),
            });
        }
    }
>>>>>>> replace
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
                arity: 0,
                package: None,
                subpath: None,
            },
        )
}
=======
                arity: 0,
                package: None,
                subpath: None,
                module: None,
            },
        )
}
>>>>>>> replace
<<<<<<< find
        arity: 0,
        package,
        subpath: None,
    }
}

=======
        arity: 0,
        package,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
<<<<<<< find
                    .flatten()
                    .map(|(subpath, files)| entry(reading, landing, subpath, files))
                    .collect(),
            });
        }

=======
                    .flatten()
                    .map(|(subpath, files)| entry(reading, landing, subpath, files))
                    .collect(),
                modules: Vec::new(),
            });
        }

>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
        file: text(fields, "file")?,
        line: line(fields)?,
        entries: Vec::new(),
    })
}

=======
        file: text(fields, "file")?,
        line: line(fields)?,
        entries: Vec::new(),
        modules: texts(fields, "modules")?,
    })
}

>>>>>>> replace
<<<<<<< find
        Some("procedure") => SymbolKind::Procedure,
        Some("object") => SymbolKind::Object,
        Some("export") => SymbolKind::Export,
        _ => return Err("`kind` must be `type`, `member`, `procedure`, `object` or `export`".to_owned()),
    };

    Ok(Declaration {
=======
        Some("procedure") => SymbolKind::Procedure,
        Some("object") => SymbolKind::Object,
        Some("export") => SymbolKind::Export,
        Some("module") => SymbolKind::Module,
        Some("function") => SymbolKind::Function,
        _ => {
            return Err(
                "`kind` must be `type`, `member`, `procedure`, `object`, `export`, `module` or `function`".to_owned(),
            );
        }
    };

    Ok(Declaration {
>>>>>>> replace
<<<<<<< find
        to: nested(fields, "to", target)?,
        call: optional(fields, "call", argument)?,
        line: line(fields)?,
    })
}

=======
        to: nested(fields, "to", target)?,
        call: optional(fields, "call", argument)?,
        line: line(fields)?,
        candidates: texts(fields, "candidates")?,
    })
}

>>>>>>> replace
<<<<<<< find
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
        subpath: None,
    })
}

=======
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
        subpath: None,
        module: optional_text(fields, "module")?,
    })
}

>>>>>>> replace
<<<<<<< find
        call: nested(fields, "call", target)?,
        strings: each(fields, "strings", given)?,
        outer: optional(fields, "outer", receiver)?.map(Box::new),
    })
}

=======
        call: nested(fields, "call", target)?,
        strings: each(fields, "strings", given)?,
        outer: optional(fields, "outer", receiver)?.map(Box::new),
        bound: optional_text(fields, "bound")?,
    })
}

>>>>>>> replace
<<<<<<< find
        line: line(fields)?,
        passed: passed(fields)?,
        helper: optional(fields, "helper", helper)?,
    })
}

/// The call the helper call a string is an argument of is passed to, which an argument site may name
=======
        line: line(fields)?,
        passed: passed(fields)?,
        helper: optional(fields, "helper", helper)?,
        decorator: decorator(fields)?,
    })
}

/// Whether the call a string is an argument of is a decorator, which an argument site may say (yak-graph
/// Python spec PYF-9).
fn decorator(fields: &Map<String, Json>) -> Result<bool, String> {
    match fields
        .get("site")
        .and_then(|site| site.get("argument"))
        .and_then(|argument| argument.get("decorator"))
    {
        None => Ok(false),
        Some(Json::Bool(decorator)) => Ok(*decorator),
        Some(_) => Err("in `site`, in `argument`, `decorator` must be true or false".to_owned()),
    }
}

/// The call the helper call a string is an argument of is passed to, which an argument site may name
>>>>>>> replace
<<<<<<< find
    match fields.get("ecosystem").and_then(Json::as_str) {
        Some("npm") => Ok(Ecosystem::Npm),
        Some("nuget") => Ok(Ecosystem::NuGet),
        _ => Err("`ecosystem` must be `npm` or `nuget`".to_owned()),
    }
}

=======
    match fields.get("ecosystem").and_then(Json::as_str) {
        Some("npm") => Ok(Ecosystem::Npm),
        Some("nuget") => Ok(Ecosystem::NuGet),
        Some("python") => Ok(Ecosystem::Python),
        _ => Err("`ecosystem` must be `npm`, `nuget` or `python`".to_owned()),
    }
}

>>>>>>> replace
```

```rust edit path=src/store_reading.rs
<<<<<<< find
    }
}

/// How many uses of a symbol the readers could not resolve: neither to a symbol's full name nor to a
/// package (yak-graph spec IMP-5, CS-2).
pub fn unresolved(facts: &Facts) -> usize {
    facts
        .files
        .iter()
        .flat_map(|file| &file.references)
        .filter(|reference| reference.to.full.is_none() && reference.to.package.is_none())
        .count()
}

=======
    }
}

/// How many uses of a symbol the readers could not resolve: neither to a symbol's full name, to a package,
/// to a module outside the project, nor to several symbols of the project (yak-graph spec IMP-5, CS-2;
/// yak-graph Python spec PYF-3, PYF-7).
pub fn unresolved(facts: &Facts) -> usize {
    facts
        .files
        .iter()
        .flat_map(|file| &file.references)
        .filter(|reference| {
            reference.to.full.is_none()
                && reference.to.package.is_none()
                && reference.to.module.is_none()
                && reference.candidates.is_empty()
        })
        .count()
}

>>>>>>> replace
```

```rust edit path=src/strings.rs
<<<<<<< find
            call: target(written(&call.callee)?),
            strings: self.given(&call.arguments),
            outer: self.receiver(&call.callee, depth + 1),
        }))
    }

=======
            call: target(written(&call.callee)?),
            strings: self.given(&call.arguments),
            outer: self.receiver(&call.callee, depth + 1),
            bound: None,
        }))
    }

>>>>>>> replace
<<<<<<< find
        arity: 0,
        package: None,
        subpath: None,
    }
}

=======
        arity: 0,
        package: None,
        subpath: None,
        module: None,
    }
}

>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins && cargo test --release --locked --test cli
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the four new tests among them, and the CLI's `interface` test; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/facts.rs src/impact/possible/tests.rs src/impact/tests.rs src/imports/tests.rs src/linking/calls/tests.rs src/linking/dispatch/tests.rs src/linking/json.rs src/linking/names/tests.rs src/linking/packages.rs src/linking/packages/tests.rs src/linking/procedures/tests.rs src/linking/routes/tests.rs src/linking/sample.rs src/linking/tests.rs src/main.rs src/readers/built_in.rs src/readers/built_in/tests.rs src/readers/external/tests.rs src/readers/protocol.rs src/readers/protocol/tests.rs src/store_reading.rs src/store_reading/tests.rs src/strings.rs src/strings/tests.rs tests/cli.test.rs tests/reader/protocol.schema.json
git commit -m "feat(protocol): carry Python's kinds, ecosystem and fields"
```

Expected: one commit, the hooks passing.

### Task 3: route and call rules gain Python's fields

**Implements:** RT-2, RT-3, RT-4, RT-6, CALL-2, CALL-3

**Test:** `cargo test --release --locked --bins -- hand_off::`

**Files:**
- Modify: `src/hand_off/rules.rs`
- Modify: `src/hand_off/rules/tests.rs`
- Modify: `src/hand_off/store/tests.rs`
- Modify: `tests/hand-off/hand-off-2.schema.json`

**Interfaces:**
- Consumes: `hand_off::rules::{Route, Call, Mapped}`.
- Produces: `Route::decorators_only: bool`, `Route::registrations: Vec<Registration>`, `Registration { name, receiver, argument, replaces }`, `Mapped::method_argument: Option<Position>`, `Call::same_origin: bool`.

A route rule may set decorators only and name registrations, a call entry of either rule kind a method argument, and a call rule same origin; the schema gains each as an optional field.

- [ ] **Step 1: Write the failing tests**

The rules' tests read a Flask route rule and a `requests` call rule with every new field, and refuse each misshapen one; the store's test document gains both rules, and its schema test two wrong cases.

```rust edit path=src/hand_off/rules/tests.rs
<<<<<<< find

use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Route, Rule, Source, Token, Valued, read,
};

/// The rule written in the test, read as the pack `generic` states it.
=======

use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Registration, Route, Rule, Source, Token, Valued, read,
};

/// The rule written in the test, read as the pack `generic` states it.
>>>>>>> replace
<<<<<<< find
                    name: simple("MapGet"),
                    method: get(),
                    argument: Position::Index(0),
                },
                Mapped {
                    name: simple("Map"),
                    method: Method::Any,
                    argument: Position::Name("pattern".to_owned()),
                },
            ],
            attributes: vec![Mapped {
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
            }],
            group_types: vec![
                GroupType {
=======
                    name: simple("MapGet"),
                    method: get(),
                    argument: Position::Index(0),
                    method_argument: None,
                },
                Mapped {
                    name: simple("Map"),
                    method: Method::Any,
                    argument: Position::Name("pattern".to_owned()),
                    method_argument: None,
                },
            ],
            attributes: vec![Mapped {
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
                method_argument: None,
            }],
            group_types: vec![
                GroupType {
>>>>>>> replace
<<<<<<< find
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
            }],
            lends: true,
            needs_prefix: true,
=======
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
                method_argument: None,
            }],
            lends: true,
            needs_prefix: true,
>>>>>>> replace
<<<<<<< find
            ],
            root_markers: vec!["/".to_owned(), "~/".to_owned()],
            ..Route::default()
        })))
    );
}
=======
            ],
            root_markers: vec!["/".to_owned(), "~/".to_owned()],
            ..Route::default()
        })))
    );
}

#[test]
fn reads_a_python_route_rule_with_its_decorators_registrations_and_methods_argument() {
    let rule = of(&json!({
        "kind": "httpRoute",
        "calls": [{ "name": "flask.Blueprint.route", "method": "GET", "argument": 0, "methodArgument": "methods" }],
        "groupCalls": [{ "name": "flask.Blueprint", "argument": "url_prefix" }],
        "decoratorsOnly": true,
        "registrations": [
            { "name": "register_blueprint", "receiver": 0, "argument": "url_prefix", "replaces": true },
            { "name": "include_router", "receiver": 0, "argument": "prefix" }
        ]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Route(Route {
            calls: vec![Mapped {
                name: name(Some("flask.Blueprint"), "route", None),
                method: get(),
                argument: Position::Index(0),
                method_argument: Some(Position::Name("methods".to_owned())),
            }],
            group_calls: vec![Argument {
                name: name(Some("flask"), "Blueprint", None),
                argument: Position::Name("url_prefix".to_owned()),
            }],
            decorators_only: true,
            registrations: vec![
                Registration {
                    name: simple("register_blueprint"),
                    receiver: Position::Index(0),
                    argument: Position::Name("url_prefix".to_owned()),
                    replaces: true,
                },
                Registration {
                    name: simple("include_router"),
                    receiver: Position::Index(0),
                    argument: Position::Name("prefix".to_owned()),
                    replaces: false,
                },
            ],
            ..Route::default()
        })))
    );
}

#[test]
fn reads_a_call_rule_with_a_method_argument_whose_calls_go_to_the_pages_own_server() {
    let rule = of(&json!({
        "kind": "httpCall",
        "calls": [{ "name": "requests.request", "argument": 1, "methodArgument": 0 }],
        "sameOrigin": true
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Call(Call {
            calls: vec![Mapped {
                name: name(Some("requests"), "request", None),
                method: Method::Any,
                argument: Position::Index(1),
                method_argument: Some(Position::Index(0)),
            }],
            same_origin: true,
            ..Call::default()
        })))
    );
}
>>>>>>> replace
<<<<<<< find
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(0),
            }],
            formats: Vec::new(),
        })))
    );
}
=======
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(0),
                method_argument: None,
            }],
            formats: Vec::new(),
            same_origin: false,
        })))
    );
}
>>>>>>> replace
<<<<<<< find
                name: name(Some("client"), "get", None),
                method: get(),
                argument: Position::Index(0),
            }],
            formats: vec![
                Argument {
=======
                name: name(Some("client"), "get", None),
                method: get(),
                argument: Position::Index(0),
                method_argument: None,
            }],
            formats: vec![
                Argument {
>>>>>>> replace
<<<<<<< find
                    argument: Position::Name("template".to_owned()),
                },
            ],
            ..Call::default()
        })))
    );
=======
                    argument: Position::Name("template".to_owned()),
                },
            ],
            same_origin: false,
            ..Call::default()
        })))
    );
>>>>>>> replace
<<<<<<< find
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(1),
            }],
            formats: Vec::new(),
        })))
    );
    assert_eq!(
=======
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(1),
                method_argument: None,
            }],
            formats: Vec::new(),
            same_origin: false,
        })))
    );
    assert_eq!(
>>>>>>> replace
<<<<<<< find
            "in `groupTypes[0]`, `joins` must be `namespace` or `nested`",
        ),
        (
            json!({ "kind": "httpCall" }),
            "a rule of the kind `httpCall` names at least one of `exports`, `types`, `files` and `calls`",
        ),
=======
            "in `groupTypes[0]`, `joins` must be `namespace` or `nested`",
        ),
        (
            json!({ "kind": "httpRoute", "registrations": [{ "name": "include_router", "receiver": 0, "argument": "prefix" }] }),
            "a rule of the kind `httpRoute` names at least one of `calls`, `attributes`, `groupTypes`, \
             `groupAttributes` and `groupCalls`",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "route", "argument": 0 }], "decoratorsOnly": 1 }),
            "`decoratorsOnly` must be `true` or `false`",
        ),
        (
            json!({
                "kind": "httpRoute",
                "calls": [{ "name": "route", "argument": 0 }],
                "registrations": [{ "name": "include_router", "argument": "prefix" }]
            }),
            "in `registrations[0]`, `receiver` is missing",
        ),
        (
            json!({
                "kind": "httpRoute",
                "calls": [{ "name": "route", "argument": 0 }],
                "registrations": [{ "name": "include_router", "receiver": 0, "argument": "prefix", "replaces": "no" }]
            }),
            "in `registrations[0]`, `replaces` must be `true` or `false`",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "route", "argument": 0, "methodArgument": -1 }] }),
            "in `calls[0]`, `methodArgument` must be an argument's position, from 0, or its name",
        ),
        (
            json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "argument": 0, "methodArgument": 1 }] }),
            "in `attributes[0]`, `methodArgument` is not a field of this entry",
        ),
        (
            json!({ "kind": "httpCall", "calls": [{ "name": "fetch", "argument": 0 }], "sameOrigin": "yes" }),
            "`sameOrigin` must be `true` or `false`",
        ),
        (
            json!({ "kind": "httpCall" }),
            "a rule of the kind `httpCall` names at least one of `exports`, `types`, `files` and `calls`",
        ),
>>>>>>> replace
```

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find
        },
        {
            "pack": "generic",
            "kind": "httpCall",
            "exports": [{ "name": "routes" }],
            "types": [{ "name": "Routes", "method": "GET" }],
            "files": [{ "glob": "src/api/**" }],
            "calls": [{ "name": "fetch", "argument": 0 }]
        },
        {
            "pack": "acme",
=======
        },
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "flask.Blueprint.route", "method": "GET", "argument": 0, "methodArgument": "methods" }],
            "groupCalls": [{ "name": "flask.Blueprint", "argument": "url_prefix" }],
            "decoratorsOnly": true,
            "registrations": [{ "name": "register_blueprint", "receiver": 0, "argument": "url_prefix", "replaces": true }]
        },
        {
            "pack": "generic",
            "kind": "httpCall",
            "exports": [{ "name": "routes" }],
            "types": [{ "name": "Routes", "method": "GET" }],
            "files": [{ "glob": "src/api/**" }],
            "calls": [{ "name": "fetch", "argument": 0 }],
            "sameOrigin": true
        },
        {
            "pack": "generic",
            "kind": "httpCall",
            "calls": [{ "name": "requests.request", "argument": 1, "methodArgument": 0 }]
        },
        {
            "pack": "acme",
>>>>>>> replace
<<<<<<< find
                            },
                            method: Method::Named("GET".to_owned()),
                            argument: Position::Index(0),
                        }],
                        ..Route::default()
                    }),
=======
                            },
                            method: Method::Named("GET".to_owned()),
                            argument: Position::Index(0),
                            method_argument: None,
                        }],
                        ..Route::default()
                    }),
>>>>>>> replace
<<<<<<< find
        assert!(checked(&handed, SHOWN).is_ok(), "{name}");
    }

    let wrong: [(&str, Change); 12] = [
        ("a checkout's format", |handed| {
            handed["formatVersion"] = json!(1);
        }),
=======
        assert!(checked(&handed, SHOWN).is_ok(), "{name}");
    }

    let wrong: [(&str, Change); 14] = [
        ("a checkout's format", |handed| {
            handed["formatVersion"] = json!(1);
        }),
>>>>>>> replace
<<<<<<< find
        ("an empty root marker", |handed| {
            handed["projects"][0]["rules"][0]["rootMarkers"] = json!([""]);
        }),
    ];

    for (name, change) in wrong {
=======
        ("an empty root marker", |handed| {
            handed["projects"][0]["rules"][0]["rootMarkers"] = json!([""]);
        }),
        ("a registration with no receiver", |handed| {
            handed["projects"][0]["rules"][0]["registrations"] = json!([{ "name": "include_router", "argument": 1 }]);
        }),
        ("a method argument on an attribute", |handed| {
            handed["projects"][0]["rules"][0]["attributes"] =
                json!([{ "name": "HttpGet", "argument": 0, "methodArgument": 1 }]);
        }),
    ];

    for (name, change) in wrong {
>>>>>>> replace
```

```json edit path=tests/hand-off/hand-off-2.schema.json
<<<<<<< find
      "required": ["name", "argument"],
      "additionalProperties": false
    },
    "named": {
      "type": "object",
      "properties": {
=======
      "required": ["name", "argument"],
      "additionalProperties": false
    },
    "mappedCall": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/name" },
        "method": { "$ref": "#/$defs/method", "description": "With a method argument, the method when that argument is absent." },
        "argument": { "$ref": "#/$defs/argument" },
        "methodArgument": {
          "$ref": "#/$defs/argument",
          "description": "The argument whose string uses are the call's methods: a route's list of methods, or a call's one method. A use of no value means every method."
        }
      },
      "required": ["name", "argument"],
      "additionalProperties": false
    },
    "named": {
      "type": "object",
      "properties": {
>>>>>>> replace
<<<<<<< find
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "httpRoute" },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "attributes": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "groupTypes": {
          "type": "array",
=======
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "httpRoute" },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mappedCall" } },
        "attributes": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "groupTypes": {
          "type": "array",
>>>>>>> replace
<<<<<<< find
            "additionalProperties": false
          }
        },
        "rootMarkers": { "type": "array", "items": { "$ref": "#/$defs/text" } }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
=======
            "additionalProperties": false
          }
        },
        "rootMarkers": { "type": "array", "items": { "$ref": "#/$defs/text" } },
        "decoratorsOnly": {
          "type": "boolean",
          "description": "Only a decorator call makes the rule's routes, never a call in a function's body."
        },
        "registrations": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "name": { "$ref": "#/$defs/name" },
              "receiver": { "$ref": "#/$defs/argument", "description": "The argument that is the route receiver registered." },
              "argument": { "$ref": "#/$defs/argument", "description": "The argument that is the prefix." },
              "replaces": { "type": "boolean", "description": "The prefix replaces the registered receiver's own, as Flask's does; else it goes before it, as FastAPI's does." }
            },
            "required": ["name", "receiver", "argument"],
            "additionalProperties": false
          },
          "description": "The calls that register a group call's result on another, giving its routes a prefix."
        }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
>>>>>>> replace
<<<<<<< find
            "additionalProperties": false
          }
        },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "formats": { "type": "array", "items": { "$ref": "#/$defs/named" } }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
=======
            "additionalProperties": false
          }
        },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mappedCall" } },
        "formats": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "sameOrigin": {
          "type": "boolean",
          "description": "A call with no host goes to the server the page came from, so it matches its own project's routes first."
        }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- hand_off::
```

Expected: the build fails: `Route` has no field `decorators_only`.

- [ ] **Step 3: Write the code**

The rules read the new fields with the existing helpers; `position` reads through `position_in`, which names its field.

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
/// The lists a route rule may name, of which it names at least one (yak-graph spec RULE-2).
const ROUTE_LISTS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];

/// The fields of a route rule: its lists, and how its attribute routes are composed (yak-graph spec RULE-2,
/// RULE-15).
const ROUTE_FIELDS: [&str; 9] = [
    "calls",
    "attributes",
    "groupTypes",
=======
/// The lists a route rule may name, of which it names at least one (yak-graph spec RULE-2).
const ROUTE_LISTS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];

/// The fields of a route rule: its lists, how its attribute routes are composed, whether only decorators
/// make its routes, and the calls that register a group (yak-graph spec RULE-2, RULE-15; yak-graph Python
/// spec RT-2, RT-3).
const ROUTE_FIELDS: [&str; 11] = [
    "calls",
    "attributes",
    "groupTypes",
>>>>>>> replace
<<<<<<< find
    "needsPrefix",
    "tokens",
    "rootMarkers",
];

/// The lists a call rule may name, of which it names at least one (yak-graph spec RULE-3).
const CALL_LISTS: [&str; 4] = ["exports", "types", "files", "calls"];

/// The fields of a call rule: its lists, and the helper calls that build a path (yak-graph spec RULE-3,
/// RULE-17).
const CALL_FIELDS: [&str; 5] = ["exports", "types", "files", "calls", "formats"];

/// The fields of a dispatch rule (yak-graph spec RULE-4).
const DISPATCH_FIELDS: [&str; 4] = ["handler", "message", "sends", "handles"];
=======
    "needsPrefix",
    "tokens",
    "rootMarkers",
    "decoratorsOnly",
    "registrations",
];

/// The lists a call rule may name, of which it names at least one (yak-graph spec RULE-3).
const CALL_LISTS: [&str; 4] = ["exports", "types", "files", "calls"];

/// The fields of a call rule: its lists, the helper calls that build a path, and whether its calls go to
/// the page's own server (yak-graph spec RULE-3, RULE-17; yak-graph Python spec CALL-3).
const CALL_FIELDS: [&str; 6] = ["exports", "types", "files", "calls", "formats", "sameOrigin"];

/// The fields of a dispatch rule (yak-graph spec RULE-4).
const DISPATCH_FIELDS: [&str; 4] = ["handler", "message", "sends", "handles"];
>>>>>>> replace
<<<<<<< find
    pub tokens: Vec<Token>,
    /// The texts at a template's start that make its route start from the root (yak-graph spec RULE-14).
    pub root_markers: Vec<String>,
}

/// Which string uses are request paths (yak-graph spec RULE-3).
=======
    pub tokens: Vec<Token>,
    /// The texts at a template's start that make its route start from the root (yak-graph spec RULE-14).
    pub root_markers: Vec<String>,
    /// Whether only a decorator call makes the rule's routes, never a call in a function's body
    /// (yak-graph Python spec RT-2).
    pub decorators_only: bool,
    /// The calls that register a group call's result on another, with a prefix (yak-graph Python spec
    /// RT-3).
    pub registrations: Vec<Registration>,
}

/// A call that registers a route receiver on another, with a prefix, as Flask's `register_blueprint` and
/// `FastAPI`'s `include_router` (yak-graph Python spec RT-3).
#[derive(Debug, PartialEq)]
pub struct Registration {
    /// The call's name.
    pub name: Name,
    /// The argument that is the receiver registered.
    pub receiver: Position,
    /// The argument that is the prefix.
    pub argument: Position,
    /// Whether the prefix replaces the registered receiver's own, as Flask's does, rather than going before
    /// it, as `FastAPI`'s does.
    pub replaces: bool,
}

/// Which string uses are request paths (yak-graph spec RULE-3).
>>>>>>> replace
<<<<<<< find
    /// Helper calls whose argument at a position is the path of the call they are passed to (yak-graph spec
    /// RULE-17).
    pub formats: Vec<Argument>,
}

/// A mediator's handler type, and how its messages are sent and handled (yak-graph spec RULE-4).
=======
    /// Helper calls whose argument at a position is the path of the call they are passed to (yak-graph spec
    /// RULE-17).
    pub formats: Vec<Argument>,
    /// Whether a call with no host goes to the server the page came from, as a browser's `fetch` does
    /// (yak-graph Python spec CALL-3).
    pub same_origin: bool,
}

/// A mediator's handler type, and how its messages are sent and handled (yak-graph spec RULE-4).
>>>>>>> replace
<<<<<<< find
pub struct Mapped {
    /// The call's or attribute's name.
    pub name: Name,
    /// The HTTP method it means.
    pub method: Method,
    /// Which of its arguments.
    pub argument: Position,
}

/// A call or attribute whose argument is a prefix or a procedure's name.
=======
pub struct Mapped {
    /// The call's or attribute's name.
    pub name: Name,
    /// The HTTP method it means; with a method argument, the method when that argument is absent.
    pub method: Method,
    /// Which of its arguments.
    pub argument: Position,
    /// For a call, the argument whose string uses are its methods, where the rule names one (yak-graph
    /// Python spec RT-4, CALL-2).
    pub method_argument: Option<Position>,
}

/// A call or attribute whose argument is a prefix or a procedure's name.
>>>>>>> replace
<<<<<<< find
/// RULE-15).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    let route = Route {
        calls: entries(rule, "calls", mapped)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
=======
/// RULE-15).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    let route = Route {
        calls: entries(rule, "calls", mapped_call)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
>>>>>>> replace
<<<<<<< find
        needs_prefix: flag(rule, "needsPrefix")?,
        tokens: entries(rule, "tokens", token)?,
        root_markers: filled(rule, "rootMarkers")?,
    };
    let names_no_list = route.calls.is_empty()
        && route.attributes.is_empty()
=======
        needs_prefix: flag(rule, "needsPrefix")?,
        tokens: entries(rule, "tokens", token)?,
        root_markers: filled(rule, "rootMarkers")?,
        decorators_only: flag(rule, "decoratorsOnly")?,
        registrations: entries(rule, "registrations", registration)?,
    };
    let names_no_list = route.calls.is_empty()
        && route.attributes.is_empty()
>>>>>>> replace
<<<<<<< find
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped)?,
        formats: entries(rule, "formats", argument)?,
    };
    let names_no_list =
        call.exports.is_empty() && call.types.is_empty() && call.files.is_empty() && call.calls.is_empty();
=======
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped_call)?,
        formats: entries(rule, "formats", argument)?,
        same_origin: flag(rule, "sameOrigin")?,
    };
    let names_no_list =
        call.exports.is_empty() && call.types.is_empty() && call.files.is_empty() && call.calls.is_empty();
>>>>>>> replace
<<<<<<< find
        .collect()
}

/// A call or attribute whose argument is a template or a path.
fn mapped(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument"])?;

=======
        .collect()
}

/// An attribute whose argument is a template or a path.
fn mapped(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument"])?;

>>>>>>> replace
<<<<<<< find
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
    })
}

=======
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
        method_argument: None,
    })
}

/// A call whose argument is a template or a path, with the argument that gives its methods where it names
/// one (yak-graph Python spec RT-4, CALL-2).
fn mapped_call(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument", "methodArgument"])?;

    Ok(Mapped {
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
        method_argument: entry
            .contains_key("methodArgument")
            .then(|| position_in(entry, "methodArgument"))
            .transpose()?,
    })
}

/// A call that registers a route receiver, with its receiver's and its prefix's arguments and how the
/// prefix joins the receiver's own (yak-graph Python spec RT-3).
fn registration(entry: &Map<String, Value>) -> Result<Registration, String> {
    only_in(entry, &["name", "receiver", "argument", "replaces"])?;

    Ok(Registration {
        name: name_of(entry, "name")?,
        receiver: position_in(entry, "receiver")?,
        argument: position(entry)?,
        replaces: flag(entry, "replaces")?,
    })
}

>>>>>>> replace
<<<<<<< find

/// Which argument an entry means: a position from 0, or a name.
fn position(entry: &Map<String, Value>) -> Result<Position, String> {
    let written = entry
        .get("argument")
        .ok_or_else(|| "`argument` is missing".to_owned())?;

    whole(written)
        .map(Position::Index)
=======

/// Which argument an entry means: a position from 0, or a name.
fn position(entry: &Map<String, Value>) -> Result<Position, String> {
    position_in(entry, "argument")
}

/// Which argument a field of an entry means: a position from 0, or a name.
fn position_in(entry: &Map<String, Value>, field: &str) -> Result<Position, String> {
    let written = entry.get(field).ok_or_else(|| format!("`{field}` is missing"))?;

    whole(written)
        .map(Position::Index)
>>>>>>> replace
<<<<<<< find
                .filter(|text| is_identifier(text))
                .map(|text| Position::Name(text.to_owned()))
        })
        .ok_or_else(|| "`argument` must be an argument's position, from 0, or its name".to_owned())
}

/// A whole number from 0 that fits in 32 bits, written as JSON Schema's `integer` allows: `0` or `0.0`.
=======
                .filter(|text| is_identifier(text))
                .map(|text| Position::Name(text.to_owned()))
        })
        .ok_or_else(|| format!("`{field}` must be an argument's position, from 0, or its name"))
}

/// A whole number from 0 that fits in 32 bits, written as JSON Schema's `integer` allows: `0` or `0.0`.
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- hand_off::
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the two new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/hand_off/rules.rs src/hand_off/rules/tests.rs src/hand_off/store/tests.rs tests/hand-off/hand-off-2.schema.json
git commit -m "feat(rules): read decorators only, registrations, a method argument and same origin"
```

Expected: one commit, the hooks passing.

### Task 4: route ends through decorators, registrations and methods

**Implements:** RT-1, RT-2, RT-3, RT-4, RT-5

**Test:** `cargo test --release --locked --bins -- linking::routes::`

**Files:**
- Modify: `src/linking/routes.rs`
- Modify: `src/linking/routes/tests.rs`

**Interfaces:**
- Consumes: `Route::{decorators_only, registrations}`, `Mapped::method_argument`, `Receiver::bound`, `StringUse::decorator`, `Reference::call`.
- Produces: `linking::routes::methods(file, string, argument, mapped) -> Vec<Method>` (used by task 5).

A rule of decorators only maps a route only from a decorator; a registration gives a bound receiver's routes its prefix, once for each registration, nested through the receiver it is registered on, a cycle followed once round; and a methods argument gives one route end for each method.

- [ ] **Step 1: Write the failing tests**

The routes' tests write a Flask blueprint's facts: decorators and a body call, registrations that replace, go before, nest and circle, and a registration through a call no rule names.

```rust edit path=src/linking/routes/tests.rs
<<<<<<< find
use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{Argument, Declaration, Facts, File, Given, Receiver, Relation, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position, Route};
use crate::linking::paths::form;
use crate::linking::sample::{
=======
use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{
    Argument, Declaration, Facts, File, Given, Receiver, Reference, Relation, Site, StringUse, SymbolKind, Value,
};
use crate::hand_off::rules::{Kind, Method, Position, Route};
use crate::linking::paths::form;
use crate::linking::sample::{
>>>>>>> replace
<<<<<<< find
            mapped("PartsController.List", 17, get(), Some("api/Parts")),
        ]
    );
}
=======
            mapped("PartsController.List", 17, get(), Some("api/Parts")),
        ]
    );
}

/// A Python route receiver: a group call's result bound to a module's name, with its prefix argument where
/// it gives one.
fn bound(call: &str, name: &str, prefix: Option<(&str, &str)>) -> Box<Receiver> {
    Box::new(Receiver {
        call: unresolved(call, &[]),
        strings: prefix
            .map(|(position, value)| Given {
                position: Position::Name(position.to_owned()),
                value: constant(value),
            })
            .into_iter()
            .collect(),
        outer: None,
        bound: Some(name.to_owned()),
    })
}

/// A string given to a Python call made on a receiver, in the function given, at the position given, as a
/// decorator or not.
fn python(within: &str, value: Value, call: &str, receiver: &Receiver, position: Position, line: u32) -> StringUse {
    StringUse {
        decorator: true,
        ..string(
            within,
            value,
            Site::Argument(Argument {
                call: unresolved(call, &[]),
                position,
                receiver: Some(Box::new(receiver.clone())),
            }),
            line,
        )
    }
}

/// A use of a receiver's name as the argument at the position given of a call made on another receiver.
fn registering(name: &str, call: &str, on: &Receiver, line: u32) -> Reference {
    Reference {
        within: None,
        to: resolved(name.rsplit('.').next().unwrap_or(name), name),
        call: Some(Argument {
            call: unresolved(call, &[]),
            position: Position::Index(0),
            receiver: Some(Box::new(on.clone())),
        }),
        line,
        candidates: Vec::new(),
    }
}

/// A prefix given to a registration call made on a receiver, outside every symbol.
fn registered_with(call: &str, on: &Receiver, position: &str, value: &str, line: u32) -> StringUse {
    StringUse {
        within: None,
        ..string(
            "",
            constant(value),
            Site::Argument(Argument {
                call: unresolved(call, &[]),
                position: Position::Name(position.to_owned()),
                receiver: Some(Box::new(on.clone())),
            }),
            line,
        )
    }
}

/// Flask's routes, as the generic pack states them (yak-graph Python spec OWE-2).
fn flask() -> Json {
    json!({
        "kind": "httpRoute",
        "calls": [{ "name": "flask.Blueprint.route", "method": "GET", "argument": 0, "methodArgument": "methods" }],
        "groupCalls": [{ "name": "flask.Blueprint", "argument": "url_prefix" }],
        "decoratorsOnly": true,
        "registrations": [{ "name": "register_blueprint", "receiver": 0, "argument": "url_prefix", "replaces": true }]
    })
}

#[test]
fn only_a_decorator_maps_a_route_of_a_rule_of_decorators_only_with_one_end_for_each_method() {
    let items = bound("flask.Blueprint", "app.items.bp", Some(("url_prefix", "/items")));
    let route_of = |value: &str, line: u32| {
        python(
            "app.items.show",
            constant(value),
            "route",
            &items,
            Position::Index(0),
            line,
        )
    };
    let methods = |value: Value, line: u32| {
        python(
            "app.items.show",
            value,
            "route",
            &items,
            Position::Name("methods".to_owned()),
            line,
        )
    };
    let facts = Facts {
        files: vec![File {
            strings: vec![
                route_of("/all", 3),
                // A call in a function's body that the rule's name matches maps nothing.
                StringUse {
                    decorator: false,
                    ..route_of("/inline", 4)
                },
                route_of("/one", 5),
                methods(constant("post"), 5),
                methods(constant("GET"), 5),
                methods(constant("POST"), 5),
                route_of("/any", 6),
                methods(Value::Unknown, 6),
            ],
            ..file("app/items.py")
        }],
        ..Facts::default()
    };
    let python_route =
        |line: u32, method: Method, path: &str| route("app/items.py", "app.items.show", line, method, Some(path));

    assert_eq!(
        read(&facts, &flask()),
        vec![
            python_route(3, get(), "items/all"),
            // Each method once, in capitals (yak-graph Python spec RT-4).
            python_route(5, post(), "items/one"),
            python_route(5, get(), "items/one"),
            python_route(6, Method::Any, "items/any"),
        ]
    );
}

#[test]
fn a_registration_gives_a_receivers_routes_its_prefix_once_for_each_registration() {
    let app = *bound("flask.Flask", "app.main.app", None);
    let items = bound("flask.Blueprint", "app.items.bp", Some(("url_prefix", "/items")));
    let child = bound("flask.Blueprint", "app.items.child", Some(("url_prefix", "/child")));
    let facts = Facts {
        files: vec![
            File {
                strings: vec![
                    python(
                        "app.items.list",
                        constant("/list"),
                        "route",
                        &items,
                        Position::Index(0),
                        3,
                    ),
                    python(
                        "app.items.detail",
                        constant("/detail"),
                        "route",
                        &child,
                        Position::Index(0),
                        7,
                    ),
                ],
                references: vec![registering("app.items.child", "register_blueprint", &items, 9)],
                ..file("app/items.py")
            },
            File {
                // The blueprint is registered twice: once with a prefix, which replaces its own, and once
                // with none, which keeps it.
                references: vec![
                    registering("app.items.bp", "register_blueprint", &app, 4),
                    registering("app.items.bp", "register_blueprint", &app, 5),
                ],
                strings: vec![registered_with("register_blueprint", &app, "url_prefix", "/v1", 4)],
                ..file("app/main.py")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(&facts, &flask()),
        vec![
            route("app/items.py", "app.items.list", 3, get(), Some("v1/list")),
            route("app/items.py", "app.items.list", 3, get(), Some("items/list")),
            // A blueprint registered on a registered one takes every level, outermost first.
            route("app/items.py", "app.items.detail", 7, get(), Some("v1/child/detail")),
            route("app/items.py", "app.items.detail", 7, get(), Some("items/child/detail")),
        ]
    );
}

#[test]
fn a_registration_that_goes_before_keeps_the_receivers_own_prefix_and_a_circle_ends() {
    let app = *bound("fastapi.FastAPI", "app.main.app", None);
    let users = bound("fastapi.APIRouter", "app.users.router", Some(("prefix", "/users")));
    let one = bound("fastapi.APIRouter", "app.loop.one", Some(("prefix", "/one")));
    let two = bound("fastapi.APIRouter", "app.loop.two", Some(("prefix", "/two")));
    let facts = Facts {
        files: vec![File {
            strings: vec![
                python(
                    "app.users.show",
                    constant("/{id}"),
                    "get",
                    &users,
                    Position::Index(0),
                    3,
                ),
                python("app.loop.show", constant("/x"), "get", &one, Position::Index(0), 4),
                registered_with("include_router", &app, "prefix", "/api", 8),
            ],
            references: vec![
                registering("app.users.router", "include_router", &app, 8),
                // Two routers registered on each other.
                registering("app.loop.one", "include_router", &two, 9),
                registering("app.loop.two", "include_router", &one, 10),
            ],
            ..file("app/main.py")
        }],
        ..Facts::default()
    };
    let fastapi = json!({
        "kind": "httpRoute",
        "calls": [{ "name": "fastapi.APIRouter.get", "method": "GET", "argument": 0 }],
        "groupCalls": [{ "name": "fastapi.APIRouter", "argument": "prefix" }],
        "decoratorsOnly": true,
        "registrations": [{ "name": "include_router", "receiver": 0, "argument": "prefix" }]
    });

    assert_eq!(
        read(&facts, &fastapi),
        vec![
            route("app/main.py", "app.users.show", 3, get(), Some("api/users/{id}")),
            // `one` is registered on `two`, which is registered on `one`: followed once round.
            route("app/main.py", "app.loop.show", 4, get(), Some("one/two/one/x")),
        ]
    );
}

#[test]
fn a_receiver_registered_through_a_call_no_rule_names_keeps_its_own_prefix() {
    let app = *bound("flask.Flask", "app.main.app", None);
    let items = bound("flask.Blueprint", "app.items.bp", Some(("url_prefix", "/items")));
    let facts = Facts {
        files: vec![File {
            strings: vec![
                python(
                    "app.items.list",
                    constant("/list"),
                    "route",
                    &items,
                    Position::Index(0),
                    3,
                ),
                registered_with("mount", &app, "url_prefix", "/api", 8),
            ],
            references: vec![registering("app.items.bp", "mount", &app, 8)],
            ..file("app/items.py")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(&facts, &flask()),
        vec![route("app/items.py", "app.items.list", 3, get(), Some("items/list"))]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- linking::routes::
```

Expected: the new tests fail: the decorator rule maps the body call, and the registered routes have no prefix.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```rust edit path=src/linking/routes.rs
<<<<<<< find
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, whose group call does not give the argument the rule names, or whose token has no name to
//! take, is an end with no path, which matches nothing.

#[cfg(test)]
mod tests;
=======
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, whose group call does not give the argument the rule names, or whose token has no name to
//! take, is an end with no path, which matches nothing.
//!
//! A rule may say that only decorators map its routes, and name a call's argument whose strings are its
//! methods (yak-graph Python spec RT-2, RT-4). A route mapped on a receiver bound to a name takes, for each
//! call that registers that name, the prefixes of the receiver it is registered on, then the
//! registration's, then its own unless the registration replaces them; with none, its own (yak-graph Python
//! spec RT-3). A call's arguments are told apart from another call's by the call they are given to, its
//! receiver, the symbol they are in and the line, which a reader gives as the call's own.

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
use super::paths::{Path, joined};
use super::{End, EndKind, Index};
use crate::facts::{Argument, File, Piece, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Method, Route, Source, Token};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
=======
use super::paths::{Path, joined};
use super::{End, EndKind, Index};
use crate::facts::{Argument, File, Piece, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Mapped, Method, Position, Registration, Route, Source, Token};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
>>>>>>> replace
<<<<<<< find
    }
}

/// What every route rule of a project gives the routes it maps, each once: the group types, the
/// attributes and calls that give prefixes, and the tokens (yak-graph spec RULE-9, RULE-13).
struct Linker<'a> {
    /// The project's facts.
    index: &'a Index<'a>,
=======
    }
}

/// A call that registers a route receiver bound to a name, with the prefix it gives (yak-graph Python spec
/// RT-3).
struct Registered<'a> {
    /// The full name of the symbol the receiver registered is bound to.
    bound: &'a str,
    /// The receiver it is registered on.
    on: Option<&'a Receiver>,
    /// The prefix it gives, where the call gives the argument the rule names.
    prefix: Option<&'a Value>,
    /// Whether that prefix replaces the registered receiver's own.
    replaces: bool,
}

/// The prefixes a route is mapped under, outermost first, or nothing when one of them cannot be read.
type Prefixes<'a> = Option<Vec<&'a Value>>;

/// What every route rule of a project gives the routes it maps, each once: the group types, the
/// attributes and calls that give prefixes, the registrations, and the tokens (yak-graph spec RULE-9,
/// RULE-13; yak-graph Python spec RT-3).
struct Linker<'a> {
    /// The project's facts.
    index: &'a Index<'a>,
>>>>>>> replace
<<<<<<< find
    group_attributes: Vec<&'a rules::Argument>,
    /// The calls whose argument is a prefix.
    group_calls: Vec<&'a rules::Argument>,
    /// The tokens, the first rule's where two rules name one text, ignoring the case of ASCII letters.
    tokens: Vec<&'a Token>,
}
=======
    group_attributes: Vec<&'a rules::Argument>,
    /// The calls whose argument is a prefix.
    group_calls: Vec<&'a rules::Argument>,
    /// The calls that register a receiver bound to a name, in the order of the files and their uses.
    registered: Vec<Registered<'a>>,
    /// The tokens, the first rule's where two rules name one text, ignoring the case of ASCII letters.
    tokens: Vec<&'a Token>,
}
>>>>>>> replace
<<<<<<< find
            groups: groups(index, &group_types),
            group_attributes: distinct(rules.iter().flat_map(|rule| &rule.group_attributes)),
            group_calls: distinct(rules.iter().flat_map(|rule| &rule.group_calls)),
            tokens,
        }
    }

    /// The route ends a call's argument makes, with the method of each rule's call that names it, under
    /// its type's groups and its receiver chain's group calls.
    fn called(&self, file: &File, string: &StringUse, argument: &Argument) -> Vec<End> {
        // Each rule maps the string by the first of its calls that names it; the same call in two rules
        // maps it once.
        let mapped = distinct(self.rules.iter().filter_map(|rule| {
            rule.calls.iter().find(|mapped| {
                names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                    && mapped.argument == argument.position
            })
        }));

        if mapped.is_empty() {
            return Vec::new();
        }

        let within = string.within.as_deref();
        let inner = called(&self.group_calls, argument.receiver.as_deref());
        let path = self
            .outer(within)
            .zip(inner)
            .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

        mapped
            .iter()
            .map(|mapped| End {
                place: self.index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path: path.clone(),
                },
            })
            .collect()
    }

    /// The prefixes of the group types whose routes include those mapped in a symbol's type; none for a
=======
            groups: groups(index, &group_types),
            group_attributes: distinct(rules.iter().flat_map(|rule| &rule.group_attributes)),
            group_calls: distinct(rules.iter().flat_map(|rule| &rule.group_calls)),
            registered: registered(index, &distinct(rules.iter().flat_map(|rule| &rule.registrations))),
            tokens,
        }
    }

    /// The route ends a call's argument makes, with the methods of each rule's call that names it, under
    /// its type's groups and its receiver chain's group calls, once for each registration of its receiver.
    fn called(&self, file: &File, string: &StringUse, argument: &Argument) -> Vec<End> {
        // Each rule maps the string by the first of its calls that names it, a rule of decorators only when
        // the call is a decorator; the same call in two rules maps it once.
        let mapped = distinct(
            self.rules
                .iter()
                .filter(|rule| string.decorator || !rule.decorators_only)
                .filter_map(|rule| {
                    rule.calls.iter().find(|mapped| {
                        names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                            && mapped.argument == argument.position
                    })
                }),
        );

        if mapped.is_empty() {
            return Vec::new();
        }

        let within = string.within.as_deref();
        let outer = self.outer(within);
        let mut ends: Vec<End> = Vec::new();

        for inner in self.prefixes(argument.receiver.as_deref(), &mut Vec::new()) {
            let path = outer
                .clone()
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            for method in mapped.iter().flat_map(|mapped| methods(file, string, argument, mapped)) {
                let end = End {
                    place: self.index.place(&file.path, within, string.line),
                    kind: EndKind::Route {
                        method,
                        path: path.clone(),
                    },
                };

                if !ends.contains(&end) {
                    ends.push(end);
                }
            }
        }

        ends
    }

    /// The prefixes a receiver chain gives a route, outermost first, once for each way its receiver is
    /// registered: the prefixes of the receiver each registration is on, its own, then the chain's own
    /// unless it replaces them; the chain's own alone when its receiver is registered nowhere. A receiver
    /// already being followed is not followed again, so registrations in a circle end (yak-graph Python
    /// spec RT-3).
    fn prefixes(&self, receiver: Option<&'a Receiver>, following: &mut Vec<&'a str>) -> Vec<Prefixes<'a>> {
        let own = called(&self.group_calls, receiver);
        let Some(bound) = receiver.and_then(|receiver| receiver.bound.as_deref()) else {
            return vec![own];
        };
        let registrations: Vec<&Registered<'a>> = self
            .registered
            .iter()
            .filter(|registered| registered.bound == bound)
            .collect();

        if registrations.is_empty() || following.contains(&bound) {
            return vec![own];
        }

        following.push(bound);

        let mut every = Vec::new();

        for registration in registrations {
            for outer in self.prefixes(registration.on, following) {
                every.push(outer.and_then(|mut prefixes| {
                    prefixes.extend(registration.prefix);

                    if !(registration.replaces && registration.prefix.is_some()) {
                        prefixes.extend(own.clone()?);
                    }

                    Some(prefixes)
                }));
            }
        }

        following.pop();
        every
    }

    /// The prefixes of the group types whose routes include those mapped in a symbol's type; none for a
>>>>>>> replace
<<<<<<< find

        Some(replaced)
    }
}

/// The path of a template under its groups' prefixes and one prefix attribute's, where there is one;
=======

        Some(replaced)
    }
}

/// The methods a call's route answers: with a method argument, one for each string the call gives it, a
/// string of no constant value meaning every method, or the rule's method when the call gives none; else
/// the rule's method (yak-graph Python spec RT-4).
fn methods(file: &File, string: &StringUse, argument: &Argument, mapped: &Mapped) -> Vec<Method> {
    let Some(position) = &mapped.method_argument else {
        return vec![mapped.method.clone()];
    };
    let mut given: Vec<Method> = Vec::new();

    for value in alongside(file, string, argument, position) {
        let method = match value {
            Value::Constant(text) => Method::Named(text.to_ascii_uppercase()),
            _ => Method::Any,
        };

        if !given.contains(&method) {
            given.push(method);
        }
    }

    if given.is_empty() {
        vec![mapped.method.clone()]
    } else {
        given
    }
}

/// The values of the strings a file gives at a position of the same call as a string's argument: the same
/// call and receiver, in the same symbol, on the same line.
fn alongside<'a>(
    file: &'a File,
    string: &StringUse,
    argument: &Argument,
    position: &Position,
) -> impl Iterator<Item = &'a Value> {
    file.strings
        .iter()
        .filter(move |other| {
            other.line == string.line
                && other.within == string.within
                && matches!(&other.site, Site::Argument(other) if other.position == *position
                    && other.call == argument.call
                    && other.receiver == argument.receiver)
        })
        .map(|other| &other.value)
}

/// The calls that register a receiver bound to a name: each use of that name's symbol as the argument a
/// registration rule names, with the prefix the same call gives, in the order of the files and their uses
/// (yak-graph Python spec RT-3).
fn registered<'a>(index: &Index<'a>, registrations: &[&'a Registration]) -> Vec<Registered<'a>> {
    let mut found = Vec::new();

    for file in index.files() {
        for reference in &file.references {
            let (Some(bound), Some(call)) = (reference.to.full.as_deref(), reference.call.as_ref()) else {
                continue;
            };

            for registration in registrations.iter().filter(|registration| {
                names_call(&registration.name, &call.call, call.receiver.as_deref())
                    && registration.receiver == call.position
            }) {
                let prefix = file
                    .strings
                    .iter()
                    .find(|string| {
                        string.line == reference.line
                            && string.within == reference.within
                            && matches!(&string.site, Site::Argument(argument) if argument.position
                                == registration.argument
                                && argument.call == call.call
                                && argument.receiver == call.receiver)
                    })
                    .map(|string| &string.value);

                found.push(Registered {
                    bound,
                    on: call.receiver.as_deref(),
                    prefix,
                    replaces: registration.replaces,
                });
            }
        }
    }

    found
}

/// The path of a template under its groups' prefixes and one prefix attribute's, where there is one;
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- linking::routes::
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the four new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/linking/routes.rs src/linking/routes/tests.rs
git commit -m "feat(links): map Python routes through decorators, registrations and methods"
```

Expected: one commit, the hooks passing.

### Task 5: a call's method argument, and same-origin calls matched in their own project

**Implements:** CALL-2, CALL-3, LNK-2, TST-3

**Test:** `cargo test --release --locked --bins -- linking::`

**Files:**
- Modify: `src/impact/possible/tests.rs`
- Modify: `src/impact_command/sample.rs`
- Modify: `src/impact_command/text.rs`
- Modify: `src/linking.rs`
- Modify: `src/linking/calls.rs`
- Modify: `src/linking/calls/tests.rs`
- Modify: `src/linking/json.rs`
- Modify: `src/linking/json/tests.rs`
- Modify: `src/linking/paths.rs`
- Modify: `src/linking/paths/tests.rs`
- Modify: `src/linking/routes.rs`
- Modify: `src/linking/tests.rs`
- Modify: `src/links_command/tests.rs`
- Modify: `src/store_reading/tests.rs`

**Interfaces:**
- Consumes: `Mapped::method_argument`, `Call::same_origin`, `routes::methods`.
- Produces: `EndKind::Call::same_origin: bool`, `linking::paths::hostless(value: &Value) -> bool`.

A call rule's method argument gives the call its method, and a call with no host, of a rule that sets same origin, matches its own project's routes alone when it declares any it matches. TST-3's own LNK-2 test is here, with facts written in the test.

- [ ] **Step 1: Write the failing tests**

The calls' test reads a `requests.request`-shaped rule; the paths' test checks which values have no host; the linking test puts a front end and an API in one project and a second API elsewhere. The other test files gain the call end's new field.

```rust edit path=src/impact/possible/tests.rs
<<<<<<< find
            kind: EndKind::Call {
                method: Method::Any,
                path: None,
            },
        }))
        .collect(),
=======
            kind: EndKind::Call {
                method: Method::Any,
                path: None,
                same_origin: false,
            },
        }))
        .collect(),
>>>>>>> replace
```

```rust edit path=src/linking/calls/tests.rs
<<<<<<< find
        kind: EndKind::Call {
            method,
            path: path.and_then(|written| form(&constant(written))),
        },
    }
}
=======
        kind: EndKind::Call {
            method,
            path: path.and_then(|written| form(&constant(written))),
            same_origin: false,
        },
    }
}
>>>>>>> replace
<<<<<<< find
            call("src/files.ts", "mock", 3, posted(), Some("files")),
        ]
    );
}
=======
            call("src/files.ts", "mock", 3, posted(), Some("files")),
        ]
    );
}

#[test]
fn takes_a_calls_method_from_its_method_argument_and_sends_a_call_with_no_host_to_its_own_server() {
    let request = |position: u32| argument(unresolved("request", &[]), position);
    let facts = Facts {
        files: vec![File {
            strings: vec![
                string("load", constant("post"), request(0), 4),
                string("load", constant("/items"), request(1), 4),
                string("load", Value::Unknown, request(0), 5),
                string("load", constant("https://api.example.com/items"), request(1), 5),
                string("load", template(&[None, Some("/items")]), request(1), 6),
            ],
            ..file("src/client.py")
        }],
        ..Facts::default()
    };
    let sent = |line: u32, method: Method, same_origin: bool| End {
        place: place("acme/web", "src/client.py", Some("load"), line),
        kind: EndKind::Call {
            method,
            path: form(&constant("items")),
            same_origin,
        },
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpCall",
                "calls": [{ "name": "request", "method": "GET", "argument": 1, "methodArgument": 0 }],
                "sameOrigin": true
            })
        ),
        vec![
            sent(4, Method::Named("POST".to_owned()), true),
            sent(5, Method::Any, false),
            sent(6, Method::Named("GET".to_owned()), false),
        ]
    );
    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "request", "argument": 1, "methodArgument": 0 }] })
        )[0],
        sent(4, Method::Named("POST".to_owned()), false)
    );
}
>>>>>>> replace
```

```rust edit path=src/linking/json/tests.rs
<<<<<<< find
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    };
    let procedure = End {
=======
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
            same_origin: false,
        },
    };
    let procedure = End {
>>>>>>> replace
```

```rust edit path=src/linking/paths/tests.rs
<<<<<<< find
//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, joined};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

=======
//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, hostless, joined};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

>>>>>>> replace
<<<<<<< find
    );
    assert_eq!(joined([&constant("/v1"), &Value::Unknown]), None);
}
=======
    );
    assert_eq!(joined([&constant("/v1"), &Value::Unknown]), None);
}

#[test]
fn a_value_has_no_host_without_a_scheme_a_double_slash_or_a_hole_before_its_first_slash() {
    for written in [
        constant("/api/items"),
        constant("api/items"),
        template(&[Some("api/items/"), None]),
    ] {
        assert!(hostless(&written), "{written:?}");
    }

    for written in [
        constant("https://api.example.com/items"),
        constant("//api.example.com/items"),
        template(&[None, Some("/items")]),
        Value::Unknown,
    ] {
        assert!(!hostless(&written), "{written:?}");
    }
}
>>>>>>> replace
```

```rust edit path=src/linking/tests.rs
<<<<<<< find
use super::paths::{Path, form};
use super::procedures::ObjectName;
use super::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, SymbolKind, Value};
=======
use super::paths::{Path, form};
use super::procedures::ObjectName;
use super::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, template, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, SymbolKind, Value};
>>>>>>> replace
<<<<<<< find
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("items/{id}"),
                    },
                },
            ],
=======
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("items/{id}"),
                        same_origin: false,
                    },
                },
            ],
>>>>>>> replace
<<<<<<< find
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    }));
    assert_eq!(
=======
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
            same_origin: false,
        },
    }));
    assert_eq!(
>>>>>>> replace
<<<<<<< find
                    kind: EndKind::Call {
                        method: method("POST"),
                        path: path("items/{id}"),
                    },
                },
                unknown: Vec::new(),
=======
                    kind: EndKind::Call {
                        method: method("POST"),
                        path: path("items/{id}"),
                        same_origin: false,
                    },
                },
                unknown: Vec::new(),
>>>>>>> replace
<<<<<<< find
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("orders"),
                    },
                },
                unknown: Vec::new(),
=======
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("orders"),
                        same_origin: false,
                    },
                },
                unknown: Vec::new(),
>>>>>>> replace
<<<<<<< find
                kind: EndKind::Call {
                    method: Method::Any,
                    path: path("items/{id}"),
                },
            },
            unknown: vec!["acme/api".to_owned()],
=======
                kind: EndKind::Call {
                    method: Method::Any,
                    path: path("items/{id}"),
                    same_origin: false,
                },
            },
            unknown: vec!["acme/api".to_owned()],
>>>>>>> replace
<<<<<<< find
            unknown: vec!["acme/db".to_owned()],
        }]
    );
}
=======
            unknown: vec!["acme/db".to_owned()],
        }]
    );
}

#[test]
fn links_a_same_origin_call_with_no_host_to_its_own_projects_route_alone_and_others_across_projects() {
    let api_rules = api_rules();
    let shop_rules: Vec<Rule> = [
        self::api_rules(),
        web_rules(),
        vec![rule(&json!({
            "kind": "httpCall",
            "calls": [{ "name": "fetch", "argument": 0 }],
            "sameOrigin": true
        }))],
    ]
    .into_iter()
    .flatten()
    .collect();
    let other = api(&[("MapGet", "items/{id}", 6), ("MapGet", "orders", 7)]);
    let shop = Facts {
        files: [
            api(&[("MapGet", "items/{id}", 6)]).files,
            web(vec![
                ("fetch", template(&[Some("/items/"), None]), 3),
                ("fetch", template(&[None, Some("/items/"), None]), 4),
                ("fetch", constant("orders"), 5),
                ("request", template(&[Some("/items/"), None]), 6),
            ])
            .files,
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..Facts::default()
    };
    let graph = link(&[
        project("acme/api", &api_rules, &other),
        project("acme/web", &shop_rules, &shop),
    ]);
    let both = |line: u32| {
        [
            ambiguous(
                call_at(line),
                route_at("acme/api", 6),
                LinkKind::Http,
                vec![route_at("acme/web", 6)],
            ),
            ambiguous(
                call_at(line),
                route_at("acme/web", 6),
                LinkKind::Http,
                vec![route_at("acme/api", 6)],
            ),
        ]
    };
    let expected: Vec<Link> = [
        vec![exact(call_at(3), route_at("acme/web", 6), LinkKind::Http)],
        Vec::from(both(4)),
        vec![exact(call_at(5), route_at("acme/api", 7), LinkKind::Http)],
        Vec::from(both(6)),
    ]
    .into_iter()
    .flatten()
    .collect();

    // The front end's call with no host goes to its own server; one built on a base URL, one its own
    // project declares no route for, and one of a rule without same origin are matched across projects.
    assert_eq!(graph.links, expected);
}
>>>>>>> replace
```

```rust edit path=src/links_command/tests.rs
<<<<<<< find
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    };
    let graph = Graph {
=======
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
            same_origin: false,
        },
    };
    let graph = Graph {
>>>>>>> replace
```

```rust edit path=src/store_reading/tests.rs
<<<<<<< find
            end(EndKind::Call {
                method: Method::Any,
                path: None,
            }),
            end(EndKind::ProcedureCall { name: None }),
            end(EndKind::Route {
=======
            end(EndKind::Call {
                method: Method::Any,
                path: None,
                same_origin: false,
            }),
            end(EndKind::ProcedureCall { name: None }),
            end(EndKind::Route {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- linking::
```

Expected: the build fails: `EndKind::Call` has no field `same_origin` and `hostless` is not found.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```rust edit path=src/impact_command/sample.rs
<<<<<<< find
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: None,
                    },
                },
                unknown: vec!["acme/api".to_owned()],
=======
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: None,
                        same_origin: false,
                    },
                },
                unknown: vec!["acme/api".to_owned()],
>>>>>>> replace
```

```rust edit path=src/impact_command/text.rs
<<<<<<< find
        EndKind::Call {
            method,
            path: Some(path),
        } => format!(
            "an HTTP call to {}{} that matched no route",
            method_text(method).map_or_default(|method| format!("{method} ")),
=======
        EndKind::Call {
            method,
            path: Some(path),
            ..
        } => format!(
            "an HTTP call to {}{} that matched no route",
            method_text(method).map_or_default(|method| format!("{method} ")),
>>>>>>> replace
```

```rust edit path=src/linking.rs
<<<<<<< find
        method: Method,
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
    },
    /// A procedure call (yak-graph spec RULE-5).
    ProcedureCall {
=======
        method: Method,
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
        /// Whether it goes to the server the page came from: a call with no host, of a rule that sets
        /// same origin (yak-graph Python spec CALL-3, LNK-2).
        same_origin: bool,
    },
    /// A procedure call (yak-graph spec RULE-5).
    ProcedureCall {
>>>>>>> replace
<<<<<<< find
}

/// Matches each call end with a path to every route end of the same path whose method agrees, and
/// gives the call ends that matched none (yak-graph spec LINK-2, LINK-5).
fn http_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let routes: Vec<(&Place, &Method, &Path)> = ends
        .iter()
=======
}

/// Matches each call end with a path to every route end of the same path whose method agrees, and
/// gives the call ends that matched none (yak-graph spec LINK-2, LINK-5). A call that goes to the server
/// the page came from matches its own project's routes alone, when it declares any it matches
/// (yak-graph Python spec LNK-2).
fn http_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let routes: Vec<(&Place, &Method, &Path)> = ends
        .iter()
>>>>>>> replace
<<<<<<< find
        let EndKind::Call {
            method,
            path: Some(path),
        } = &end.kind
        else {
            continue;
        };
        let matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && *at == path)
            .collect();

        if matched.is_empty() {
            unmatched.push(end.clone());
=======
        let EndKind::Call {
            method,
            path: Some(path),
            same_origin,
        } = &end.kind
        else {
            continue;
        };
        let mut matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && *at == path)
            .collect();

        if *same_origin && matched.iter().any(|(place, _, _)| place.project == end.place.project) {
            matched.retain(|(place, _, _)| place.project == end.place.project);
        }

        if matched.is_empty() {
            unmatched.push(end.clone());
>>>>>>> replace
```

```rust edit path=src/linking/calls.rs
<<<<<<< find
//! and the helper call's result makes none, so each such call makes one end. Where the helper's argument
//! at that position is not a string the reader reported, the result stays a call end of no value
//! (yak-graph spec RULE-17).

#[cfg(test)]
mod tests;

use super::names::{declares, names_call};
use super::paths::form;
use super::{End, EndKind, Index};
use crate::facts::{Argument, Declaration, Site, StringUse, SymbolKind};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Method};

/// The call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Call) -> Vec<End> {
=======
//! and the helper call's result makes none, so each such call makes one end. Where the helper's argument
//! at that position is not a string the reader reported, the result stays a call end of no value
//! (yak-graph spec RULE-17).
//!
//! A call of the rule that names a method argument sends the method the same call gives there, any when
//! it is not a constant (yak-graph Python spec CALL-2). A call with no host, of a rule that sets same
//! origin, goes to the server the page came from, so it is matched in its own project first (yak-graph
//! Python spec CALL-3, LNK-2).

#[cfg(test)]
mod tests;

use super::names::{declares, names_call};
use super::paths::{form, hostless};
use super::routes::methods;
use super::{End, EndKind, Index};
use crate::facts::{Argument, Declaration, Site, StringUse, SymbolKind};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Mapped, Method};

/// The call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Call) -> Vec<End> {
>>>>>>> replace
<<<<<<< find

    for file in index.files() {
        for string in &file.strings {
            let method = match &string.site {
                Site::Argument(argument) => called(rule, string, argument),
                Site::Declared(_) if form(&string.value).is_some() => {
                    held(index, rule, &globs, &file.path, string.within.as_deref())
                }
                Site::Attribute { .. } | Site::Assigned(_) | Site::Declared(_) => None,
            };

            if let Some(method) = method {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::Call {
                        method: method.clone(),
                        path: form(&string.value),
                    },
                });
            }
=======

    for file in index.files() {
        for string in &file.strings {
            let sent: Vec<Method> = match &string.site {
                Site::Argument(argument) => called(rule, string, argument)
                    .map_or_else(Vec::new, |(mapped, call)| methods(file, string, call, mapped)),
                Site::Declared(_) if form(&string.value).is_some() => {
                    held(index, rule, &globs, &file.path, string.within.as_deref())
                        .into_iter()
                        .cloned()
                        .collect()
                }
                Site::Attribute { .. } | Site::Assigned(_) | Site::Declared(_) => Vec::new(),
            };
            let same_origin = rule.same_origin && hostless(&string.value);

            for method in sent {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::Call {
                        method,
                        path: form(&string.value),
                        same_origin,
                    },
                });
            }
>>>>>>> replace
<<<<<<< find
    ends
}

/// The method of a call's argument the rule says is a path: an argument at the position a call of the rule
/// names, unless it is the result of a helper call the rule names as a format whose argument at the
/// format's position is a string; or that argument, when the helper call is passed at such a position
/// (yak-graph spec RULE-3, RULE-17).
fn called<'r>(rule: &'r Call, string: &StringUse, argument: &Argument) -> Option<&'r Method> {
    let mapped = |call: &Argument| {
        rule.calls
            .iter()
            .find(|mapped| {
                names_call(&mapped.name, &call.call, call.receiver.as_deref()) && mapped.argument == call.position
            })
            .map(|mapped| &mapped.method)
    };
    // The helper call's result, when the helper is a format given a string at the format's position.
    let result_of_format = string.helper.as_ref().is_some_and(|helper| {
=======
    ends
}

/// The call of the rule a call's argument is the path of, and the call it names: an argument at the
/// position a call of the rule names, unless it is the result of a helper call the rule names as a format
/// whose argument at the format's position is a string; or that argument, when the helper call is passed at
/// such a position, with the call it is passed to (yak-graph spec RULE-3, RULE-17).
fn called<'r, 'a>(rule: &'r Call, string: &'a StringUse, argument: &'a Argument) -> Option<(&'r Mapped, &'a Argument)> {
    let mapped = |call: &'a Argument| {
        rule.calls
            .iter()
            .find(|mapped| {
                names_call(&mapped.name, &call.call, call.receiver.as_deref()) && mapped.argument == call.position
            })
            .map(|mapped| (mapped, call))
    };
    // The helper call's result, when the helper is a format given a string at the format's position.
    let result_of_format = string.helper.as_ref().is_some_and(|helper| {
>>>>>>> replace
```

```rust edit path=src/linking/json.rs
<<<<<<< find
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::Call { method, path } => json!({
            "place": at,
            "kind": "call",
            "method": method_text(method),
=======
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::Call { method, path, .. } => json!({
            "place": at,
            "kind": "call",
            "method": method_text(method),
>>>>>>> replace
```

```rust edit path=src/linking/paths.rs
<<<<<<< find
/// The form of a string's value, or nothing when it has none: a value from run time, or a template
/// that could be any path.
pub fn form(value: &Value) -> Option<Path> {
    let mut tokens = Vec::new();

    match value {
=======
/// The form of a string's value, or nothing when it has none: a value from run time, or a template
/// that could be any path.
pub fn form(value: &Value) -> Option<Path> {
    path(&tokens(value)?)
}

/// Whether a value has no host: it is a constant or a template with no scheme, no `//` host and no hole
/// before its first constant `/`, as `/api/items` or `api/items` (yak-graph Python spec LNK-2).
pub fn hostless(value: &Value) -> bool {
    tokens(value).is_some_and(|tokens| {
        let slash = tokens.iter().position(|token| *token == SLASH);

        scheme(&tokens).is_none()
            && !tokens.starts_with(&[SLASH, SLASH])
            && !tokens[..slash.unwrap_or(tokens.len())].contains(&Token::Hole)
    })
}

/// A value's constant characters and holes, or nothing for a value from run time.
fn tokens(value: &Value) -> Option<Vec<Token>> {
    let mut tokens = Vec::new();

    match value {
>>>>>>> replace
<<<<<<< find
        Value::Unknown => return None,
    }

    path(&tokens)
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
=======
        Value::Unknown => return None,
    }

    Some(tokens)
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
>>>>>>> replace
```

```rust edit path=src/linking/routes.rs
<<<<<<< find
/// The methods a call's route answers: with a method argument, one for each string the call gives it, a
/// string of no constant value meaning every method, or the rule's method when the call gives none; else
/// the rule's method (yak-graph Python spec RT-4).
fn methods(file: &File, string: &StringUse, argument: &Argument, mapped: &Mapped) -> Vec<Method> {
    let Some(position) = &mapped.method_argument else {
        return vec![mapped.method.clone()];
    };
=======
/// The methods a call's route answers: with a method argument, one for each string the call gives it, a
/// string of no constant value meaning every method, or the rule's method when the call gives none; else
/// the rule's method (yak-graph Python spec RT-4).
pub fn methods(file: &File, string: &StringUse, argument: &Argument, mapped: &Mapped) -> Vec<Method> {
    let Some(position) = &mapped.method_argument else {
        return vec![mapped.method.clone()];
    };
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- linking::
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the three new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/impact/possible/tests.rs src/impact_command/sample.rs src/impact_command/text.rs src/linking.rs src/linking/calls.rs src/linking/calls/tests.rs src/linking/json.rs src/linking/json/tests.rs src/linking/paths.rs src/linking/paths/tests.rs src/linking/routes.rs src/linking/tests.rs src/links_command/tests.rs src/store_reading/tests.rs
git commit -m "feat(links): read a call's method argument and match same-origin calls in their own project"
```

Expected: one commit, the hooks passing.

### Task 6: Flask's placeholders and spanning parameters

**Implements:** LNK-1

**Test:** `cargo test --release --locked --bins -- linking::`

**Files:**
- Modify: `src/linking.rs`
- Modify: `src/linking/json.rs`
- Modify: `src/linking/json/tests.rs`
- Modify: `src/linking/paths.rs`
- Modify: `src/linking/paths/tests.rs`

**Interfaces:**
- Consumes: `linking::paths::{form, Segment}`.
- Produces: `Segment::Spanning`, `linking::paths::reaches(call: &Path, route: &Path) -> bool`.

`<id>` and `<int:id>` are one parameter; `<path:p>` and `{p:path}` span one or more of a call's segments, and a call matches a route its path reaches.

- [ ] **Step 1: Write the failing tests**

The paths' tests form Flask's placeholders and check what a spanning parameter reaches; the JSON test writes one.

```rust edit path=src/linking/json/tests.rs
<<<<<<< find
#[test]
fn writes_a_path_with_each_parameter_as_braces() {
    assert_eq!(path_text(&items()), "api/items/{}");
    assert_eq!(name_text(&get_item()), "dbo.getitem");
    assert_eq!(method_text(&Method::Any), None);
    assert_eq!(method_text(&Method::Named("GET".to_owned())), Some("GET"));
=======
#[test]
fn writes_a_path_with_each_parameter_as_braces() {
    assert_eq!(path_text(&items()), "api/items/{}");
    assert_eq!(
        path_text(&Path(vec![Segment::Constant("files".to_owned()), Segment::Spanning])),
        "files/{*}"
    );
    assert_eq!(name_text(&get_item()), "dbo.getitem");
    assert_eq!(method_text(&Method::Any), None);
    assert_eq!(method_text(&Method::Named("GET".to_owned())), Some("GET"));
>>>>>>> replace
```

```rust edit path=src/linking/paths/tests.rs
<<<<<<< find
//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, hostless, joined};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

=======
//! Each step of the form both sides of an HTTP link are compared in (yak-graph spec LINK-2, TEST-3).

use super::{Path, Segment, form, hostless, joined, reaches};
use crate::facts::Value;
use crate::linking::sample::{constant, template};

>>>>>>> replace
<<<<<<< find
        assert!(!hostless(&written), "{written:?}");
    }
}
=======
        assert!(!hostless(&written), "{written:?}");
    }
}

#[test]
fn makes_flasks_placeholders_one_parameter_and_a_path_placeholder_one_that_spans_segments() {
    for written in ["items/<id>", "items/<int:id>"] {
        assert_eq!(
            form(&constant(written)),
            Some(path(&[Some("items"), None])),
            "{written}"
        );
    }

    for written in ["files/<path:rest>", "files/{rest:path}"] {
        assert_eq!(
            form(&constant(written)),
            Some(Path(vec![Segment::Constant("files".to_owned()), Segment::Spanning])),
            "{written}"
        );
    }
}

#[test]
fn a_spanning_parameter_reaches_one_or_more_segments_of_a_calls_path() {
    let reached = |call: &str, route: &str| {
        reaches(
            &form(&constant(call)).unwrap_or_else(|| panic!("{call} has a form")),
            &form(&constant(route)).unwrap_or_else(|| panic!("{route} has a form")),
        )
    };

    assert!(reached("files/a", "files/<path:rest>"));
    assert!(reached("files/a/b", "files/{rest:path}"));
    assert!(!reached("files", "files/<path:rest>"));
    assert!(reached("files/a/b/raw", "files/<path:rest>/raw"));
    assert!(!reached("files/raw", "files/<path:rest>/raw"));
    assert!(reached("items/{0}", "items/<int:id>"));
    assert!(!reached("items/7/more", "items/<int:id>"));
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- linking::
```

Expected: the build fails: `Segment` has no variant `Spanning` and `reaches` is not found.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```rust edit path=src/linking.rs
<<<<<<< find

use std::collections::{BTreeMap, BTreeSet};

use paths::Path;
use procedures::ObjectName;

use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
=======

use std::collections::{BTreeMap, BTreeSet};

use paths::{Path, reaches};
use procedures::ObjectName;

use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
>>>>>>> replace
<<<<<<< find
        };
        let mut matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && *at == path)
            .collect();

        if *same_origin && matched.iter().any(|(place, _, _)| place.project == end.place.project) {
=======
        };
        let mut matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && reaches(path, at))
            .collect();

        if *same_origin && matched.iter().any(|(place, _, _)| place.project == end.place.project) {
>>>>>>> replace
```

```rust edit path=src/linking/json.rs
<<<<<<< find
    })
}

/// A path's text: its segments joined by `/`, a parameter written `{}`.
pub fn path_text(path: &Path) -> String {
    path.0
        .iter()
        .map(|segment| match segment {
            Segment::Constant(text) => text.as_str(),
            Segment::Parameter => "{}",
        })
        .collect::<Vec<_>>()
        .join("/")
=======
    })
}

/// A path's text: its segments joined by `/`, a parameter written `{}` and one that spans segments `{*}`.
pub fn path_text(path: &Path) -> String {
    path.0
        .iter()
        .map(|segment| match segment {
            Segment::Constant(text) => text.as_str(),
            Segment::Parameter => "{}",
            Segment::Spanning => "{*}",
        })
        .collect::<Vec<_>>()
        .join("/")
>>>>>>> replace
```

```rust edit path=src/linking/paths.rs
<<<<<<< find
//! comes before the first constant `/`, as `${base}/items`, is a base URL and a path: the hole and what
//! comes before it are dropped. A template with a hole and no constant `/` after it could be any path,
//! so it has no form, and its end is unknown. Every other hole stands within its segment.

#[cfg(test)]
mod tests;
=======
//! comes before the first constant `/`, as `${base}/items`, is a base URL and a path: the hole and what
//! comes before it are dropped. A template with a hole and no constant `/` after it could be any path,
//! so it has no form, and its end is unknown. Every other hole stands within its segment.
//!
//! Flask's placeholders, `<id>` and `<int:id>`, are one parameter each; Flask's `<path:p>` and
//! `FastAPI`'s `{p:path}` span segments, and a route's path with one reaches a call's path with one or
//! more segments in its place (yak-graph Python spec LNK-1).

#[cfg(test)]
mod tests;
>>>>>>> replace
<<<<<<< find
    Constant(String),
    /// A placeholder or a template's hole.
    Parameter,
}

/// A constant character of a string's value, or one of a template's holes.
=======
    Constant(String),
    /// A placeholder or a template's hole.
    Parameter,
    /// A placeholder that spans one or more segments, as `<path:p>` or `{p:path}`.
    Spanning,
}

/// A constant character of a string's value, or one of a template's holes.
>>>>>>> replace
<<<<<<< find
    }

    Some(tokens)
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
=======
    }

    Some(tokens)
}

/// Whether a call's path reaches a route's: each segment the same, the route's spanning parameter taking
/// one or more of the call's segments.
pub fn reaches(call: &Path, route: &Path) -> bool {
    spans(&call.0, &route.0)
}

/// Whether the call's segments reach the route's.
fn spans(call: &[Segment], route: &[Segment]) -> bool {
    match route.split_first() {
        None => call.is_empty(),
        Some((Segment::Spanning, rest)) => (1..=call.len()).any(|taken| spans(&call[taken..], rest)),
        Some((segment, rest)) => call
            .split_first()
            .is_some_and(|(first, others)| first == segment && spans(others, rest)),
    }
}

/// The form of several values joined, outermost first, as a route's prefixes and its template; nothing
>>>>>>> replace
<<<<<<< find
    (letter && tokens[colon..].starts_with(&[Token::Character(':'), SLASH, SLASH])).then_some(colon + 3)
}

/// A segment's form: a parameter when it holds a hole or a placeholder, else its text in lower case.
fn segment(tokens: &[Token]) -> Segment {
    let text: Option<String> = tokens
        .iter()
=======
    (letter && tokens[colon..].starts_with(&[Token::Character(':'), SLASH, SLASH])).then_some(colon + 3)
}

/// A segment's form: a spanning parameter when it is a placeholder that spans segments, a parameter when
/// it holds a hole or another placeholder, else its text in lower case.
fn segment(tokens: &[Token]) -> Segment {
    let text: Option<String> = tokens
        .iter()
>>>>>>> replace
<<<<<<< find
        .collect();

    match text {
        Some(text) if !is_placeholder(&text) => Segment::Constant(text.to_lowercase()),
        _ => Segment::Parameter,
    }
}

/// Whether a segment's text is a placeholder: a `{` with a `}` after it, as `{id}` or `{id:int}`, or a
/// `:` at its start, as `:id`.
fn is_placeholder(text: &str) -> bool {
    text.starts_with(':') || text.find('{').is_some_and(|open| text[open..].contains('}'))
}
=======
        .collect();

    match text {
        Some(text) if is_spanning(&text) => Segment::Spanning,
        Some(text) if !is_placeholder(&text) => Segment::Constant(text.to_lowercase()),
        _ => Segment::Parameter,
    }
}

/// Whether a segment's text is a placeholder: a `{` with a `}` after it, as `{id}` or `{id:int}`, a `<`
/// with a `>` after it, as `<id>` or `<int:id>`, or a `:` at its start, as `:id`.
fn is_placeholder(text: &str) -> bool {
    text.starts_with(':')
        || text.find('{').is_some_and(|open| text[open..].contains('}'))
        || text.find('<').is_some_and(|open| text[open..].contains('>'))
}

/// Whether a segment's text is a placeholder that spans segments: Flask's `<path:p>` or `FastAPI`'s
/// `{p:path}`.
fn is_spanning(text: &str) -> bool {
    (text.starts_with("<path:") && text.ends_with('>')) || (text.starts_with('{') && text.ends_with(":path}"))
}
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- linking::
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the two new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/linking.rs src/linking/json.rs src/linking/json/tests.rs src/linking/paths.rs src/linking/paths/tests.rs
git commit -m "feat(links): read Flask's placeholders and parameters that span segments"
```

Expected: one commit, the hooks passing.

### Task 7: a Python import lands on the publishing project's module

**Implements:** PKG-4, PKG-1

**Test:** `cargo test --release --locked --bins -- linking::packages:: impact::`

**Files:**
- Modify: `src/impact/tests.rs`
- Modify: `src/impact/walk.rs`
- Modify: `src/linking/packages.rs`
- Modify: `src/linking/packages/tests.rs`

**Interfaces:**
- Consumes: `Target::module`, `Published::modules`, `linking::packages::landed`.
- Produces: `linking::packages::module_landed`, and a `.py` file or `pyproject.toml` in the impact walk's Python package.

An import of a module outside the project lands in each publisher whose top-level modules hold its first name: on the member, else the class, else the module, else the package. A changed Python file reaches its project's Python package.

- [ ] **Step 1: Write the failing tests**

The packages' test lands four imports at each depth and one no publisher holds; the impact test asks about a Python file and a TypeScript file in one project.

```rust edit path=src/impact/tests.rs
<<<<<<< find
}

#[test]
fn a_link_to_an_export_reaches_from_its_own_file_and_not_from_another_file_exporting_its_name() {
    let web = Facts {
        files: vec![
=======
}

#[test]
fn a_change_to_a_python_file_reaches_the_python_package_of_its_project_and_not_its_npm_package() {
    let app = Facts {
        files: vec![file("src/shared/models.py"), file("web/main.ts")],
        ..Facts::default()
    };
    let projects = [project("acme/app", &[], &app)];
    let graph = Graph {
        ends: vec![
            publication("acme/app", "pyproject.toml", Ecosystem::Python, "acme-shared"),
            publication("acme/app", "package.json", Ecosystem::Npm, "@acme/web"),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "src/shared/models.py"),
        vec![place("acme/app", "pyproject.toml", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "web/main.ts"),
        vec![place("acme/app", "package.json", None, 0)]
    );
}

#[test]
fn a_link_to_an_export_reaches_from_its_own_file_and_not_from_another_file_exporting_its_name() {
    let web = Facts {
        files: vec![
>>>>>>> replace
```

```rust edit path=src/linking/packages/tests.rs
<<<<<<< find
            exact(place("acme/client", "Tools/Tools.csproj", None, 7), "2.1.0"),
        ]
    );
}
=======
            exact(place("acme/client", "Tools/Tools.csproj", None, 7), "2.1.0"),
        ]
    );
}

#[test]
fn lands_a_python_import_on_the_member_class_or_module_of_its_dotted_name_or_on_the_package() {
    // `shared.models.Item.save` is declared; `shared.models.Item.gone` is not, so it lands on its class;
    // `shared.models.missing` on its module; `shared.absent.thing` on the package; and an import of a
    // module no publisher holds lands nowhere.
    let reference = |module: &str, name: &str, line: u32| Reference {
        within: Some("app.jobs.run".to_owned()),
        to: Target {
            module: Some(module.to_owned()),
            ..unresolved(name, &[])
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let app = Facts {
        files: vec![File {
            references: vec![
                reference("shared.models", "shared.models.Item.save", 5),
                reference("shared.models", "shared.models.Item.gone", 6),
                reference("shared.models", "shared.models.missing", 7),
                reference("shared.absent", "shared.absent.thing", 8),
                reference("other.models", "other.models.Item", 9),
            ],
            ..file("app/jobs.py")
        }],
        dependencies: vec![dependency(
            Ecosystem::Python,
            "Acme-Shared",
            ">=1.0",
            "requirements.txt",
            2,
        )],
        ..Facts::default()
    };
    let module = Declaration {
        kind: SymbolKind::Module,
        name: "src.shared.models".to_owned(),
        namespace: None,
        within: None,
        arity: 0,
        line: 1,
    };
    let shared = Facts {
        files: vec![File {
            declarations: vec![
                module,
                top_type("src.shared.models", "Item", 3),
                Declaration {
                    kind: SymbolKind::Member,
                    name: "save".to_owned(),
                    namespace: None,
                    within: Some("src.shared.models.Item".to_owned()),
                    arity: 0,
                    line: 4,
                },
            ],
            ..file("src/shared/models.py")
        }],
        published: vec![Published {
            modules: vec!["src/shared".to_owned()],
            ..published(Ecosystem::Python, "acme_shared", "1.0.0", "pyproject.toml", 2)
        }],
        ..Facts::default()
    };
    let graph = link(&[project("acme/app", &[], &app), project("acme/shared", &[], &shared)]);
    let run = |line: u32| place("acme/app", "app/jobs.py", Some("app.jobs.run"), line);
    let models = |symbol: &str, line: u32| place("acme/shared", "src/shared/models.py", Some(symbol), line);
    let exact = |from: Place, to: Place| Link {
        from,
        to,
        kind: package(">=1.0", "1.0.0"),
        state: State::Exact,
    };
    let pyproject = place("acme/shared", "pyproject.toml", None, 2);

    assert_eq!(
        graph.links,
        vec![
            exact(run(5), models("src.shared.models.Item.save", 4)),
            exact(run(6), models("src.shared.models.Item", 3)),
            exact(run(7), models("src.shared.models", 1)),
            exact(run(8), pyproject.clone()),
            exact(place("acme/app", "requirements.txt", None, 2), pyproject),
        ]
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- linking::packages:: impact::
```

Expected: `lands_a_python_import_on_the_member_class_or_module_of_its_dotted_name_or_on_the_package` finds no landing, and the Python file reaches the npm package.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```rust edit path=src/impact/walk.rs
<<<<<<< find
    chain.iter().map(|step| (order(&step.place), &step.how))
}

/// The ecosystem whose package a file is part of: `NuGet`'s for C#'s files, npm's for every other.
fn ecosystem_of(file: &str) -> Ecosystem {
    let extension = file
        .rsplit_once('/')
        .map_or(file, |(_, name)| name)
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("cs" | "csproj" | "props") => Ecosystem::NuGet,
        _ => Ecosystem::Npm,
    }
}
=======
    chain.iter().map(|step| (order(&step.place), &step.how))
}

/// The ecosystem whose package a file is part of: `NuGet`'s for C#'s files, Python's for Python's files and
/// a `pyproject.toml` (yak-graph Python spec PKG-1), npm's for every other.
fn ecosystem_of(file: &str) -> Ecosystem {
    let name = file.rsplit_once('/').map_or(file, |(_, name)| name);
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("cs" | "csproj" | "props") => Ecosystem::NuGet,
        Some("py") => Ecosystem::Python,
        _ if name == "pyproject.toml" => Ecosystem::Python,
        _ => Ecosystem::Npm,
    }
}
>>>>>>> replace
```

```rust edit path=src/linking/packages.rs
<<<<<<< find
//! package as a whole (yak-graph spec RULE-6, LINK-4). An import of a TypeScript or JavaScript package
//! lands on the source file its entry point leads to in the publisher, by the existing reading's mapping
//! of build output back to source.
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
=======
//! package as a whole (yak-graph spec RULE-6, LINK-4). An import of a TypeScript or JavaScript package
//! lands on the source file its entry point leads to in the publisher, by the existing reading's mapping
//! of build output back to source.
//!
//! A Python import of a module outside the project lands in each publisher whose top-level modules
//! hold the first name of the module it names: on the symbol of its dotted name there, else the class
//! or module that holds it, else the package as a whole (yak-graph Python spec PKG-4).
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
>>>>>>> replace
<<<<<<< find
use std::collections::BTreeSet;

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Entry, Published};
use crate::imports::EVERY;

/// The packages the project depends on and those it publishes, as link ends.
=======
use std::collections::BTreeSet;

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Entry, File, Published, Reference};
use crate::imports::EVERY;

/// The packages the project depends on and those it publishes, as link ends.
>>>>>>> replace
<<<<<<< find
    for file in index.files() {
        for reference in &file.references {
            let to = &reference.to;
            let Some(holder) = &to.package else {
                continue;
            };
=======
    for file in index.files() {
        for reference in &file.references {
            let to = &reference.to;

            if let Some(module) = &to.module {
                links.extend(module_landed(index, file, reference, module, dependency, publishers));
                continue;
            }

            let Some(holder) = &to.package else {
                continue;
            };
>>>>>>> replace
<<<<<<< find
    links
}

/// The entry point of a package an import names, in its publisher's source, where the import names one
/// and the publisher's reader could tell (yak-graph spec LINK-4).
fn served<'p>(published: &'p Published, subpath: Option<&str>) -> Option<&'p Entry> {
=======
    links
}

/// Where a Python reference to a module outside the project lands, when a publisher of the dependency
/// given holds the module's first name among its top-level modules: in each such publisher, on the symbol
/// of the reference's dotted name, else the nearest symbol that holds it, out to the module, else the
/// package as a whole. One publisher is exact, several ambiguous (yak-graph Python spec PKG-4).
fn module_landed(
    index: &Index<'_>,
    file: &File,
    reference: &Reference,
    module: &str,
    dependency: &Dependency,
    publishers: &[(&Index<'_>, &Published)],
) -> Vec<Link> {
    let top = module.split('.').next().unwrap_or(module);
    let mut targets: Vec<(Place, LinkKind)> = publishers
        .iter()
        .filter(|(_, published)| published.ecosystem == Ecosystem::Python)
        .filter_map(|(other, published)| {
            let base = provided(published, top)?;
            // The reference's dotted name and its module's, as the publisher names them from its root.
            let full = format!("{base}{}", reference.to.name.strip_prefix(top).unwrap_or_default());
            let outermost = format!("{base}{}", module.strip_prefix(top).unwrap_or_default());
            let place = std::iter::successors(Some(full.as_str()), |name| {
                name.rfind('.')
                    .map(|dot| &name[..dot])
                    .filter(|name| name.len() >= outermost.len())
            })
            .find_map(|name| {
                other
                    .find(name)
                    .map(|(path, declaration)| other.place(path, Some(name), declaration.line))
            })
            .unwrap_or_else(|| other.place(&published.file, None, published.line));

            Some((place, package(dependency, published)))
        })
        .collect();

    targets.sort();
    targets.dedup();

    let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

    linked(
        &index.place(&file.path, reference.within.as_deref(), reference.line),
        targets,
        ambiguous,
    )
}

/// The dotted name, from the publisher's root, of its top-level module of the name given, as `src.shared`
/// for `shared` under `src/` (yak-graph Python spec PKG-1, PYF-1a).
fn provided(published: &Published, top: &str) -> Option<String> {
    published.modules.iter().find_map(|path| {
        let path = path.strip_suffix(".py").unwrap_or(path);
        let name = path.rsplit_once('/').map_or(path, |(_, name)| name);

        (name == top).then(|| path.replace('/', "."))
    })
}

/// The entry point of a package an import names, in its publisher's source, where the import names one
/// and the publisher's reader could tell (yak-graph spec LINK-4).
fn served<'p>(published: &'p Published, subpath: Option<&str>) -> Option<&'p Entry> {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- linking::packages:: impact::
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the two new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/impact/tests.rs src/impact/walk.rs src/linking/packages.rs src/linking/packages/tests.rs
git commit -m "feat(links): land a Python import on the publishing project's module"
```

Expected: one commit, the hooks passing.

### Task 8: a place reached through a use with several candidates is ambiguous

**Implements:** LNK-3

**Test:** `cargo test --release --locked --bins -- impact`

**Files:**
- Modify: `src/impact.rs`
- Modify: `src/impact/tests.rs`
- Modify: `src/impact/walk.rs`
- Modify: `src/impact_command/document.rs`
- Modify: `src/impact_command/document/tests.rs`
- Modify: `src/impact_command/text.rs`
- Modify: `src/impact_command/text/tests.rs`

**Interfaces:**
- Consumes: `Reference::candidates`, `impact::walk::Dependents`.
- Produces: `How::Candidate { others: Vec<Place> }`, written in the answer's JSON and text.

A use the reader could not pin down depends on each candidate, as one of several naming the others; a use of an interface reached from it stays ambiguous.

- [ ] **Step 1: Write the failing tests**

The impact test changes one of two candidate methods and an override of a candidate; the document's and the text's tests write the new step.

```rust edit path=src/impact/tests.rs
<<<<<<< find

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Dependency, Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

/// A use of a symbol, in the symbol of the full name given or outside every symbol.
=======

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Dependency, Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type, unresolved};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

/// A use of a symbol, in the symbol of the full name given or outside every symbol.
>>>>>>> replace
<<<<<<< find
}

#[test]
fn a_use_of_an_export_several_other_files_declare_depends_on_each_of_them() {
    let web = Facts {
        files: vec![
=======
}

#[test]
fn a_use_with_several_candidates_reaches_each_as_ambiguous_naming_the_others() {
    let candidates = |within: &str, line: u32, names: &[&str]| Reference {
        candidates: names.iter().map(|name| (*name).to_owned()).collect(),
        ..reference(Some(within), unresolved("save", &[]), line)
    };
    let app = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("app.models", "Base", 1),
                    declared(SymbolKind::Member, "app.models.Base", "save", 2),
                    top_type("app.models", "A", 4),
                    declared(SymbolKind::Member, "app.models.A", "save", 5),
                    top_type("app.models", "B", 7),
                    declared(SymbolKind::Member, "app.models.B", "save", 8),
                ],
                relations: vec![relation("app.models.A.save", resolved("save", "app.models.Base.save"))],
                ..file("app/models.py")
            },
            File {
                declarations: vec![
                    declared(SymbolKind::Function, "app.jobs", "run", 3),
                    declared(SymbolKind::Function, "app.jobs", "other", 7),
                ],
                references: vec![
                    candidates("app.jobs.run", 4, &["app.models.A.save", "app.models.B.save"]),
                    candidates("app.jobs.other", 8, &["app.models.Base.save"]),
                ],
                ..file("app/jobs.py")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/app", &[], &app)];
    let none = graph(Vec::new());
    let saved = place("acme/app", "app/models.py", Some("app.models.A.save"), 5);
    let run = place("acme/app", "app/jobs.py", Some("app.jobs.run"), 3);
    let other = place("acme/app", "app/jobs.py", Some("app.jobs.other"), 7);

    assert_eq!(
        ask(&projects, &none, "acme/app", "app/models.py", Some("A.save")).affected,
        vec![
            reached(
                &[
                    (&saved, How::Changed),
                    (
                        &run,
                        How::Candidate {
                            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
                        }
                    )
                ],
                true
            ),
            reached(
                &[
                    (&saved, How::Changed),
                    (
                        &other,
                        How::Through {
                            member: "app.models.Base.save".to_owned(),
                            ambiguous: true,
                        }
                    )
                ],
                true
            ),
        ]
    );
}

#[test]
fn a_use_of_an_export_several_other_files_declare_depends_on_each_of_them() {
    let web = Facts {
        files: vec![
>>>>>>> replace
```

```rust edit path=src/impact_command/document/tests.rs
<<<<<<< find

use serde_json::json;

use super::printed;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

=======

use serde_json::json;

use super::{how, printed};
use crate::impact::How;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::linking::sample::place;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

>>>>>>> replace
<<<<<<< find
    assert_eq!(document["projects"][0]["commit"], json!(null));
    assert_eq!(document["projects"][0]["changed"], json!(null));
}
=======
    assert_eq!(document["projects"][0]["commit"], json!(null));
    assert_eq!(document["projects"][0]["changed"], json!(null));
}

#[test]
fn holds_a_candidates_others_by_their_places() {
    assert_eq!(
        how(&How::Candidate {
            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
        }),
        json!({
            "kind": "candidate",
            "others": [{ "project": "acme/app", "file": "app/models.py", "symbol": "app.models.B.save", "line": 8 }],
        })
    );
}
>>>>>>> replace
```

```rust edit path=src/impact_command/text/tests.rs
<<<<<<< find
//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! and that nothing else depends on a place only when nothing was missed (yak-graph spec CMD-1, IMP-5).

use super::printed;
use crate::facts::Note;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

=======
//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! and that nothing else depends on a place only when nothing was missed (yak-graph spec CMD-1, IMP-5).

use super::{how, printed};
use crate::facts::Note;
use crate::impact::How;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::linking::sample::place;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

>>>>>>> replace
<<<<<<< find

    assert!(text.contains("    git could not tell its commit\n"), "{text}");
}
=======

    assert!(text.contains("    git could not tell its commit\n"), "{text}");
}

#[test]
fn names_a_candidates_others_or_says_it_is_the_one_left() {
    assert_eq!(
        how(&How::Candidate {
            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
        }),
        "may reference the step before, one of several candidates with acme/app app/models.py:8 app.models.B.save"
    );
    assert_eq!(
        how(&How::Candidate { others: Vec::new() }),
        "may reference the step before, the one candidate the reader could not confirm"
    );
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```bash
cargo test --release --locked --bins -- impact
```

Expected: the build fails: `How` has no variant `Candidate`.

- [ ] **Step 3: Write the code**

The code below, as the task's opening says.

```rust edit path=src/impact.rs
<<<<<<< find
//! The answer follows uses backwards: a place depends on what it references; on what it implements,
//! extends or overrides; on each member that implements an interface or base member it uses; and
//! on the place a link from it reaches. Each place is listed once, at the shortest chain that reaches it,
//! and a place only an ambiguous link reaches is marked so (yak-graph spec IMP-1, IMP-3, IMP-4). The call
//! sites that may reach a changed or affected route or procedure are listed apart, and the answer is cut
//! at its limit (yak-graph spec IMP-4, IMP-6).

=======
//! The answer follows uses backwards: a place depends on what it references; on what it implements,
//! extends or overrides; on each member that implements an interface or base member it uses; and
//! on the place a link from it reaches. Each place is listed once, at the shortest chain that reaches it,
//! and a place only an ambiguous link, or a use with several candidates, reaches is marked so (yak-graph
//! spec IMP-1, IMP-3, IMP-4; yak-graph Python spec LNK-3). The call
//! sites that may reach a changed or affected route or procedure are listed apart, and the answer is cut
//! at its limit (yak-graph spec IMP-4, IMP-6).

>>>>>>> replace
<<<<<<< find
        /// Whether its use of that member is one of several matches of an ambiguous link (yak-graph
        /// spec IMP-4).
        ambiguous: bool,
    },
    /// A link joins it to the place before.
    Link {
=======
        /// Whether its use of that member is one of several matches of an ambiguous link (yak-graph
        /// spec IMP-4).
        ambiguous: bool,
    },
    /// It may reference the place before: one of the symbols the reader could not choose between
    /// (yak-graph Python spec PYF-7, LNK-3).
    Candidate {
        /// The other candidates' places.
        others: Vec<Place>,
    },
    /// A link joins it to the place before.
    Link {
>>>>>>> replace
```

```rust edit path=src/impact/walk.rs
<<<<<<< find
            };
            for file in &project.facts.files {
                for reference in &file.references {
                    // Only a use the reader resolved to a symbol of the project names one; a use of a
                    // package's symbol reaches its publisher by a package link (yak-graph spec LINK-4).
                    let Some(full) = reference
=======
            };
            for file in &project.facts.files {
                for reference in &file.references {
                    // A use the reader could not pin down to one symbol may depend on each candidate
                    // (yak-graph Python spec LNK-3).
                    if !reference.candidates.is_empty() {
                        let from = place(&file.path, reference.within.as_deref(), reference.line);
                        let candidates = candidates(own, &file.path, &reference.candidates, place);

                        for candidate in &candidates {
                            let others = candidates.iter().filter(|other| *other != candidate).cloned().collect();

                            dependents.add(candidate.clone(), from.clone(), How::Candidate { others });
                        }

                        continue;
                    }

                    // Only a use the reader resolved to a symbol of the project names one; a use of a
                    // package's symbol reaches its publisher by a package link (yak-graph spec LINK-4).
                    let Some(full) = reference
>>>>>>> replace
<<<<<<< find

        // A place that uses an interface or base member, in its own project or through a link from
        // another, depends on each member that implements or overrides it; read once every use and link
        // is in. A use through an ambiguous link stays ambiguous (yak-graph spec IMP-4).
        for (member, base, full) in implementations {
            let users: Vec<(Place, bool)> = dependents
                .on
=======

        // A place that uses an interface or base member, in its own project or through a link from
        // another, depends on each member that implements or overrides it; read once every use and link
        // is in. A use through an ambiguous link, or one of several candidates, stays ambiguous (yak-graph
        // spec IMP-4; yak-graph Python spec LNK-3).
        for (member, base, full) in implementations {
            let users: Vec<(Place, bool)> = dependents
                .on
>>>>>>> replace
<<<<<<< find
                .filter_map(|(user, how)| match how {
                    How::Reference => Some((user.clone(), false)),
                    How::Link { state, .. } => Some((user.clone(), matches!(state, State::Ambiguous { .. }))),
                    _ => None,
                })
                .collect();
=======
                .filter_map(|(user, how)| match how {
                    How::Reference => Some((user.clone(), false)),
                    How::Link { state, .. } => Some((user.clone(), matches!(state, State::Ambiguous { .. }))),
                    How::Candidate { .. } => Some((user.clone(), true)),
                    _ => None,
                })
                .collect();
>>>>>>> replace
<<<<<<< find
                            state: State::Ambiguous { .. },
                            ..
                        } | How::Through { ambiguous: true, .. }
                    );

                    if (exact && ambiguous) || chains.contains_key(&place) {
=======
                            state: State::Ambiguous { .. },
                            ..
                        } | How::Through { ambiguous: true, .. }
                            | How::Candidate { .. }
                    );

                    if (exact && ambiguous) || chains.contains_key(&place) {
>>>>>>> replace
<<<<<<< find
    }
}

/// A chain's steps as keys that compare step by step: each place in an answer's order, then how it was
/// reached.
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
=======
    }
}

/// The places of the candidates of a use in the file given that the project declares, each at its
/// declaration (yak-graph Python spec LNK-3).
fn candidates(
    own: &Symbols<'_>,
    file: &str,
    names: &[String],
    place: impl Fn(&str, Option<&str>, u32) -> Place,
) -> Vec<Place> {
    names
        .iter()
        .filter(|full| own.kind(full).is_some())
        .flat_map(|full| {
            own.used(file, full)
                .into_iter()
                .map(|declaring| place(declaring, Some(full), 0))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// A chain's steps as keys that compare step by step: each place in an answer's order, then how it was
/// reached.
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
>>>>>>> replace
```

```rust edit path=src/impact_command/document.rs
<<<<<<< find
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `link` of a kind and state, or `published` as the package the step before is part of.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
=======
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `candidate` with the other candidates' places, a `link` of a kind and state, or `published`
/// as the package the step before is part of.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
>>>>>>> replace
<<<<<<< find
            "kind": "through",
            "member": member,
            "ambiguous": ambiguous,
        }),
        How::Link { kind, state } => json!({
            "kind": "link",
=======
            "kind": "through",
            "member": member,
            "ambiguous": ambiguous,
        }),
        How::Candidate { others } => json!({
            "kind": "candidate",
            "others": others.iter().map(json::place).collect::<Vec<_>>(),
        }),
        How::Link { kind, state } => json!({
            "kind": "link",
>>>>>>> replace
```

```rust edit path=src/impact_command/text.rs
<<<<<<< find
            "uses {member}, which the step before implements or overrides{}",
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before is part of".to_owned(),
    }
=======
            "uses {member}, which the step before implements or overrides{}",
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Candidate { others } if others.is_empty() => {
            "may reference the step before, the one candidate the reader could not confirm".to_owned()
        }
        How::Candidate { others } => format!(
            "may reference the step before, one of several candidates with {}",
            others.iter().map(shown).collect::<Vec<_>>().join(", ")
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before is part of".to_owned(),
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```bash
cargo test --release --locked --bins -- impact
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
```

Expected: every test passes, the three new tests among them; `cargo fmt --check` prints nothing; clippy reports no warning.

- [ ] **Step 5: Commit**

```bash
git add src/impact.rs src/impact/tests.rs src/impact/walk.rs src/impact_command/document.rs src/impact_command/document/tests.rs src/impact_command/text.rs src/impact_command/text/tests.rs
git commit -m "feat(impact): mark a place reached through a use with several candidates ambiguous"
```

Expected: one commit, the hooks passing.

# MCP server 2: the three explain tools: implementation plan

**Goal:** The server answers three more tools, `explain_export`, `explain_file` and `import_path`, each a
view of one reading, with the commands `explain-export`, `explain-file` and `import-path` printing the
same documents; the tools are checked against fallow's trace tools and timed beside them.

**Architecture:** One new module, `src/explain.rs`, holds a `Question` and `explain::document(Start,
&Question)`, which reads the checkout once, as `entry_points::document` does, and builds the answer from
what the reading holds: `resolved`, `uses`, `entries`, the scripts' exports and their counts of imports
that cannot be followed, and the dead-code findings `findings::counted` gives. The commands print it
pretty, and the server adds the three tools to its list, which run it on the worker, cut it, and add
`checkout`, `place` and `cut` as for the other four.

**Spec:** docs/specs/2026-12-12-mcp-server-design.md

**Implements:** TOOL-5, TOOL-6, TOOL-7, TOOL-8, CLI-1, CLI-3, CHK-5, ANS-4, VER-1, VER-2, VER-3, FLOOR-1 to FLOOR-5, PACE-1 to PACE-4, PR-2

## Global constraints

- The analyzer only reads: the three tools write nothing and declare `readOnlyHint` true (ANS-5), as the
  list already does for every tool.
- Each explain answer is computed from one reading, with no reading of its own, no base, and no
  complexity, duplication or cycle looked for (TOOL-8).
- A list the server cuts is cut at 500 entries and the answer kept under 60,000 characters (ANS-3); a
  hop list is never cut (TOOL-7).
- A path argument (`path`, `from`, `to`) is relative to the root, with `/` between folders; one that
  leaves the root or holds a `\` is refused (CHK-5).
- The interface version stays 1 (VER-1); the documents are outside it (VER-2).
- The comparison's judged list and every private repository's name stay in the report folder, never in
  the repository (FLOOR-5; CONTRIBUTING.md).
- clippy pedantic with `-D warnings`; no `unwrap` outside tests (CONTRIBUTING.md).

## The decisions this plan makes

1. **Three code tasks and two live checks.** Task 1 builds the module and its commands, Task 2 the
   tools, Task 3 the guide; Task 4 is the comparison with fallow (FLOOR-1 to FLOOR-5) and Task 5 the
   timing (PACE-1 to PACE-4), each checked by hand, as plan 1's Task 4 was.
2. **One module, one question type.** `explain::Question` is `Export { path, name }`, `File { path }`
   or `Path { from, to }`; `explain::run` prints `explain::document`'s answer for the commands, and the
   server calls `explain::document` with the `Start` its checkout gives (CLI-1). `document` checks each
   path with the new `narrow::path_from_root` (a leading `./` dropped, then `narrow::refuse_leaving`)
   before it reads, so the commands and the tools refuse the same paths (CHK-5).
3. **A value and a type that share a name are one export in the reading.** The scripts' reader merges
   them as it records an export (`src/imports.rs`, where a second export of a name found already only
   clears `is_type`), so the reading holds one export, the value, at the line where the name is first
   written. Under TOOL-8 the explain tools add no reading of their own, so TOOL-5's "two where a value
   and a type share the name" cannot arise today; `exports` stays a list, so a reading that keeps them
   apart later fits it, and the test pins the one entry. The uses count by name (`Use` has no kind), so
   they are one list at the top of the answer, beside `exports`.
4. **"Used" is the audit's test:** an export is used when the reading holds a use of its name or of
   every export of its file (`*`), as `findings::unused` decides it. Whether the entry points reach the
   file is apart: `reached`, and `text` when only as text, as `graph`'s `reachable` prints them.
5. **The dead-code findings come from `findings::counted`,** the function the audit's dead-code kinds
   come from (TOOL-8). An export's finding is the one whose fingerprint is
   `findings::fingerprint(rule, [path, name])`, its rule `unused-type` for a type and `unused-export`
   otherwise; a file's are those whose location is the file, each with its line (`null` for
   `unused-file`), which tells one export's from another's.
6. **The files with imports that cannot be followed** (`unfollowed`) are every read file whose count is
   above 0, in path order, each with its count as `computedImports`, listed only when nothing uses the
   name (design ENT-6); otherwise the list is empty.
7. **`import_path` walks breadth first** from `from`, each file's imports in their order in the file and
   each import's files in the order the resolution gives them, keeping the first way each file is
   reached; the chain to `to` is then the shortest, and among chains of one length the first found
   (TOOL-7). A file that is not read (a stylesheet, say) has no imports to walk.
8. **A file the checkout does not hold** is one the file list does not name, or one gone by the time it
   was read (`scripts.gone`, which `graph` leaves out); it is refused, as is a file the analyzer does not
   read for its exports, asked about by `explain-export` (ANS-4).
9. **`graph::used` and `graph::import` become public,** so a use and an import are printed as `graph`
   prints them, field for field.
10. **The commands' options are parsed by one function** for the three, each option at most once, in
    any order, every option but `--hand-off` needed; a missing or repeated one is the binary's refusal,
    exit 2 (CLI-3).
11. **The server's needed arguments** come from `needs(tool)`: the schema lists them as `required`, and
    a call without one is refused naming it, the list of arguments marking each needed one (ANS-4). The
    lists cut are, for `explain_export`, `uses` and `unfollowed`; for `explain_file`, `importers`,
    `imports` and `exports`; for `import_path`, none. No argument narrows an explain answer, and each
    tool's narrowing line says so, pointing to the other explain tool where that helps.
12. **A reading fault the comparison finds** (FLOOR-4b) is fixed on this branch during Task 4, with a
    fixture, as an amendment whose reason names the difference; the plan cannot write that code before
    the comparison finds it.
13. **The comparison and the timing reuse plan 1's tooling:** the scripts in the report folder that
    drove both servers for PACE, and the same pinned commits where the comparison's day allows it
    (FLOOR-1 pins on the day it starts).

## Review focus

- **An import whose resolution lands on several files** (`Outcome::Files` with more than one): the file
  is an importer of each, once per import; no test has one. It is the same zip `findings` makes, so it
  follows the reading.
- **The cost of `explain_file` on a file with many exports:** each export scans the reading's whole list
  of uses (`uses_of`). Task 5 times `explain_file` on each root; a miss there is what opens a cache item
  (PACE-4).
- **A cut explain answer:** `cut::cut` is tested in plan 1 on `complexity`; the explain lists are
  top-level arrays the same function cuts, and no test fills one past 500 entries.
- **A Vue component's exports:** read as a script's are; no test asks `explain_export` about one.
- **A path on Windows:** a `\` is refused before anything is read (CHK-5), tested with `src\things.ts`
  on every machine.

### Task 1: The explain module and its three commands

**Implements:** TOOL-5, TOOL-6, TOOL-7, TOOL-8, CLI-1, CLI-3, CHK-5, ANS-4

**Test:** `cargo test --release --locked --test explain --test cli`

**Files:**
- Create: `src/explain.rs`, `tests/explain.rs`
- Modify: `tests/cli.test.rs`, `Cargo.toml`, `src/narrow.rs`, `src/graph.rs`, `src/cli.rs`, `src/main.rs`

**Interfaces:**
- Consumes: `reading::start`, `reading::read`, `reading::Start`, `files::list`, `Tree::working`,
  `Stages::new`, `notice::printed`, `findings::counted`, `findings::fingerprint`, `findings::Rule`,
  `entries::Source::printed`, `uses::Reach`, `narrow::refuse_leaving`; the test helpers in
  `tests/support/project.rs`.
- Produces: `explain::Question` (`Export`, `File`, `Path`), `explain::run(Option<&Path>, &Question) ->
  Result<String, Stop>`, `explain::document(Start, &Question) -> Result<Value, Stop>`;
  `narrow::path_from_root`; `graph::used` and `graph::import`, now public; `Command::Explain`.

- [ ] **Step 1: Write the failing tests**

The three commands on made-up projects:

```rust path=tests/explain.rs
//! Starts the built binary's `explain-export`, `explain-file` and `import-path` on made-up projects, and
//! checks what each answers and what it refuses (MCP server spec TOOL-5 to TOOL-8, CLI-1, CLI-3, CHK-5,
//! ANS-4).

#[expect(
    dead_code,
    reason = "the shared project helpers include reading a document's paths and notices, which these tests do not need"
)]
#[path = "support/project.rs"]
mod project;

use serde_json::{Value, json};

use project::{Project, printed, stopped};

/// A project of one package whose entry point imports a value and a type that share a name, and a type
/// from another file; with an export used only in its own file, one used nowhere, and a file nothing
/// reaches whose import cannot be followed.
fn made(name: &str) -> Project {
    let project = Project::new(name);

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write(
            "src/index.ts",
            "import { Thing } from './things';\nimport type { Shape } from './shapes';\n\nexport const start = \
             (shape: Shape): number => Thing + shape.size;\n",
        )
        .write(
            "src/things.ts",
            "export const Thing = 1;\nexport type Thing = number;\nexport const spare = 2;\nexport const inner = \
             3;\nconsole.log(inner);\n",
        )
        .write("src/shapes.ts", "export interface Shape {\n  size: number;\n}\n")
        .write(
            "src/loader.ts",
            "export const load = (name: string): Promise<unknown> => import(name);\n",
        )
        .commit();

    project
}

/// Runs an explain command in the checkout with the options given, and returns its document.
fn asked(project: &Project, command: &str, options: &[&str]) -> Value {
    printed(&project.start(command, |binary| {
        binary.args(options);
    }))
}

/// The one line an explain command stopped with, with the options given.
fn refused(project: &Project, command: &str, options: &[&str]) -> String {
    stopped(&project.start(command, |binary| {
        binary.args(options);
    }))
}

#[test]
fn explain_export_answers_each_export_of_the_name_its_uses_and_its_finding() {
    let project = made("explain-export");
    let thing = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "Thing"],
    );

    // The reading holds a value and a type that share a name as one export, the value, where the name is
    // first written; it is answered with the uses of the name (spec TOOL-5, TOOL-8).
    assert_eq!(thing["path"], json!("src/things.ts"));
    assert_eq!(thing["name"], json!("Thing"));
    assert_eq!(
        thing["exports"],
        json!([{ "column": 14, "finding": null, "kind": "value", "line": 1, "used": true, "usedInFile": false }])
    );
    assert_eq!(
        thing["uses"],
        json!([{ "by": "src/index.ts", "entry": null, "file": "src/things.ts", "line": 4, "name": "Thing" }])
    );
    assert_eq!(thing["entry"], json!([]));
    assert_eq!(thing["reached"], json!(true));
    assert_eq!(thing["text"], json!(false));
    // A used export lists no files with imports that cannot be followed.
    assert_eq!(thing["unfollowed"], json!([]));
    assert_eq!(thing["interfaceVersion"], json!(1));

    // An unused export carries its dead-code finding, as the audit reports it, and the files whose
    // imports cannot be followed (spec TOOL-8, design ENT-6).
    let spare = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "spare"],
    );
    let audit = printed(&project.start("audit", |binary| {
        binary.args(["--rule", "unused-export", "--path", "src/things.ts"]);
    }));
    let fingerprints: Vec<&Value> = audit["runs"][0]["results"]
        .as_array()
        .expect("a list of results")
        .iter()
        .map(|result| &result["partialFingerprints"]["yakAnalyzer/v1"])
        .collect();

    assert_eq!(spare["exports"][0]["used"], json!(false));
    assert_eq!(spare["exports"][0]["finding"]["rule"], json!("unused-export"));
    assert!(
        fingerprints.contains(&&spare["exports"][0]["finding"]["fingerprint"]),
        "{spare}"
    );
    assert_eq!(spare["uses"], json!([]));
    assert_eq!(
        spare["unfollowed"],
        json!([{ "computedImports": 1, "path": "src/loader.ts" }])
    );

    let inner = asked(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "inner"],
    );

    assert_eq!(inner["exports"][0]["usedInFile"], json!(true));
    assert_eq!(inner["exports"][0]["finding"]["rule"], json!("unused-export"));

    // An entry point's exports are used by what starts it.
    let start = asked(
        &project,
        "explain-export",
        &["--path", "src/index.ts", "--name", "start"],
    );

    assert_eq!(start["exports"][0]["used"], json!(true));
    assert_eq!(start["uses"][0]["entry"]["from"], json!("main"), "{start}");
    assert_eq!(start["entry"][0]["from"], json!("main"), "{start}");
}

#[test]
fn explain_file_answers_the_file_s_place_in_the_import_graph() {
    let project = made("explain-file");
    let things = asked(&project, "explain-file", &["--path", "./src/things.ts"]);

    assert_eq!(things["path"], json!("src/things.ts"));
    assert_eq!(things["kind"], json!("script"));
    assert_eq!(things["package"], json!("."));
    assert_eq!(things["tracked"], json!(true));
    assert_eq!(
        [&things["data"], &things["generated"], &things["unreported"]],
        [&json!(false), &json!(false), &json!(false)]
    );
    assert_eq!(things["reached"], json!(true));
    assert_eq!(
        things["importers"],
        json!([{ "line": 1, "path": "src/index.ts", "specifier": "./things" }])
    );
    assert_eq!(things["imports"], json!([]));
    assert_eq!(
        things["exports"],
        json!([
            { "kind": "value", "line": 1, "name": "Thing", "used": true },
            { "kind": "value", "line": 3, "name": "spare", "used": false },
            { "kind": "value", "line": 4, "name": "inner", "used": false },
        ])
    );
    assert_eq!(things["computedImports"], json!(0));

    let rules: Vec<(&Value, &Value)> = things["findings"]
        .as_array()
        .expect("a list of findings")
        .iter()
        .map(|finding| (&finding["rule"], &finding["line"]))
        .collect();

    assert_eq!(
        rules,
        [
            (&json!("unused-export"), &json!(3)),
            (&json!("unused-export"), &json!(4))
        ]
    );

    // An entry point's sources, and its imports as `graph` prints them (spec TOOL-6).
    let index = asked(&project, "explain-file", &["--path", "src/index.ts"]);
    let graph = project.graph();
    let listed = graph["files"]
        .as_array()
        .expect("a list of files")
        .iter()
        .find(|file| file["path"] == json!("src/index.ts"))
        .expect("the entry point is listed");

    assert_eq!(index["imports"], listed["imports"]);
    assert_eq!(index["entry"][0]["from"], json!("main"));
    assert_eq!(index["importers"], json!([]));

    // A file git does not track and nothing reaches carries its unused-file finding.
    project.write("src/draft.ts", "export const draft = 1;\n");

    let draft = asked(&project, "explain-file", &["--path", "src/draft.ts"]);

    assert_eq!(draft["tracked"], json!(false));
    assert_eq!(draft["reached"], json!(false));
    assert_eq!(draft["findings"][0]["rule"], json!("unused-file"));
    assert_eq!(draft["findings"][0]["line"], Value::Null);
}

#[test]
fn import_path_answers_the_shortest_chain_the_first_found_of_its_length() {
    let project = Project::new("explain-import-path");

    project
        .write("package.json", r#"{ "name": "app", "main": "./src/index.ts" }"#)
        .write("src/index.ts", "import './a';\nimport './b';\n")
        .write("src/a.ts", "import './c';\n")
        .write("src/b.ts", "export * from './c';\n")
        .write("src/c.ts", "import type { T } from './d';\nexport const c: T = 1;\n")
        .write("src/d.ts", "export type T = 1;\n")
        .commit();

    let path = |from: &str, to: &str| asked(&project, "import-path", &["--from", from, "--to", to]);
    let hops = |document: &Value| -> Vec<(String, String, u64, bool)> {
        document["hops"]
            .as_array()
            .expect("a list of hops")
            .iter()
            .map(|hop| {
                (
                    hop["from"].as_str().expect("a file").to_owned(),
                    hop["specifier"].as_str().expect("a specifier").to_owned(),
                    hop["line"].as_u64().expect("a line"),
                    hop["typeOnly"].as_bool().expect("true or false"),
                )
            })
            .collect()
    };
    let to_c = path("src/index.ts", "src/c.ts");

    // Of the two chains of two hops, the one through the earlier import (spec TOOL-7).
    assert_eq!(to_c["reachable"], json!(true));
    assert_eq!(
        hops(&to_c),
        [
            ("src/index.ts".to_owned(), "./a".to_owned(), 1, false),
            ("src/a.ts".to_owned(), "./c".to_owned(), 1, false),
        ]
    );
    assert_eq!(to_c["hops"][1]["to"], json!("src/c.ts"));

    // A type-only import counts, and says so.
    let to_d = path("src/index.ts", "src/d.ts");

    assert_eq!(to_d["hops"].as_array().map(Vec::len), Some(3));
    assert_eq!(to_d["hops"][2]["typeOnly"], json!(true));

    // A re-export counts.
    let through_b = path("src/b.ts", "src/c.ts");

    assert_eq!(hops(&through_b), [("src/b.ts".to_owned(), "./c".to_owned(), 1, false)]);

    // A file to itself is reachable with no hops; no chain is not reachable.
    assert_eq!(path("src/a.ts", "src/a.ts")["reachable"], json!(true));
    assert_eq!(path("src/a.ts", "src/a.ts")["hops"], json!([]));

    let back = path("src/d.ts", "src/index.ts");

    assert_eq!(back["reachable"], json!(false));
    assert_eq!(back["hops"], json!([]));
}

#[test]
fn refuses_a_file_the_checkout_does_not_hold_a_name_it_does_not_export_and_a_path_that_leaves_the_root() {
    let project = made("explain-refusals");

    let named = refused(
        &project,
        "explain-export",
        &["--path", "src/things.ts", "--name", "nothing"],
    );

    assert!(
        named.contains("exports no `nothing`; it exports `Thing`, `inner`, `spare`"),
        "{named}"
    );

    let unread = refused(
        &project,
        "explain-export",
        &["--path", "package.json", "--name", "name"],
    );

    assert!(unread.contains("does not read `package.json`"), "{unread}");

    let missing = refused(&project, "explain-file", &["--path", "src/none.ts"]);

    assert!(missing.contains("holds no file `src/none.ts`"), "{missing}");

    let missing_end = refused(
        &project,
        "import-path",
        &["--from", "src/index.ts", "--to", "src/none.ts"],
    );

    assert!(missing_end.contains("holds no file `src/none.ts`"), "{missing_end}");

    for options in [
        ["--from", "../elsewhere.ts", "--to", "src/index.ts"],
        ["--from", "src/index.ts", "--to", "src\\things.ts"],
    ] {
        let leaving = refused(&project, "import-path", &options);

        assert!(leaving.contains("leaves the root"), "{leaving}");
    }
}
```

The command line refuses an explain command without its options, and lists the three:

```rust edit path=tests/cli.test.rs
<<<<<<< find
    // A command that lists takes only its own options, each once, and a line number from one; `serve`
    // takes only its hand-off file (MCP server spec CLI-1 to CLI-3).
    let cases: [&[&str]; 12] = [
=======
    // A command that lists takes only its own options, each once, and a line number from one; `serve`
    // takes only its hand-off file; an explain command needs each of its own options, once (MCP server
    // spec CLI-1 to CLI-3).
    let cases: [&[&str]; 17] = [
>>>>>>> replace
<<<<<<< find
        &["serve", "--hand-off", "a.json", "--hand-off", "b.json"],
    ];
=======
        &["serve", "--hand-off", "a.json", "--hand-off", "b.json"],
        &["explain-export", "--path", "src/a.ts"],
        &["explain-export", "--name", "a", "--path", "src/a.ts", "--name", "b"],
        &["explain-file"],
        &["explain-file", "--path", "src/a.ts", "--all"],
        &["import-path", "--from", "src/a.ts", "--to", "src/b.ts", "--path", "src"],
    ];
>>>>>>> replace
<<<<<<< find
            error.contains("entry-points [--hand-off <file>] [--path <path>], serve [--hand-off <file>]"),
=======
            error.contains(
                "entry-points [--hand-off <file>] [--path <path>], explain-export [--hand-off <file>] --path <path> \
                 --name <name>, explain-file [--hand-off <file>] --path <path>, import-path [--hand-off <file>] \
                 --from <path> --to <path>, serve [--hand-off <file>]"
            ),
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --test explain --test cli
```

Expected: FAIL: cargo has no test target `explain` until `Cargo.toml` lists it.

- [ ] **Step 3: Write the code**

The module:

```rust path=src/explain.rs
//! The `explain-export`, `explain-file` and `import-path` commands and their tools: why an export is used
//! or unused, a file's place in the import graph, and the shortest chain of imports from one file to
//! another, each a view of one reading with no reading of its own (MCP server spec TOOL-5 to TOOL-8,
//! CLI-1).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use serde_json::{Value, json};

use crate::INTERFACE_VERSION;
use crate::entries::Source;
use crate::files::{self, File};
use crate::findings::{self, Finding, Rule};
use crate::graph;
use crate::imports::{Export, Import};
use crate::narrow;
use crate::notice;
use crate::reading::{self, Reading, Start};
use crate::resolve::Outcome;
use crate::stop::Stop;
use crate::timings::Stages;
use crate::tree::Tree;
use crate::uses::{Reach, Use};

/// A question an explain command or tool answers, its paths from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Why the exports of a name that a file declares are used or unused (spec TOOL-5).
    Export { path: String, name: String },
    /// A file's place in the import graph (spec TOOL-6).
    File { path: String },
    /// The shortest chain of imports from one file to another (spec TOOL-7).
    Path { from: String, to: String },
}

/// Reads the working tree as `audit` does, with the hand-off file given or with none, and returns the
/// document the question's command prints.
pub fn run(hand_off: Option<&Path>, question: &Question) -> Result<String, Stop> {
    document(reading::start(hand_off)?, question).map(|document| format!("{document:#}"))
}

/// Reads the working tree from the start given and returns the answer to the question, with the
/// notices. A path that leaves the root is refused before anything is read (spec CHK-5); a file the
/// checkout does not hold, and a name the file does not export, are refused after (spec ANS-4).
pub fn document(start: Start, question: &Question) -> Result<Value, Stop> {
    let question = checked(question)?;
    let Start {
        handed,
        root,
        mut notices,
    } = start;
    let listing = files::list(&root, &mut notices)?;
    let reading = reading::read(
        handed.as_ref(),
        &Tree::working(root),
        listing,
        notices,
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

/// The question with each path as the reading writes it, from the root, or the refusal of a path that
/// leaves the root (spec CHK-5).
fn checked(question: &Question) -> Result<Question, Stop> {
    Ok(match question {
        Question::Export { path, name } => Question::Export {
            path: narrow::path_from_root(path)?,
            name: name.clone(),
        },
        Question::File { path } => Question::File {
            path: narrow::path_from_root(path)?,
        },
        Question::Path { from, to } => Question::Path {
            from: narrow::path_from_root(from)?,
            to: narrow::path_from_root(to)?,
        },
    })
}

/// Why the exports of a name a file declares are used or unused: each export with its kind, line, use
/// in its own file and dead-code finding; the uses of the name; where the file stands with the entry
/// points; and, when nothing uses it, the files with imports that cannot be followed (spec TOOL-5,
/// design ENT-6).
fn export(reading: &Reading, path: &str, name: &str) -> Result<Value, Stop> {
    listed(reading, path)?;

    let Some(read) = reading.scripts.read.get(path) else {
        return Err(Stop::new(format!(
            "the analyzer does not read `{path}` for its imports and exports; name a script or a component"
        )));
    };
    let declared: Vec<&Export> = read.exports.iter().filter(|export| export.name == name).collect();

    if declared.is_empty() {
        let names: BTreeSet<&str> = read.exports.iter().map(|export| export.name.as_str()).collect();
        let exported = if names.is_empty() {
            "nothing".to_owned()
        } else {
            names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };

        return Err(Stop::new(format!(
            "`{path}` exports no `{name}`; it exports {exported}"
        )));
    }

    let uses = uses_of(reading, path, name);
    let found = findings::counted(reading);
    let exports: Vec<Value> = declared
        .iter()
        .map(|export| {
            let rule = if export.is_type {
                Rule::UnusedType
            } else {
                Rule::UnusedExport
            };

            json!({
                "column": export.column,
                "finding": finding(&found, &findings::fingerprint(rule, &[path, name])),
                "kind": kind(export),
                "line": export.line,
                "used": !uses.is_empty(),
                "usedInFile": export.used_in_file,
            })
        })
        .collect();
    // What the files with imports that cannot be followed load is unknown, so any of them may use an
    // export nothing else does (design ENT-6).
    let unfollowed: Vec<Value> = if uses.is_empty() {
        reading
            .scripts
            .read
            .iter()
            .filter(|(_, read)| read.computed > 0)
            .map(|(path, read)| json!({ "computedImports": read.computed, "path": path }))
            .collect()
    } else {
        Vec::new()
    };
    let (entry, reached, text) = standing(reading, path);

    Ok(json!({
        "entry": entry,
        "exports": exports,
        "name": name,
        "path": path,
        "reached": reached,
        "text": text,
        "unfollowed": unfollowed,
        "uses": uses.into_iter().map(graph::used).collect::<Vec<Value>>(),
    }))
}

/// A file's place in the import graph: its kind, package, tracking and marks; where it stands with the
/// entry points; the files that import it; its imports, each with where it leads; its exports, each
/// with whether it is used; its count of imports that cannot be followed; and its dead-code findings
/// (spec TOOL-6).
fn file(reading: &Reading, path: &str) -> Result<Value, Stop> {
    let listed = listed(reading, path)?;
    let importers: Vec<Value> = reading
        .scripts
        .read
        .iter()
        .flat_map(|(importer, read)| {
            read.imports
                .iter()
                .zip(reading.resolved.get(importer).into_iter().flatten())
                .filter(|(_, resolution)| leads_to(&resolution.outcome, path))
                .map(move |(import, _)| json!({ "line": import.line, "path": importer, "specifier": import.specifier }))
        })
        .collect();
    let read = reading.scripts.read.get(path);
    let imports: Vec<Value> = read
        .iter()
        .flat_map(|read| {
            read.imports
                .iter()
                .zip(reading.resolved.get(path).into_iter().flatten())
                .map(|(import, resolution)| graph::import(import, resolution))
        })
        .collect();
    let exports: Vec<Value> = read
        .iter()
        .flat_map(|read| &read.exports)
        .map(|export| {
            json!({
                "kind": kind(export),
                "line": export.line,
                "name": export.name,
                "used": !uses_of(reading, path, &export.name).is_empty(),
            })
        })
        .collect();
    let found: Vec<Value> = findings::counted(reading)
        .iter()
        .filter(|finding| finding.location.path == path)
        .map(|finding| {
            json!({
                "fingerprint": finding.fingerprint,
                "line": finding.location.line,
                "rule": finding.rule.name(),
            })
        })
        .collect();
    let (entry, reached, text) = standing(reading, path);

    Ok(json!({
        "computedImports": read.map(|read| read.computed),
        "data": reading.marks.data.contains(path),
        "entry": entry,
        "exports": exports,
        "findings": found,
        "generated": reading.marks.generated.contains(path),
        "importers": importers,
        "imports": imports,
        "kind": listed.kind.name(),
        "package": reading.packages.of_file.get(path),
        "path": path,
        "reached": reached,
        "text": text,
        "tracked": listed.tracked,
        "unreported": reading.marks.unreported.contains(path),
    }))
}

/// The shortest chain of imports from one file to another, over every import that leads to files, each
/// file's imports taken in their order in the file: among chains of one length, the one found first. A
/// file to itself is reachable with no hops (spec TOOL-7).
fn chain(reading: &Reading, from: &str, to: &str) -> Result<Value, Stop> {
    listed(reading, from)?;
    listed(reading, to)?;

    // Each file the walk reached, with the file and the import it was first reached through.
    let mut came: BTreeMap<&str, (&str, &Import)> = BTreeMap::new();
    let mut seen: BTreeSet<&str> = BTreeSet::from([from]);
    let mut waiting: VecDeque<&str> = VecDeque::from([from]);

    while let Some(at) = waiting.pop_front() {
        if at == to {
            break;
        }

        let Some(read) = reading.scripts.read.get(at) else {
            continue;
        };

        for (import, resolution) in read.imports.iter().zip(reading.resolved.get(at).into_iter().flatten()) {
            let Outcome::Files(targets) = &resolution.outcome else {
                continue;
            };

            for target in targets {
                if seen.insert(target) {
                    came.insert(target, (at, import));
                    waiting.push_back(target);
                }
            }
        }
    }

    let mut hops = Vec::new();
    let mut at = to;

    while let Some(&(before, import)) = came.get(at) {
        hops.push(json!({
            "from": before,
            "line": import.line,
            "specifier": import.specifier,
            "to": at,
            "typeOnly": import.type_only,
        }));
        at = before;
    }

    hops.reverse();

    Ok(json!({
        "from": from,
        "reachable": from == to || !hops.is_empty(),
        "hops": hops,
        "to": to,
    }))
}

/// The listed file at a path, where the reading still holds it, or the refusal (spec ANS-4).
fn listed<'r>(reading: &'r Reading, path: &str) -> Result<&'r File, Stop> {
    reading
        .files
        .iter()
        .find(|file| file.path == path && !reading.scripts.gone.contains(path))
        .ok_or_else(|| {
            Stop::new(format!(
                "the checkout holds no file `{path}` that the analyzer lists; give a file's path from the root, \
                 with `/` between folders"
            ))
        })
}

/// The uses of a name a file exports: those of the name, and those of every export of the file (spec
/// USE-2).
fn uses_of<'r>(reading: &'r Reading, path: &str, name: &str) -> Vec<&'r Use> {
    reading
        .uses
        .list
        .iter()
        .filter(|used| used.file == path && used.name.as_deref().is_none_or(|used| used == name))
        .collect()
}

/// Where a file stands with the entry points: the sources that make it one, whether they reach it, and
/// whether only as text (dead-code spec USE-6).
fn standing(reading: &Reading, path: &str) -> (Vec<Value>, bool, bool) {
    let entry = reading
        .entries
        .points
        .get(path)
        .map_or_else(Vec::new, |sources| sources.iter().map(Source::printed).collect());
    let reach = reading.uses.reached.get(path);

    (entry, reach.is_some(), reach == Some(&Reach::Text))
}

/// The dead-code finding of the fingerprint given, by its rule and fingerprint, or none (spec TOOL-8).
fn finding(found: &[Finding], fingerprint: &str) -> Value {
    found.iter().find(|finding| finding.fingerprint == fingerprint).map_or(
        Value::Null,
        |finding| json!({ "fingerprint": finding.fingerprint, "rule": finding.rule.name() }),
    )
}

/// Whether an export is a value or a type, as `graph` prints it.
const fn kind(export: &Export) -> &'static str {
    if export.is_type { "type" } else { "value" }
}

/// Whether an import's outcome leads to the file given.
fn leads_to(outcome: &Outcome, path: &str) -> bool {
    matches!(outcome, Outcome::Files(files) if files.iter().any(|file| file == path))
}
```

A path a question names is checked as a narrowing's is:

```rust edit path=src/narrow.rs
<<<<<<< find
/// A path as the reading writes it, from the root: with no leading `./` or trailing `/`, and `.` for the
/// root itself.
=======
/// A path a question names, as the reading writes it from the root, or the refusal of one that leaves
/// the root (spec CHK-5).
pub fn path_from_root(path: &str) -> Result<String, Stop> {
    let path = from_root(path);

    refuse_leaving(&path)?;

    Ok(path)
}

/// A path as the reading writes it, from the root: with no leading `./` or trailing `/`, and `.` for the
/// root itself.
>>>>>>> replace
```

A use and an import are printed as `graph` prints them:

```rust edit path=src/graph.rs
<<<<<<< find
fn used(used: &Use) -> Value {
=======
pub fn used(used: &Use) -> Value {
>>>>>>> replace
<<<<<<< find
fn import(import: &Import, resolution: &Resolution) -> Value {
=======
pub fn import(import: &Import, resolution: &Resolution) -> Value {
>>>>>>> replace
```

The three commands:

```rust edit path=src/cli.rs
<<<<<<< find
use crate::narrow::Narrow;
=======
use crate::explain::Question;
use crate::narrow::Narrow;
>>>>>>> replace
<<<<<<< find
/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>] [--path <path>] [--rule <rule>], complexity [--hand-off <file>] \
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], serve [--hand-off <file>], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";
=======
/// The command that reads a project and prints why an export is used or unused (MCP server spec CLI-1).
const EXPLAIN_EXPORT_COMMAND: &str = "explain-export";

/// The command that reads a project and prints a file's place in the import graph (MCP server spec
/// CLI-1).
const EXPLAIN_FILE_COMMAND: &str = "explain-file";

/// The command that reads a project and prints the shortest chain of imports from one file to another
/// (MCP server spec CLI-1).
const IMPORT_PATH_COMMAND: &str = "import-path";

/// The option of `explain-export` that names the export.
const NAME_OPTION: &str = "--name";

/// The option of `import-path` that names the file the chain starts from.
const FROM_OPTION: &str = "--from";

/// The option of `import-path` that names the file the chain ends at.
const TO_OPTION: &str = "--to";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>] [--path <path>] [--rule <rule>], complexity [--hand-off <file>] \
                        [--all] [--path <path>], duplication [--hand-off <file>] [--all] [--path <path>] \
                        [--start-line <line>] [--end-line <line>], entry-points [--hand-off <file>] \
                        [--path <path>], explain-export [--hand-off <file>] --path <path> --name <name>, \
                        explain-file [--hand-off <file>] --path <path>, import-path [--hand-off <file>] \
                        --from <path> --to <path>, serve [--hand-off <file>], impact --hand-off <file> \
                        --project <id> --path <path> [--symbol <name>] [--json], and links --hand-off <file>";
>>>>>>> replace
<<<<<<< find
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
=======
    EntryPoints { hand_off: Option<PathBuf>, narrow: Narrow },
    /// Read the project and print the answer to an explain question, with a hand-off file or without one
    /// (MCP server spec CLI-1).
    Explain {
        hand_off: Option<PathBuf>,
        question: Question,
    },
>>>>>>> replace
<<<<<<< find
        [SERVE_COMMAND] => Ok(Command::Serve { hand_off: None }),
=======
        [EXPLAIN_EXPORT_COMMAND, ..] => {
            explain(args, [PATH_OPTION, NAME_OPTION]).map(|(hand_off, [path, name])| Command::Explain {
                hand_off,
                question: Question::Export { path, name },
            })
        }
        [EXPLAIN_FILE_COMMAND, ..] => explain(args, [PATH_OPTION]).map(|(hand_off, [path])| Command::Explain {
            hand_off,
            question: Question::File { path },
        }),
        [IMPORT_PATH_COMMAND, ..] => {
            explain(args, [FROM_OPTION, TO_OPTION]).map(|(hand_off, [from, to])| Command::Explain {
                hand_off,
                question: Question::Path { from, to },
            })
        }
        [SERVE_COMMAND] => Ok(Command::Serve { hand_off: None }),
>>>>>>> replace
<<<<<<< find
/// An option's value as a line number, counted from one, or the refusal of the command line.
=======
/// The options of an explain command, each at most once, in any order: the hand-off file, which it may
/// have, and the options given, which it needs, with their values in the order given (MCP server spec
/// CLI-1).
fn explain<const N: usize>(args: &[OsString], needs: [&str; N]) -> Result<(Option<PathBuf>, [String; N]), String> {
    let mut hand_off = None;
    let mut values: [Option<String>; N] = std::array::from_fn(|_| None);

    for pair in args[1..].chunks(2) {
        let [option, value] = pair else {
            return Err(refused(args));
        };
        let option = option.to_str();

        if option == Some(HAND_OFF_OPTION) && hand_off.is_none() {
            hand_off = Some(PathBuf::from(value));
            continue;
        }

        match needs.iter().position(|needed| option == Some(*needed)) {
            Some(place) if values[place].is_none() => values[place] = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    if values.iter().any(Option::is_none) {
        return Err(refused(args));
    }

    Ok((hand_off, values.map(Option::unwrap_or_default)))
}

/// An option's value as a line number, counted from one, or the refusal of the command line.
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
//! `duplication` prints the groups of copies, `entry-points` the entry points. `impact` and `links` read
//! a store of projects: `impact` prints what changing a file or a symbol affects across it, and `links`
//! what links its projects. `serve` answers the same questions as an MCP server's tools.
=======
//! `duplication` prints the groups of copies, `entry-points` the entry points, and `explain-export`,
//! `explain-file` and `import-path` why an export is used, a file's place in the import graph and the
//! chain of imports between two files. `impact` and `links` read a store of projects: `impact` prints
//! what changing a file or a symbol affects across it, and `links` what links its projects. `serve`
//! answers the same questions as an MCP server's tools.
>>>>>>> replace
<<<<<<< find
mod entry_points;
=======
mod entry_points;
mod explain;
>>>>>>> replace
<<<<<<< find
        Ok(Command::Serve { hand_off }) => serve::run(hand_off),
=======
        Ok(Command::Explain { hand_off, question }) => ended(explain::run(hand_off.as_deref(), &question)),
        Ok(Command::Serve { hand_off }) => serve::run(hand_off),
>>>>>>> replace
```

The test's entry, since the package lists its tests itself:

```toml edit path=Cargo.toml
<<<<<<< find
[[test]]
name = "serve"
path = "tests/serve.rs"
=======
[[test]]
name = "serve"
path = "tests/serve.rs"

[[test]]
name = "explain"
path = "tests/explain.rs"
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --test explain --test cli
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format
yak stack check
cargo test --release --locked
git add -A && git commit -m "feat: explain an export, a file and an import path from one reading"
```

Expected: no problem reported, every test passes, and one commit.

### Task 2: The three explain tools in the server

**Implements:** TOOL-5, TOOL-6, TOOL-7, ANS-4, CHK-5

**Test:** `cargo test --release --locked --test serve`

**Files:**
- Modify: `tests/serve.rs`, `src/serve/tools.rs`

**Interfaces:**
- Consumes: `explain::document` and `explain::Question` from Task 1; `cut::cut`, `checkout::asked`,
  `Given` in `src/serve/tools.rs`.
- Produces: the tools `explain_export`, `explain_file` and `import_path` in `tools/list` and
  `tools/call`, each schema with its `required` arguments; `needs(Name)`; `Given::needed`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/serve.rs
<<<<<<< find
//! to ANS-5, TOOL-1 to TOOL-4, CLI-1, CLI-2).
=======
//! to ANS-5, TOOL-1 to TOOL-7, CLI-1, CLI-2).
>>>>>>> replace
<<<<<<< find
fn answers_the_handshake_and_lists_four_read_only_tools_without_reading_anything() {
=======
fn answers_the_handshake_and_lists_seven_read_only_tools_without_reading_anything() {
>>>>>>> replace
<<<<<<< find
    assert_eq!(names, ["audit", "complexity", "duplicates", "entry_points"]);
=======
    assert_eq!(
        names,
        [
            "audit",
            "complexity",
            "duplicates",
            "entry_points",
            "explain_export",
            "explain_file",
            "import_path"
        ]
    );
>>>>>>> replace
<<<<<<< find
        assert!(tool.get("outputSchema").is_none(), "{tool}");
    }
=======
        assert!(tool.get("outputSchema").is_none(), "{tool}");
    }

    // The explain tools say which arguments they need (spec TOOL-5 to TOOL-7).
    assert_eq!(tools[4]["inputSchema"]["required"], json!(["path", "name"]));
    assert_eq!(tools[5]["inputSchema"]["required"], json!(["path"]));
    assert_eq!(tools[6]["inputSchema"]["required"], json!(["from", "to"]));
    assert!(tools[0]["inputSchema"].get("required").is_none());
>>>>>>> replace
<<<<<<< find
#[test]
fn audit_compares_with_the_base_it_is_given_yak_states_or_the_merge_base_and_puts_new_findings_first() {
=======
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

#[test]
fn audit_compares_with_the_base_it_is_given_yak_states_or_the_merge_base_and_puts_new_findings_first() {
>>>>>>> replace
```

- [ ] **Step 2: Run the tests to see them fail**

```sh
cargo test --release --locked --test serve
```

Expected: FAIL: the server lists four tools, and refuses `explain_export` as a tool it does not offer.

- [ ] **Step 3: Write the code**

```rust edit path=src/serve/tools.rs
<<<<<<< find
//! spec TOOL-1 to TOOL-4, ANS-1 to ANS-5, CHK-1).
=======
//! spec TOOL-1 to TOOL-7, ANS-1 to ANS-5, CHK-1).
>>>>>>> replace
<<<<<<< find
use crate::entry_points;
=======
use crate::entry_points;
use crate::explain::{self, Question};
>>>>>>> replace
<<<<<<< find
    /// `entry_points` (spec TOOL-4).
    EntryPoints,
}
=======
    /// `entry_points` (spec TOOL-4).
    EntryPoints,
    /// `explain_export` (spec TOOL-5).
    ExplainExport,
    /// `explain_file` (spec TOOL-6).
    ExplainFile,
    /// `import_path` (spec TOOL-7).
    ImportPath,
}
>>>>>>> replace
<<<<<<< find
/// Whether a list holds everything.
=======
/// The file a question is about.
const FILE: Argument = (
    "path",
    Kind::Text,
    "A file, by its path from the root, with `/` between folders.",
);

/// Whether a list holds everything.
>>>>>>> replace
<<<<<<< find
const TOOLS: [(Name, &str, &str, &[Argument], &str); 4] = [
=======
const TOOLS: [(Name, &str, &str, &[Argument], &str); 7] = [
>>>>>>> replace
<<<<<<< find
        &[PATH, CHECKOUT],
        "narrow it with `path`",
    ),
];
=======
        &[PATH, CHECKOUT],
        "narrow it with `path`",
    ),
    (
        Name::ExplainExport,
        "explain_export",
        "Answers why an export of a file is used or unused: the export of that name with its line and its \
         dead-code finding, every use of it, by a file and line or by an entry point, whether the entry points \
         reach its file, and, when nothing uses it, the files whose imports cannot be followed. Use it before \
         removing an export, or to see who depends on it.",
        &[
            FILE,
            ("name", Kind::Text, "The export's name, as the file exports it."),
            CHECKOUT,
        ],
        "no argument narrows it; ask `explain_file` about a file that uses it",
    ),
    (
        Name::ExplainFile,
        "explain_file",
        "Answers a file's place in the import graph: its kind and package, whether it is an entry point and why, \
         whether the entry points reach it, the files that import it, its own imports and where each leads, its \
         exports and whether each is used, and its dead-code findings. Use it to see what depends on a file and \
         what it depends on.",
        &[FILE, CHECKOUT],
        "no argument narrows it; ask `explain_export` about one of its exports",
    ),
    (
        Name::ImportPath,
        "import_path",
        "Answers whether one file reaches another through imports, and the shortest chain of imports from the \
         first to the second, each hop with its file, line and specifier and whether it imports types only. Use \
         it to see why a file is loaded, or how two files are tied.",
        &[
            (
                "from",
                Kind::Text,
                "The file the chain starts from, by its path from the root.",
            ),
            (
                "to",
                Kind::Text,
                "The file the chain ends at, by its path from the root.",
            ),
            CHECKOUT,
        ],
        "no argument narrows it",
    ),
];

/// The arguments a tool needs, which every call of it gives (spec TOOL-5 to TOOL-7).
const fn needs(tool: Name) -> &'static [&'static str] {
    match tool {
        Name::ExplainExport => &["path", "name"],
        Name::ExplainFile => &["path"],
        Name::ImportPath => &["from", "to"],
        Name::Audit | Name::Complexity | Name::Duplicates | Name::EntryPoints => &[],
    }
}
>>>>>>> replace
<<<<<<< find
        .map(|(_, name, description, arguments, _)| {
=======
        .map(|(tool, name, description, arguments, _)| {
>>>>>>> replace
<<<<<<< find
            schema.insert("additionalProperties".to_owned(), json!(false));
=======
            schema.insert("additionalProperties".to_owned(), json!(false));

            if !needs(*tool).is_empty() {
                schema.insert("required".to_owned(), json!(needs(*tool)));
            }
>>>>>>> replace
<<<<<<< find
    let given = Given::checked(name, takes, arguments)?;
=======
    let given = Given::checked(name, takes, needs(tool), arguments)?;
>>>>>>> replace
<<<<<<< find
        Name::EntryPoints => (entry_points::document(start, &narrow)?, &[("entries", "/entries")]),
    };
=======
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
>>>>>>> replace
<<<<<<< find
    /// The arguments, when each is one the tool takes and of its kind; otherwise the refusal, naming the
    /// argument and what the tool takes (spec ANS-4).
    fn checked(tool: &str, takes: &[Argument], arguments: &'a JsonObject) -> Result<Self, Stop> {
=======
    /// The arguments, when each is one the tool takes and of its kind, and each it needs is given;
    /// otherwise the refusal, naming the argument and what the tool takes (spec ANS-4).
    fn checked(tool: &str, takes: &[Argument], needs: &[&str], arguments: &'a JsonObject) -> Result<Self, Stop> {
>>>>>>> replace
<<<<<<< find
                    Kind::Line => "a line number from 1",
                };

                format!("`{name}` ({shown})")
=======
                    Kind::Line => "a line number from 1",
                };
                let needed = if needs.contains(name) { ", needed" } else { "" };

                format!("`{name}` ({shown}{needed})")
>>>>>>> replace
<<<<<<< find
                    "the argument `{name}` is not one `{tool}` takes, or not of its kind; it takes {listed}, each \
                     optional"
                )));
            }
        }

        Ok(Self(arguments))
    }
=======
                    "the argument `{name}` is not one `{tool}` takes, or not of its kind; it takes {listed}, each \
                     optional unless marked needed"
                )));
            }
        }

        if let Some(missing) = needs.iter().find(|needed| !arguments.contains_key(**needed)) {
            return Err(Stop::new(format!(
                "`{tool}` needs the argument `{missing}`; it takes {listed}, each optional unless marked needed"
            )));
        }

        Ok(Self(arguments))
    }

    /// A string argument the tool needs, which `checked` found given.
    fn needed(&self, name: &str) -> String {
        self.text(name).unwrap_or_default().to_owned()
    }
>>>>>>> replace
```

- [ ] **Step 4: Run the tests to see them pass**

```sh
cargo test --release --locked --test serve
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format
yak stack check
cargo test --release --locked
git add -A && git commit -m "feat(serve): serve the explain_export, explain_file and import_path tools"
```

Expected: no problem reported, every test passes, and one commit.

### Task 3: Say what the explain commands and tools add, in the contributing guide

**Implements:** VER-1, VER-2, VER-3, CLI-1

**Test:** `node --test scripts/contributing.test.mjs`

**Files:**
- Modify: `scripts/contributing.test.mjs`, `CONTRIBUTING.md`

**Interfaces:**
- Consumes: the commands and tools of Tasks 1 and 2.
- Produces: `CONTRIBUTING.md`'s entry for the three commands, the server's seven tools, and the
  paragraph on interface version 1 naming them.

- [ ] **Step 1: Write the failing test**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
test('the guide says what the MCP server adds to interface version 1, and that its documents are outside it (MCP server spec VER-1 to VER-3)', () => {
=======
test('the guide says what the MCP server and its explain tools add to interface version 1, and that their documents are outside it (MCP server spec VER-1 to VER-3)', () => {
>>>>>>> replace
<<<<<<< find
    '`audit`, `complexity`, `duplicates` and `entry_points`',
    'are not part of the interface version',
=======
    '`audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and `import_path`',
    '`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path`',
    '`yak-analyzer explain-export --path <path> --name <name>` reads the project as `audit` does',
    '`yak-analyzer explain-file --path <path>` prints a file\'s place in the import graph',
    '`yak-analyzer import-path --from <path> --to <path>` prints the shortest chain of imports',
    'are not part of the interface version',
>>>>>>> replace
```

- [ ] **Step 2: Run the test to see it fail**

```sh
node --test scripts/contributing.test.mjs
```

Expected: FAIL on the new phrases, which the guide does not yet hold.

- [ ] **Step 3: Write the guide**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
  command line it refuses exits 2. The server's `entry_points` tool answers the same document.
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates` and `entry_points`. Each tool answers its command's
=======
  command line it refuses exits 2. The server's `entry_points` tool answers the same document.
- `yak-analyzer explain-export --path <path> --name <name>` reads the project as `audit` does and
  prints one JSON document: the export of that name the file declares, with its kind, its line,
  whether it is used, whether its own file refers to it and its dead-code finding; every use of the
  name, as `graph` prints a use; whether the file is an entry point and whether the entry points reach
  it; when nothing uses it, the files whose imports cannot be followed; and the notices.
  `yak-analyzer explain-file --path <path>` prints a file's place in the import graph: its kind,
  package and marks, whether it is an entry point and whether it is reached, the files that import it,
  its imports with where each leads, its exports with whether each is used, and its dead-code findings.
  `yak-analyzer import-path --from <path> --to <path>` prints the shortest chain of imports from the
  first file to the second, counting every import that leads to a file. Each takes `--hand-off
  <file>`, stops on a file the checkout does not hold or a name the file does not export, and exits 2
  on a command line it refuses. The server's `explain_export`, `explain_file` and `import_path` tools
  answer the same documents.
- `yak-analyzer serve` starts an MCP server over standard input and output, for an agent, with the
  tools `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and
  `import_path`. Each tool answers its command's
>>>>>>> replace
<<<<<<< find
names, `audit`, `complexity`, `duplicates` and `entry_points`, and their arguments' names and meanings;
and the names and options of the commands `complexity`, `duplication` and `entry-points`, and of
`audit`'s `--path` and `--rule`. From the release that brings them they are fixed, and a change that
breaks them raises the interface version. The documents the tools answer, and the documents
`complexity`, `duplication` and `entry-points` print, are not part of the interface version: an agent
=======
names, `audit`, `complexity`, `duplicates`, `entry_points`, `explain_export`, `explain_file` and
`import_path`, and their arguments' names and meanings; and the names and options of the commands
`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path`, and of
`audit`'s `--path` and `--rule`. From the release that brings them they are fixed, and a change that
breaks them raises the interface version. The documents the tools answer, and the documents
`complexity`, `duplication`, `entry-points`, `explain-export`, `explain-file` and `import-path` print,
are not part of the interface version: an agent
>>>>>>> replace
```

- [ ] **Step 4: Run the test to see it pass**

```sh
node --test scripts/contributing.test.mjs
```

Expected: PASS.

- [ ] **Step 5: Run the gates and commit**

```sh
yak stack format
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add -A && git commit -m "docs: say what the explain commands and tools add"
```

Expected: no problem reported, every test passes, and one commit.

### Task 4: Check the explain tools against fallow's trace tools

**Implements:** FLOOR-1, FLOOR-2, FLOOR-3, FLOOR-4, FLOOR-4a, FLOOR-4b, FLOOR-5, PR-2

**Check:** Before the runs, find out from fallow's documentation and a made-up project which imports
fallow's `trace_import_path` counts (type-only, dynamic, re-exports), and write it in the judged list.
Then, on each of the dead-code comparison's roots (comparison spec CMP-2), pinned at one commit on the
day the comparison starts, with the analyzer and fallow set up for each root as CMP-3 and CMP-4 set
them up and fallow at the version yakshaver's pack pins that day, ask both tools FLOOR-2's questions:
the exports and the files either tool reports unused (all up to 50 of each, beyond 50 the 50 at
places `floor(k × n / 50)` for k from 0 to 49 of their sorted list); 50 more exports and 50 more files
chosen the same way from the sorted list of each; and 50 pairs of an entry point both tools list and a
file either says the entry points reach, chosen the same way, with 10 more pairs fallow answers as not
reachable. Compare the facts FLOOR-3 names, not the wording: for a file, its importers, its imports,
whether it is an entry point and whether it is reached; for an export, whether it is used and the files
whose references count; for a path, whether one exists and its number of hops. Where they differ,
judge the difference against the code (FLOOR-4), pointing to the dead-code comparison's judgment where
the same rule is at work, checked at the new commit (FLOOR-4a). A wrong answer of the analyzer's is fixed
on this branch with a fixture before the tool is trusted; a fix in the reading (FLOOR-4b) lists, in the
judged list, every finding of the dead-code kinds it changes on those roots, and the earlier fixtures
pass unchanged or each change to one is judged there too. Each fix is an amendment whose reason names
the difference. The judged list (pinned commits, fallow's version, per root and tool the counts agreed
and differing, each difference with its judgment, each fix with its fixture) stays in the report
folder (FLOOR-5), with any call that reached the 120-second limit (SRV-6a); the owner reads it before
the pull request leaves draft.

**Files:**
- None by plan: a fix the comparison calls for is an amendment, with its fixture (decision 12); the
  judged list stays in the report folder (FLOOR-5).

**Interfaces:**
- Consumes: the commands and tools of Tasks 1 and 2, built with `cargo build --release --locked`;
  fallow's MCP server at the pack's pinned version.
- Produces: the judged list of the comparison in the report folder, and an amendment with a fixture
  for each fault of the analyzer's it finds.

- [ ] **Step 1: Ask both tools each question on each root, and judge each difference**

```sh
cargo build --release --locked
```

Expected: the build succeeds; the questions are asked through each server, or the analyzer's command
forms, as the Check line says, and the judged list is written in the report folder.

### Task 5: Time the three explain tools beside fallow's

**Implements:** PACE-1, PACE-2, PACE-3, PACE-4

**Check:** On each of FLOOR-1's roots at its pinned commit, on the owner's Windows machine and on Linux
as plan 1's Task 4 timed the other four, start the release build's `yak-analyzer serve` with the root's
hand-off file and fallow's MCP server, and time each pair through its server, from the moment a call is
sent to the moment its answer is read: `explain_export` beside `trace_export`, `explain_file` beside
`trace_file`, and `import_path` beside `trace_import_path`, each asked the first question of FLOOR-2's
even choice for that root. Time each pair's first call after its server starts three times, the two
tools taking turns, with the file cache and fallow's cache as the run before left them, and count the
median; then its warm calls as the median of five calls straight after a first. A tool whose first or
warm median is slower than fallow's on any root misses the bar; within a tenth, the pair is timed once
more and that second timing decides. Write both tools' times in the judged list, with any call that
reached the 120-second limit, and for each tool that misses the bar open a work item for a resident
cache bound by design CACHE-2 to CACHE-4 (`yak work open`).

**Files:**
- None: the timings stay in the report folder (FLOOR-5).

**Interfaces:**
- Consumes: Task 2's server, built with `cargo build --release --locked`; plan 1's timing scripts in
  the report folder.
- Produces: the timings in the judged list, and a work item for each tool that misses the bar.

- [ ] **Step 1: Time the three pairs on each root**

```sh
cargo build --release --locked
```

Expected: the build succeeds; the timings are taken through each server as the Check line says.

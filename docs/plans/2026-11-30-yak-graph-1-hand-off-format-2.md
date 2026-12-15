# yak-graph 1: hand-off format 2: implementation plan

**Goal:** the analyzer reads and checks a store's hand-off file, format 2 (its projects, their
declarations and link rules, and the readers), and the commands that read one checkout refuse it.

**Architecture:** `src/hand_off.rs` keeps format 1 and gains two child modules: `store`, which reads
format 2 with format 1's own field checks (root, detection, stacks, interface versions), and `rules`,
which reads each link rule's shape. Both formats share one loader and one format-version check, which
now tells a store's file from a checkout's (HO-4). No command reads format 2 yet: `impact` and `links`
come with the sixth plan of this item, so the two modules are tested by unit tests and are marked as
not yet used outside them. This is plan 1 of 6, each its own pull request stacked on the one before.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** HO-1, HO-2, HO-3, HO-4

## Global constraints

- A store's file states `"formatVersion": 2`; a checkout's states 1. The commands that read a checkout
  (`graph`, `audit`, `complexity`, `duplication`) refuse a format 2 file, and the store's reader refuses
  a format 1 file, each with one line naming the format given and the one taken, exit 1 (HO-4).
- The file is checked in the reading spec's order: it can be read, its format version, the shape of
  each field, each stack's interface version (HO-3); then, for a store, each project's declarations, as
  the reading spec's KEY-2 checks them, and each project's rules.
- A project's id is `<owner>/<repository>` or `<owner>/<repository>#<label>`, unique in the file (HO-2).
- A reader entry has a name, a version, extensions (at least one, compared without regard to letter
  case), the runtime it needs, what its files supply (`route`, `call`, `procedure`, `package`), and either
  the command that starts it with the command that updates it, or `unavailable` with a reason and an
  optional fix (HO-2, SKIP-2). No entry names an extension the built-in reader takes (`.ts`, `.tsx`,
  `.mts`, `.cts`, `.js`, `.jsx`, `.mjs`, `.cjs`, `.d.ts`, `.d.mts`, `.d.cts`, `.vue`, `.mdx`, `.html`), and
  no two entries take one extension (HO-2, HO-3).
- A rule is one of four kinds, `httpRoute`, `httpCall`, `dispatch` and `procedure` (RULE-1); a rule
  whose shape is wrong stops the run, naming the pack that states it, the project, and the rule's place
  (HO-3). A kind the analyzer does not know is refused with the fix of a newer analyzer as well.
- A top-level field, or a project's or reader's field, the format does not know is ignored (design
  HAND-2); a field a detection, stack, rule or `unavailable` object does not have is refused.
- Format 2's JSON Schema is `tests/hand-off/hand-off-2.schema.json`, in this repository (HO-1).
- `interface` is unchanged by this plan: it lists format 2 once a command reads it (VERS-1, plan 6).

## The decisions this plan makes

1. **The JSON names of format 2,** left to the builder by the spec: `store`, `projects` (each `id`,
   `root`, `detection`, `stacks`, `rules`), `readers` (each `name`, `version`, `extensions`, `runtime`,
   `supplies`, and `command` with `update` or `unavailable` with `reason` and `fix`). A project's
   `detection` and `stacks` are format 1's, field for field.
2. **The rule data's names.** Every rule has `pack` and `kind`. `httpRoute`: `calls` and `attributes`
   (each `name`, `method`, `argument`), `groupTypes` (each `implements`, `member`, `joins`: `namespace`
   or `nested`), `groupAttributes` and `groupCalls` (each `name`, `argument`). `httpCall`: `exports` and
   `types` (each `name`, `method`), `files` (each `glob`, `method`), `calls` (each `name`, `method`,
   `argument`). `dispatch`: `handler`, `message`, `sends`, `handles`. `procedure`: `calls` (each `name`,
   `argument`), `members` (each `member`, `marker`), `constants` (each `marker`). A missing `method`
   means any; `argument` is a position from 0 or a name. A rule of each kind names at least one of its
   lists (`dispatch`: a handler and at least one handling method).
3. **A rule's names** are written as RULE-1 says: a simple name, or a dotted name whose last part is
   the simple name and whose earlier parts are its namespace (or, for a member, its type), with
   `` `n `` after it for a generic arity. They are ASCII letters, digits, `_` and `$`, so the schema and
   the analyzer agree. What a name matches is the graph's (plan 2).
4. **`interface` stays as it is.** `HAND_OFF_FORMATS` stays `[1]`, so the line for a format the analyzer
   does not read still says `(1)`; plan 6 adds 2 when `impact` and `links` read it, and changes those
   lines' tests. Until then, saying the analyzer reads format 2 would tell yak something no command does.
5. **The modules are `pub mod` and marked unused outside their tests** with
   `#[cfg_attr(not(test), expect(dead_code, reason = ...))]`, so the lint gate passes until plan 6
   uses them, and the expectation warns the moment it does.
6. **Unit tests, in `src/hand_off/store/tests.rs` and `src/hand_off/rules/tests.rs`,** since no command
   reads format 2 yet. The format's schema is checked against what the analyzer reads in the store's
   tests, as `tests/hand-off-schema.test.rs` does for format 1.
7. **A project's declarations are checked by `declarations::check`, unchanged,** so a wrong one's line
   names the stack, not the project. A rule's line names the project, since the same pack's rule
   reaches several projects.

## Review focus

- **The schema and the analyzer disagree on a case no test lists.** The schema cannot say that ids or
  extensions are distinct, that a glob is well formed, that a rule names at least one source, or that a
  dispatch rule's message position fits the arity; the analyzer refuses each, so the schema accepts a
  little more than the analyzer. The store's tests pin both directions for every case the schema can
  state.
- **A format 1 file given to a checkout command still reads exactly as before.** Only the format line
  for 2 changes. `tests/hand-off.test.rs`'s existing cases, which run unchanged, pin it.
- **Case in extensions.** `.CSPROJ` is kept as `.csproj`, and two entries taking `.props` and `.PROPS`
  collide. The store's tests pin the first; the second follows from the same lower-casing.

### Task 1: Read and check a store's hand-off file

**Implements:** HO-1, HO-2, HO-3, HO-4

**Test:** `cargo test --release --locked --test hand-off --bins`

**Files:**
- Create: `src/hand_off/store.rs`, `src/hand_off/rules.rs`, `src/hand_off/store/tests.rs`,
  `src/hand_off/rules/tests.rs`, `tests/hand-off/hand-off-2.schema.json`
- Modify: `src/hand_off.rs`, `src/files.rs`, `src/declarations.rs`, `tests/hand-off.test.rs`,
  `tests/hand-off/README.md`

**Interfaces:**
- Consumes: format 1's checks in `src/hand_off.rs` (`absolute_path`, `folders`, `truncated`, `stacks`,
  `interface_version`); `declarations::check`; `declarations::glob_problem`, made public;
  `files::SCRIPT_ENDINGS` and `files::DECLARATION_ENDINGS`, made public.
- Produces: `hand_off::store::read(&Path) -> Result<Store, Stop>`; `Store` (`name`, `projects`,
  `readers`), `Project` (`id`, `root`, `folders`, `truncated`, `stacks`, `rules`), `Reader` (`name`,
  `version`, `extensions`, `runtime`, `supplies`, `start`), `Supply`, `Start`;
  `hand_off::rules::{Rule, Kind, Route, Call, Dispatch, Procedure, Mapped, Argument, GroupType, Joins,
  Valued, Globbed, Marked, Method, Position, Name}`, which plan 2 matches facts against.

- [ ] **Step 1: Write the failing tests**

```rust edit path=tests/hand-off.test.rs
<<<<<<< find
//! Hands the built binary a hand-off file and checks what it reads and what it refuses (spec HO-2 to
//! HO-5, RUN-3, RUN-4).
=======
//! Hands the built binary a hand-off file and checks what it reads and what it refuses (spec HO-2 to
//! HO-5, RUN-3, RUN-4; yak-graph spec HO-4).
>>>>>>> replace
<<<<<<< find
    // The format is asked before any other field, so the missing root is not what is reported.
    newer["formatVersion"] = json!(2);
=======
    // The format is asked before any other field, so the missing root is not what is reported.
    newer["formatVersion"] = json!(3);
>>>>>>> replace
<<<<<<< find
            "yak-analyzer: the hand-off file {file} is format 2, newer than any this analyzer reads (1); update \
             the analyzer's version pinned in the pack"
=======
            "yak-analyzer: the hand-off file {file} is format 3, newer than any this analyzer reads (1); update \
             the analyzer's version pinned in the pack"
>>>>>>> replace
<<<<<<< find
#[test]
fn stops_on_a_field_that_is_missing_misshapen_or_not_allowed_and_names_it() {
=======
#[test]
fn the_commands_that_read_a_checkout_refuse_a_stores_file() {
    let place = folder("hand-off-store");
    let mut store = document(&place);

    // The format is asked before any other field, so the rest of the file is a checkout's.
    store["formatVersion"] = json!(2);

    let file = written(&place, &store);

    for command in ["graph", "audit", "complexity", "duplication"] {
        assert_eq!(
            stopped(&[command, "--hand-off", &file]),
            format!(
                "yak-analyzer: the hand-off file {file} is format 2, which describes a store, and this command \
                 takes format 1, which describes one checkout; pass the hand-off file yak writes for one checkout"
            ),
            "{command}"
        );
    }
}

#[test]
fn stops_on_a_field_that_is_missing_misshapen_or_not_allowed_and_names_it() {
>>>>>>> replace
```

```rust path=src/hand_off/rules/tests.rs
//! Each kind of link rule as a store's hand-off file writes it, and the reasons a rule is refused
//! (yak-graph spec RULE-1 to RULE-5, HO-3).

use serde_json::{Value, json};

use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Route, Rule, Valued, read,
};

/// The rule written in the test, read as the pack `generic` states it.
fn of(rule: &Value) -> Result<Rule, Refusal> {
    read("generic", rule.as_object().expect("a rule is an object"))
}

/// A name with its qualifier and its arity, as a rule writes it.
fn name(qualifier: Option<&str>, simple: &str, arity: Option<u32>) -> Name {
    Name {
        qualifier: qualifier.map(str::to_owned),
        simple: simple.to_owned(),
        arity,
    }
}

/// A name with no qualifier and no arity.
fn simple(text: &str) -> Name {
    name(None, text, None)
}

/// The method GET.
fn get() -> Method {
    Method::Named("GET".to_owned())
}

/// The rule `generic` states, of the kind given.
fn generic(kind: Kind) -> Rule {
    Rule {
        pack: "generic".to_owned(),
        kind,
    }
}

#[test]
fn reads_a_route_rule_with_each_source_of_templates_and_prefixes() {
    let rule = of(&json!({
        "kind": "httpRoute",
        "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }, { "name": "Map", "argument": "pattern" }],
        "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
        "groupTypes": [
            { "implements": "Acme.Web.IEndpointGroup", "member": "Prefix", "joins": "namespace" },
            { "implements": "IArea", "member": "Path", "joins": "nested" }
        ],
        "groupAttributes": [{ "name": "Route", "argument": 0 }],
        "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Route(Route {
            calls: vec![
                Mapped {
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
                    implements: name(Some("Acme.Web"), "IEndpointGroup", None),
                    member: "Prefix".to_owned(),
                    joins: Joins::Namespace,
                },
                GroupType {
                    implements: simple("IArea"),
                    member: "Path".to_owned(),
                    joins: Joins::Nested,
                },
            ],
            group_attributes: vec![Argument {
                name: simple("Route"),
                argument: Position::Index(0),
            }],
            group_calls: vec![Argument {
                name: simple("MapGroup"),
                argument: Position::Index(0),
            }],
        })))
    );
}

#[test]
fn reads_a_call_rule_with_each_source_of_paths() {
    let rule = of(&json!({
        "kind": "httpCall",
        "exports": [{ "name": "routes" }],
        "types": [{ "name": "Api.Routes", "method": "GET" }],
        "files": [{ "glob": "src/api/**" }],
        "calls": [{ "name": "fetch", "argument": 0 }]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Call(Call {
            exports: vec![Valued {
                name: simple("routes"),
                method: Method::Any,
            }],
            types: vec![Valued {
                name: name(Some("Api"), "Routes", None),
                method: get(),
            }],
            files: vec![Globbed {
                glob: "src/api/**".to_owned(),
                method: Method::Any,
            }],
            calls: vec![Mapped {
                name: simple("fetch"),
                method: Method::Any,
                argument: Position::Index(0),
            }],
        })))
    );
}

#[test]
fn reads_a_dispatch_rule_naming_a_generic_type_with_its_namespace_and_arity() {
    let rule = of(&json!({
        "kind": "dispatch",
        "handler": "Mediator.IHandler`2",
        "message": 0,
        "sends": ["Send", "ISender.Send"],
        "handles": ["Handle", "HandleAsync"]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Dispatch(Dispatch {
            handler: name(Some("Mediator"), "IHandler", Some(2)),
            message: 0,
            sends: vec![simple("Send"), name(Some("ISender"), "Send", None)],
            handles: vec!["Handle".to_owned(), "HandleAsync".to_owned()],
        })))
    );
}

#[test]
fn reads_a_procedure_rule_with_each_source_of_names() {
    let rule = of(&json!({
        "kind": "procedure",
        "calls": [{ "name": "QueryAsync", "argument": 0 }],
        "members": [{ "member": "CommandText", "marker": "CommandType.StoredProcedure" }],
        "constants": [{ "marker": "CommandType.StoredProcedure" }]
    }));
    let marker = name(Some("CommandType"), "StoredProcedure", None);

    assert_eq!(
        rule,
        Ok(generic(Kind::Procedure(Procedure {
            calls: vec![Argument {
                name: simple("QueryAsync"),
                argument: Position::Index(0),
            }],
            members: vec![Marked {
                member: "CommandText".to_owned(),
                marker: marker.clone(),
            }],
            constants: vec![marker],
        })))
    );
}

#[test]
fn refuses_a_kind_it_does_not_know_as_one_a_newer_analyzer_may() {
    let refusal = of(&json!({ "kind": "grpcService" })).expect_err("the kind is not known");

    assert_eq!(
        refusal,
        Refusal {
            why: "`grpcService` is not a kind of rule this analyzer knows, which are `httpRoute`, `httpCall`, \
                  `dispatch` and `procedure`"
                .to_owned(),
            newer: true,
        }
    );
    assert_eq!(
        refusal.fix(),
        "change it in the pack, or, if the kind is newer than this analyzer, update the analyzer's version \
         pinned in the pack"
    );
}

#[test]
fn refuses_a_rule_whose_shape_is_wrong_saying_why() {
    let cases = [
        (json!({}), "`kind` is missing"),
        (
            json!({ "kind": "httpRoute" }),
            "a rule of the kind `httpRoute` names at least one of `calls`, `attributes`, `groupTypes`, \
             `groupAttributes` and `groupCalls`",
        ),
        (
            json!({ "kind": "httpRoute", "path": "items", "calls": [{ "name": "MapGet", "argument": 0 }] }),
            "`path` is not a field of a rule of the kind `httpRoute`",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "MapGet", "argument": 0, "verb": "GET" }] }),
            "in `calls[0]`, `verb` is not a field of this entry",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "MapGet", "method": "get", "argument": 0 }] }),
            "in `calls[0]`, `method` must be an HTTP method in capitals, as `GET`",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "MapGet", "argument": -1 }] }),
            "in `calls[0]`, `argument` must be an argument's position, from 0, or its name",
        ),
        (
            json!({ "kind": "httpRoute", "calls": [{ "name": "Map Get", "argument": 0 }] }),
            "in `calls[0]`, `name` must be a name, with its namespace before it and `` `n `` after it where \
             wanted, as ``IHandler`2``, and `Map Get` is not",
        ),
        (
            json!({ "kind": "httpRoute", "groupTypes": [{ "implements": "IGroup", "member": "Prefix", "joins": "folder" }] }),
            "in `groupTypes[0]`, `joins` must be `namespace` or `nested`",
        ),
        (
            json!({ "kind": "httpCall" }),
            "a rule of the kind `httpCall` names at least one of `exports`, `types`, `files` and `calls`",
        ),
        (
            json!({ "kind": "httpCall", "files": [{ "glob": "../api/**" }] }),
            "in `files[0]`, `glob`: the glob `../api/**` is absolute or steps out of its folder with `..`",
        ),
        (
            json!({ "kind": "dispatch", "message": 0, "handles": ["Handle"] }),
            "`handler` is missing",
        ),
        (
            json!({ "kind": "dispatch", "handler": "IHandler`2", "message": 0 }),
            "`handles` must be a list of at least one method name",
        ),
        (
            json!({ "kind": "dispatch", "handler": "IHandler`2", "message": 2, "handles": ["Handle"] }),
            "`message` is 2, and `IHandler` takes 2 type arguments, counted from 0",
        ),
        (json!({ "kind": "procedure", "calls": {} }), "`calls` must be a list"),
        (
            json!({ "kind": "procedure", "members": [{ "member": "Command Text", "marker": "CommandType.StoredProcedure" }] }),
            "in `members[0]`, `member` must be a name of letters, digits and `_`, and `Command Text` is not",
        ),
        (
            json!({ "kind": "procedure" }),
            "a rule of the kind `procedure` names at least one of `calls`, `members` and `constants`",
        ),
    ];

    for (rule, why) in cases {
        assert_eq!(
            of(&rule),
            Err(Refusal {
                why: why.to_owned(),
                newer: false,
            }),
            "{rule}"
        );
    }
}
```

```rust path=src/hand_off/store/tests.rs
//! A store's hand-off file, format 2: what is read from one the analyzer can use, each fault that stops
//! the run, and that the format's schema agrees with the analyzer (yak-graph spec HO-1 to HO-4).

use std::env;
use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value, json};

use super::{Project, Reader, Start, Store, Supply, checked, read};
use crate::hand_off::Stack;
use crate::hand_off::rules::{Kind, Mapped, Method, Name, Position, Route, Rule};

/// The format's schema, which this repository holds until yakshaver does (yak-graph spec HO-1).
const SCHEMA: &str = include_str!("../../../tests/hand-off/hand-off-2.schema.json");

/// The name the lines give the file.
const SHOWN: &str = "store.json";

/// An absolute path, on every system, in a folder that need not exist.
fn absolute(name: &str) -> String {
    env::temp_dir()
        .join(name)
        .to_str()
        .expect("the system's temporary folder is valid UTF-8")
        .to_owned()
}

/// A store's hand-off file the analyzer can use: two projects, one with a rule, and two readers, one
/// of which cannot be started.
fn document() -> Value {
    json!({
        "formatVersion": 2,
        "store": "personal",
        "projects": [
            {
                "id": "acme/api",
                "root": absolute("api"),
                "detection": { "folders": ["."], "truncated": false },
                "stacks": [{
                    "name": "csharp",
                    "interfaceVersion": 1,
                    "pack": { "data": ["**/fixtures/**"] },
                    "project": {}
                }],
                "rules": [{
                    "pack": "generic",
                    "kind": "httpRoute",
                    "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }]
                }]
            },
            {
                "id": "acme/web#main",
                "root": absolute("web"),
                "detection": { "folders": [".", "packages/app"], "truncated": true },
                "stacks": [],
                "rules": []
            }
        ],
        "readers": [
            {
                "name": "csharp",
                "version": "0.1.0",
                "extensions": [".cs", ".CSPROJ", ".props"],
                "runtime": ".NET 10 runtime",
                "supplies": ["route", "package"],
                "command": ["dotnet", absolute("csharp/reader.dll")],
                "update": "yak tools install csharp-reader"
            },
            {
                "name": "python",
                "version": "0.0.0",
                "extensions": [".py"],
                "runtime": "Python 3",
                "supplies": ["route", "call", "procedure"],
                "unavailable": { "reason": "no reader exists yet for Python" }
            }
        ]
    })
}

/// A rule of each kind, as a pack writes it.
fn every_kind() -> Value {
    json!([
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
            "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
            "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }],
            "groupAttributes": [{ "name": "Route", "argument": "template" }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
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
            "kind": "dispatch",
            "handler": "Mediator.IHandler`2",
            "message": 0,
            "sends": ["Send"],
            "handles": ["Handle", "HandleAsync"]
        },
        {
            "pack": "generic",
            "kind": "procedure",
            "calls": [{ "name": "QueryAsync", "argument": 0 }],
            "members": [{ "member": "CommandText", "marker": "CommandType.StoredProcedure" }],
            "constants": [{ "marker": "CommandType.StoredProcedure" }]
        }
    ])
}

/// A change made to a file the analyzer can use.
type Change = fn(&mut Value);

/// The line of a file the analyzer refuses.
fn refused(document: &Value) -> String {
    checked(document, SHOWN).expect_err("the file is refused").line()
}

/// The line of a file whose shape is wrong, for the problem given.
fn misshapen(problem: &str) -> String {
    format!(
        "yak-analyzer: the hand-off file {SHOWN} is not format 2: {problem}; yak writes this file, so write it \
         again with yak"
    )
}

/// Whether the format's schema accepts a document.
fn accepted(document: &Value) -> bool {
    let schema: Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");

    jsonschema::validator_for(&schema)
        .expect("the schema is a JSON Schema")
        .is_valid(document)
}

/// The object written in the test.
fn object(value: &Value) -> Map<String, Value> {
    value.as_object().expect("an object").clone()
}

/// Text from a list of words.
fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

#[test]
fn reads_a_stores_file_it_can_use() {
    let expected = Store {
        name: "personal".to_owned(),
        projects: vec![
            Project {
                id: "acme/api".to_owned(),
                root: PathBuf::from(absolute("api")),
                folders: words(&["."]),
                truncated: false,
                stacks: vec![Stack {
                    name: "csharp".to_owned(),
                    interface_version: Some(1),
                    pack: object(&json!({ "data": ["**/fixtures/**"] })),
                    project: Map::new(),
                }],
                rules: vec![Rule {
                    pack: "generic".to_owned(),
                    kind: Kind::Route(Route {
                        calls: vec![Mapped {
                            name: Name {
                                qualifier: None,
                                simple: "MapGet".to_owned(),
                                arity: None,
                            },
                            method: Method::Named("GET".to_owned()),
                            argument: Position::Index(0),
                        }],
                        ..Route::default()
                    }),
                }],
            },
            Project {
                id: "acme/web#main".to_owned(),
                root: PathBuf::from(absolute("web")),
                folders: words(&[".", "packages/app"]),
                truncated: true,
                stacks: Vec::new(),
                rules: Vec::new(),
            },
        ],
        readers: vec![
            Reader {
                name: "csharp".to_owned(),
                version: "0.1.0".to_owned(),
                // An extension is kept in lower case, since files are given to readers by it whatever its case.
                extensions: words(&[".cs", ".csproj", ".props"]),
                runtime: ".NET 10 runtime".to_owned(),
                supplies: vec![Supply::Route, Supply::Package],
                start: Start::Command {
                    command: vec!["dotnet".to_owned(), absolute("csharp/reader.dll")],
                    update: "yak tools install csharp-reader".to_owned(),
                },
            },
            Reader {
                name: "python".to_owned(),
                version: "0.0.0".to_owned(),
                extensions: words(&[".py"]),
                runtime: "Python 3".to_owned(),
                supplies: vec![Supply::Route, Supply::Call, Supply::Procedure],
                start: Start::Unavailable {
                    reason: "no reader exists yet for Python".to_owned(),
                    fix: None,
                },
            },
        ],
    };

    assert_eq!(checked(&document(), SHOWN).expect("the file can be used"), expected);
}

#[test]
fn reads_the_file_from_disk_passing_over_a_byte_order_mark_and_a_field_it_does_not_know() {
    let mut handed = document();

    handed["viewer"] = json!({ "port": 4000 });

    let file = env::temp_dir().join("yak-analyzer-store-hand-off.json");
    let mut bytes = b"\xEF\xBB\xBF".to_vec();

    bytes.extend(handed.to_string().into_bytes());
    fs::write(&file, bytes).expect("the file can be written");

    let stored = read(&file);

    // The file is only the test's own, so whether it is removed changes nothing the test checks.
    let _ = fs::remove_file(&file);

    assert_eq!(stored.expect("the file can be used").projects.len(), 2);
}

#[test]
fn refuses_a_checkouts_file_and_a_format_it_does_not_read() {
    let mut checkout = document();
    let mut newer = document();
    let mut older = document();

    checkout["formatVersion"] = json!(1);
    newer["formatVersion"] = json!(3);
    older["formatVersion"] = json!(0);

    assert_eq!(
        refused(&checkout),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 1, which describes one checkout, and this command \
             takes format 2, which describes a store; pass the hand-off file yak writes for a store"
        )
    );
    assert_eq!(
        refused(&newer),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 3, newer than any this analyzer reads (1); update \
             the analyzer's version pinned in the pack"
        )
    );
    assert_eq!(
        refused(&older),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 0, older than any this analyzer reads (1); update yak"
        )
    );
}

/// Checks that each change, made to a file the analyzer can use, stops the run with its problem.
fn stops_with(cases: &[(Change, &str)]) {
    for (change, problem) in cases {
        let mut handed = document();

        change(&mut handed);

        assert_eq!(refused(&handed), misshapen(problem), "{problem}");
    }
}

#[test]
fn stops_on_a_field_of_the_store_or_its_projects_that_is_missing_or_misshapen_and_names_it() {
    stops_with(&[
        (
            |handed| {
                handed.as_object_mut().expect("an object").remove("store");
            },
            "`store` is missing",
        ),
        (|handed| handed["projects"] = json!({}), "`projects` must be a list"),
        (
            |handed| handed["projects"][0]["id"] = json!("acme"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
             checkout, and `acme` is not",
        ),
        (
            |handed| handed["projects"][0]["id"] = json!("acme/api#"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled \
             checkout, and `acme/api#` is not",
        ),
        (
            |handed| handed["projects"][1]["root"] = json!("web"),
            "in `projects[1]`, `root` must be an absolute path",
        ),
        (
            |handed| {
                handed["projects"][0]
                    .as_object_mut()
                    .expect("an object")
                    .remove("detection");
            },
            "in `projects[0]`, `detection` is missing",
        ),
        (
            |handed| handed["projects"][0]["stacks"][0]["tool"] = json!("analyzer"),
            "in `projects[0]`, `stacks[0].tool` is not a field of the format",
        ),
        (
            |handed| {
                handed["projects"][1]
                    .as_object_mut()
                    .expect("an object")
                    .remove("rules");
            },
            "in `projects[1]`, `rules` is missing",
        ),
        (
            |handed| handed["projects"][0]["rules"][0]["pack"] = json!(""),
            "in `projects[0]`, in `rules[0]`, `pack` must be text that is not empty",
        ),
        (
            |handed| handed["projects"][1]["id"] = json!("acme/api"),
            "two projects have the id `acme/api`",
        ),
    ]);
}

#[test]
fn stops_on_a_reader_that_is_misshapen_repeated_or_takes_another_readers_files_and_names_it() {
    stops_with(&[
        (|handed| handed["readers"] = json!(null), "`readers` must be a list"),
        (
            |handed| handed["readers"][0]["extensions"] = json!([]),
            "in `readers[0]`, `extensions` must be a list of at least one extension",
        ),
        (
            |handed| handed["readers"][0]["extensions"] = json!(["cs"]),
            "in `readers[0]`, `extensions[0]` must be an extension: `.` and a name with no `/`, `\\` or space",
        ),
        (
            |handed| handed["readers"][0]["extensions"] = json!([".cs", ".CS"]),
            "in `readers[0]`, `extensions[1]` takes `.cs` a second time",
        ),
        (
            |handed| handed["readers"][0]["supplies"] = json!(["table"]),
            "in `readers[0]`, `supplies[0]` must be one of `route`, `call`, `procedure` and `package`",
        ),
        (
            |handed| handed["readers"][0]["supplies"] = json!(["route", "route"]),
            "in `readers[0]`, `supplies[1]` names `route` a second time",
        ),
        (
            |handed| handed["readers"][0]["unavailable"] = json!({ "reason": "not installed" }),
            "in `readers[0]`, a reader has a `command` or, when it cannot be started, `unavailable`, and not both",
        ),
        (
            |handed| {
                handed["readers"][1]
                    .as_object_mut()
                    .expect("an object")
                    .remove("unavailable");
            },
            "in `readers[1]`, a reader has a `command` or, when it cannot be started, `unavailable`, and not both",
        ),
        (
            |handed| handed["readers"][0]["command"] = json!([]),
            "in `readers[0]`, `command` must be a list of at least one word, each text that is not empty",
        ),
        (
            |handed| {
                handed["readers"][0]
                    .as_object_mut()
                    .expect("an object")
                    .remove("update");
            },
            "in `readers[0]`, `update` is missing",
        ),
        (
            |handed| handed["readers"][1]["unavailable"]["when"] = json!("later"),
            "in `readers[1]`, `unavailable.when` is not a field of the format",
        ),
        (
            |handed| handed["readers"][1]["extensions"] = json!([".PROPS"]),
            "the readers `csharp` and `python` both take `.props`",
        ),
        (
            |handed| handed["readers"][1]["extensions"] = json!([".TSX"]),
            "the reader `python` names `.tsx`, which the analyzer's own reader takes",
        ),
        (
            |handed| handed["readers"][1]["extensions"] = json!([".vue"]),
            "the reader `python` names `.vue`, which the analyzer's own reader takes",
        ),
    ]);
}

#[test]
fn checks_each_stacks_interface_version_and_declarations_as_a_checkouts_file_does() {
    let mut newer = document();
    let mut wrong = document();

    newer["projects"][0]["stacks"][0]["interfaceVersion"] = json!(2);
    wrong["projects"][0]["stacks"][0]["project"]["entries"] = json!(5);

    assert_eq!(
        refused(&newer),
        format!(
            "yak-analyzer: the stack `csharp` in {SHOWN} states declarations for interface version 2, and this \
             analyzer speaks version 1; update the analyzer's version pinned in the pack"
        )
    );

    let line = refused(&wrong);

    assert!(
        line.starts_with(
            "yak-analyzer: cannot use the declaration `entries` that the project states for the stack `csharp`: "
        ),
        "{line}"
    );
}

#[test]
fn stops_on_a_rule_it_cannot_use_naming_the_pack_the_project_and_the_rules_place() {
    let mut wrong = document();
    let mut newer = document();

    wrong["projects"][0]["rules"][0]["calls"][0]["argument"] = json!(-1);
    newer["projects"][0]["rules"][0]["kind"] = json!("grpcService");

    assert_eq!(
        refused(&wrong),
        format!(
            "yak-analyzer: cannot use the rule `rules[0]` that the pack `generic` states for the project \
             `acme/api` in {SHOWN}: in `calls[0]`, `argument` must be an argument's position, from 0, or its \
             name; change it in the pack"
        )
    );
    assert_eq!(
        refused(&newer),
        format!(
            "yak-analyzer: cannot use the rule `rules[0]` that the pack `generic` states for the project \
             `acme/api` in {SHOWN}: `grpcService` is not a kind of rule this analyzer knows, which are \
             `httpRoute`, `httpCall`, `dispatch` and `procedure`; change it in the pack, or, if the kind is \
             newer than this analyzer, update the analyzer's version pinned in the pack"
        )
    );
}

#[test]
fn the_schema_accepts_what_the_analyzer_reads_and_refuses_what_it_refuses() {
    let plain = document();
    let mut with_more = document();
    let mut with_a_fix = document();
    let mut with_every_kind = document();

    with_more["viewer"] = json!({ "port": 4000 });
    with_a_fix["readers"][1]["unavailable"]["fix"] = json!("none yet");
    with_every_kind["projects"][1]["rules"] = every_kind();

    for (name, handed) in [
        ("plain", plain),
        ("with a field the format does not know", with_more),
        ("with a fix for a reader that cannot start", with_a_fix),
        ("with a rule of every kind", with_every_kind),
    ] {
        assert!(accepted(&handed), "{name}");
        assert!(checked(&handed, SHOWN).is_ok(), "{name}");
    }

    let wrong: [(&str, Change); 10] = [
        ("a checkout's format", |handed| {
            handed["formatVersion"] = json!(1);
        }),
        ("no store", |handed| {
            handed.as_object_mut().expect("an object").remove("store");
        }),
        ("an id with no repository", |handed| {
            handed["projects"][0]["id"] = json!("acme");
        }),
        ("a field a stack does not have", |handed| {
            handed["projects"][0]["stacks"][0]["tool"] = json!("analyzer");
        }),
        ("an extension with no dot", |handed| {
            handed["readers"][0]["extensions"] = json!(["cs"]);
        }),
        ("a supply the format does not name", |handed| {
            handed["readers"][0]["supplies"] = json!(["table"]);
        }),
        ("a command and a reason it cannot start", |handed| {
            handed["readers"][0]["unavailable"] = json!({ "reason": "not installed" });
        }),
        ("a kind of rule the format does not name", |handed| {
            handed["projects"][0]["rules"][0]["kind"] = json!("grpcService");
        }),
        ("a rule's argument below 0", |handed| {
            handed["projects"][0]["rules"][0]["calls"][0]["argument"] = json!(-1);
        }),
        ("a field a rule does not have", |handed| {
            handed["projects"][0]["rules"][0]["path"] = json!("items");
        }),
    ];

    for (name, change) in wrong {
        let mut handed = document();

        change(&mut handed);

        assert!(!accepted(&handed), "{name}");
        assert!(checked(&handed, SHOWN).is_err(), "{name}");
    }
}
```

```json path=tests/hand-off/hand-off-2.schema.json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "yak hand-off file, format 2",
  "description": "What yak hands yak-analyzer for a store: every project the store tracks, read from its checkout or from the worktree a question is asked in, each with its declarations and the link rules that apply to it, and the reader programs that read the languages the analyzer does not read itself. yak replaces the file whole before each question. A reader ignores a top-level field, or a project's or reader's field, it does not know.",
  "type": "object",
  "properties": {
    "formatVersion": {
      "type": "number",
      "const": 2,
      "description": "The hand-off format: 2, a store's. Format 1 is one checkout's."
    },
    "store": {
      "$ref": "#/$defs/text",
      "description": "The store's name, which answers print."
    },
    "projects": {
      "type": "array",
      "items": { "$ref": "#/$defs/project" },
      "description": "Every project of the store, each read from one folder."
    },
    "readers": {
      "type": "array",
      "items": { "$ref": "#/$defs/reader" },
      "description": "The reader programs, each with the extensions of the files it reads. The analyzer's own reader, for TypeScript and JavaScript, has no entry."
    }
  },
  "required": ["formatVersion", "store", "projects", "readers"],
  "$defs": {
    "text": {
      "type": "string",
      "minLength": 1
    },
    "project": {
      "type": "object",
      "properties": {
        "id": {
          "type": "string",
          "pattern": "^[^/#\\s]+/[^/#\\s]+(#[^/#\\s]+)?$",
          "description": "`<owner>/<repository>`, or `<owner>/<repository>#<label>` for a checkout yak registered with a label. Unique in the file."
        },
        "root": {
          "$ref": "#/$defs/text",
          "description": "The folder to read: absolute, the project's registered checkout, or the worktree the question is asked from."
        },
        "detection": {
          "type": "object",
          "properties": {
            "folders": {
              "type": "array",
              "minItems": 1,
              "items": { "$ref": "#/$defs/text" },
              "description": "The folders, each relative to `root` with forward slashes. The first is `.`."
            },
            "truncated": {
              "type": "boolean",
              "description": "True when detection stopped at its limit of folders."
            }
          },
          "required": ["folders", "truncated"],
          "additionalProperties": false,
          "description": "The folders yak looked in for stacks, as format 1 carries them."
        },
        "stacks": {
          "type": "array",
          "items": { "$ref": "#/$defs/stack" },
          "description": "The project's stacks and their declarations, as format 1 carries them."
        },
        "rules": {
          "type": "array",
          "items": { "$ref": "#/$defs/rule" },
          "description": "The link rules that apply to the project: those of every pack it installs."
        }
      },
      "required": ["id", "root", "detection", "stacks", "rules"]
    },
    "stack": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/text" },
        "interfaceVersion": {
          "type": "integer",
          "exclusiveMinimum": 0,
          "maximum": 9007199254740991
        },
        "pack": {
          "type": "object",
          "description": "The pack's declarations: each key with its value, any JSON."
        },
        "project": {
          "type": "object",
          "additionalProperties": {
            "anyOf": [
              { "type": "array", "items": { "type": "string" } },
              { "type": "integer", "exclusiveMinimum": 0, "maximum": 9007199254740991 }
            ]
          },
          "description": "The project's own declarations under this stack."
        }
      },
      "required": ["name", "pack", "project"],
      "additionalProperties": false
    },
    "reader": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/text" },
        "version": { "$ref": "#/$defs/text" },
        "extensions": {
          "type": "array",
          "minItems": 1,
          "uniqueItems": true,
          "items": { "type": "string", "pattern": "^\\.[^/\\\\\\s]+$" },
          "description": "The extensions of the files the reader takes, compared without regard to letter case. No two readers take one, and none takes one the analyzer's own reader takes."
        },
        "runtime": {
          "$ref": "#/$defs/text",
          "description": "The runtime the reader needs, as a person names it: `.NET 10 runtime`."
        },
        "supplies": {
          "type": "array",
          "uniqueItems": true,
          "items": { "enum": ["route", "call", "procedure", "package"] },
          "description": "The kinds of link end the reader's files supply."
        },
        "command": {
          "type": "array",
          "minItems": 1,
          "items": { "$ref": "#/$defs/text" },
          "description": "The program and its arguments that start the reader, run with no shell."
        },
        "update": {
          "$ref": "#/$defs/text",
          "description": "The command a person runs to update the reader."
        },
        "unavailable": {
          "type": "object",
          "properties": {
            "reason": { "$ref": "#/$defs/text" },
            "fix": { "$ref": "#/$defs/text" }
          },
          "required": ["reason"],
          "additionalProperties": false,
          "description": "Why the reader cannot be started, with the fix where there is one."
        }
      },
      "required": ["name", "version", "extensions", "runtime", "supplies"],
      "oneOf": [
        { "required": ["command", "update"], "not": { "required": ["unavailable"] } },
        { "required": ["unavailable"], "not": { "required": ["command"] } }
      ]
    },
    "name": {
      "type": "string",
      "pattern": "^[A-Za-z_$][A-Za-z0-9_$]*(\\.[A-Za-z_$][A-Za-z0-9_$]*)*(`[1-9][0-9]*)?$",
      "description": "A type's or member's name: its simple name, with its namespace or type before it where wanted and its generic arity after it, as `Mediator.IHandler`2`."
    },
    "identifier": {
      "type": "string",
      "pattern": "^[A-Za-z_$][A-Za-z0-9_$]*$"
    },
    "method": {
      "type": "string",
      "pattern": "^[A-Z]+$",
      "description": "An HTTP method in capitals. A source with none has every method."
    },
    "argument": {
      "anyOf": [
        { "type": "integer", "minimum": 0, "maximum": 4294967295 },
        { "$ref": "#/$defs/identifier" }
      ],
      "description": "An argument's position, from 0, or its name."
    },
    "mapped": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/name" },
        "method": { "$ref": "#/$defs/method" },
        "argument": { "$ref": "#/$defs/argument" }
      },
      "required": ["name", "argument"],
      "additionalProperties": false
    },
    "named": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/name" },
        "argument": { "$ref": "#/$defs/argument" }
      },
      "required": ["name", "argument"],
      "additionalProperties": false
    },
    "valued": {
      "type": "object",
      "properties": {
        "name": { "$ref": "#/$defs/name" },
        "method": { "$ref": "#/$defs/method" }
      },
      "required": ["name"],
      "additionalProperties": false
    },
    "rule": {
      "oneOf": [
        { "$ref": "#/$defs/httpRoute" },
        { "$ref": "#/$defs/httpCall" },
        { "$ref": "#/$defs/dispatch" },
        { "$ref": "#/$defs/procedure" }
      ]
    },
    "httpRoute": {
      "type": "object",
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "httpRoute" },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "attributes": { "type": "array", "items": { "$ref": "#/$defs/mapped" } },
        "groupTypes": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "implements": { "$ref": "#/$defs/name" },
              "member": { "$ref": "#/$defs/identifier" },
              "joins": { "enum": ["namespace", "nested"] }
            },
            "required": ["implements", "member", "joins"],
            "additionalProperties": false
          }
        },
        "groupAttributes": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "groupCalls": { "type": "array", "items": { "$ref": "#/$defs/named" } }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
    },
    "httpCall": {
      "type": "object",
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "httpCall" },
        "exports": { "type": "array", "items": { "$ref": "#/$defs/valued" } },
        "types": { "type": "array", "items": { "$ref": "#/$defs/valued" } },
        "files": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "glob": { "$ref": "#/$defs/text" },
              "method": { "$ref": "#/$defs/method" }
            },
            "required": ["glob"],
            "additionalProperties": false
          }
        },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/mapped" } }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
    },
    "dispatch": {
      "type": "object",
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "dispatch" },
        "handler": { "$ref": "#/$defs/name" },
        "message": { "type": "integer", "minimum": 0, "maximum": 4294967295 },
        "sends": { "type": "array", "items": { "$ref": "#/$defs/name" } },
        "handles": { "type": "array", "minItems": 1, "items": { "$ref": "#/$defs/identifier" } }
      },
      "required": ["pack", "kind", "handler", "message", "handles"],
      "additionalProperties": false
    },
    "procedure": {
      "type": "object",
      "properties": {
        "pack": { "$ref": "#/$defs/text" },
        "kind": { "const": "procedure" },
        "calls": { "type": "array", "items": { "$ref": "#/$defs/named" } },
        "members": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "member": { "$ref": "#/$defs/identifier" },
              "marker": { "$ref": "#/$defs/name" }
            },
            "required": ["member", "marker"],
            "additionalProperties": false
          }
        },
        "constants": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "marker": { "$ref": "#/$defs/name" }
            },
            "required": ["marker"],
            "additionalProperties": false
          }
        }
      },
      "required": ["pack", "kind"],
      "additionalProperties": false
    }
  }
}
```

```markdown edit path=tests/hand-off/README.md
<<<<<<< find
When the schema changes in yakshaver, copy it again, write the new commit and digest here, and change
the tests that depend on it in the same commit. `scripts/hand-off-schema.test.mjs` fails when the copy
and the digest written here disagree.
=======
When the schema changes in yakshaver, copy it again, write the new commit and digest here, and change
the tests that depend on it in the same commit. `scripts/hand-off-schema.test.mjs` fails when the copy
and the digest written here disagree.

## Format 2

`hand-off-2.schema.json` is the JSON Schema of hand-off format 2, the file yak writes for a store and
hands to `yak-analyzer impact` and `links` (yak-graph spec HO-1). It is not a copy: it is written here
first, and its home is to be in yakshaver, through the work item the yak-graph spec owes there
(OWED-1). Until it moves, this file is the original. The analyzer's unit tests, in
`src/hand_off/store/tests.rs`, check that it accepts what the analyzer reads and refuses what the
analyzer refuses.
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --test hand-off --bins
```

Expected: `the_commands_that_read_a_checkout_refuse_a_stores_file` and
`stops_on_a_format_it_does_not_read_and_says_which_side_to_update` fail, since a format 2 file is
still read as a newer format; the unit tests are not built yet, since no module declares them.

- [ ] **Step 3: Write the code**

```rust edit path=src/files.rs
<<<<<<< find
/// The endings of a type declaration file. They are asked before a script's, which they end in.
const DECLARATION_ENDINGS: [&str; 3] = [".d.ts", ".d.mts", ".d.cts"];

/// The endings of a script.
const SCRIPT_ENDINGS: [&str; 8] = [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"];
=======
/// The endings of a type declaration file. They are asked before a script's, which they end in.
pub const DECLARATION_ENDINGS: [&str; 3] = [".d.ts", ".d.mts", ".d.cts"];

/// The endings of a script.
pub const SCRIPT_ENDINGS: [&str; 8] = [".ts", ".tsx", ".mts", ".cts", ".js", ".jsx", ".mjs", ".cjs"];
>>>>>>> replace
```

```rust edit path=src/declarations.rs
<<<<<<< find
/// Why a glob cannot be used, or nothing when it can (spec KEY-5).
fn glob_problem(glob: &str) -> Option<String> {
=======
/// Why a glob cannot be used, or nothing when it can (spec KEY-5).
pub fn glob_problem(glob: &str) -> Option<String> {
>>>>>>> replace
```

```rust edit path=src/hand_off.rs
<<<<<<< find
//! Reads the hand-off file yak writes for one checkout (spec HO-1 to HO-4).
//!
//! The file is checked in a fixed order, so that two faults in one file always give the same line: that
//! it can be read, its format version, the shape of each field, and then each stack's interface version
//! (spec RUN-4).

use std::fs;
=======
//! Reads the hand-off file yak writes for one checkout (spec HO-1 to HO-4).
//!
//! The file is checked in a fixed order, so that two faults in one file always give the same line: that
//! it can be read, its format version, the shape of each field, and then each stack's interface version
//! (spec RUN-4).
//!
//! A store's hand-off file, format 2, is read by `store`, with the link rules it carries read by
//! `rules`; each command takes one of the two formats and refuses the other (yak-graph spec HO-1, HO-4).

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's sixth plan"
    )
)]
pub mod rules;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's sixth plan"
    )
)]
pub mod store;

use std::fs;
>>>>>>> replace
<<<<<<< find
/// One stack and the declarations it carries, the pack's kept apart from the project's.
#[derive(Debug)]
pub struct Stack {
=======
/// One stack and the declarations it carries, the pack's kept apart from the project's.
#[derive(Debug, PartialEq)]
pub struct Stack {
>>>>>>> replace
<<<<<<< find
/// Reads and checks the hand-off file at the path given.
pub fn read(path: &Path) -> Result<HandOff, Stop> {
    let shown = path.display();
    let bytes = fs::read(path).map_err(|error| {
        Stop::new(format!(
            "the hand-off file {shown} cannot be read ({error}); pass the path of the file yak wrote for this \
             checkout"
        ))
    })?;
    // A byte-order mark at the start of a file is passed over (spec PARSE-1).
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
    let document: Value = serde_json::from_slice(text).map_err(|error| {
        Stop::new(format!(
            "the hand-off file {shown} is not JSON (line {}, column {}); yak writes this file, so write it again \
             with yak",
            error.line(),
            error.column()
        ))
    })?;
    let shape = |problem: String| {
=======
/// Reads and checks the hand-off file at the path given.
pub fn read(path: &Path) -> Result<HandOff, Stop> {
    let shown = path.display();
    let document = loaded(path, "this checkout")?;
    let shape = |problem: String| {
>>>>>>> replace
<<<<<<< find
    format_version(fields, &shown.to_string()).map_err(|stopped| match stopped {
=======
    format_version(fields, &shown.to_string(), Format::Checkout).map_err(|stopped| match stopped {
>>>>>>> replace
<<<<<<< find
/// What can be wrong with the format version: a format the analyzer does not read, or a shape.
enum Fault {
=======
/// The hand-off file at the path given, parsed, with a byte-order mark at its start passed over (spec
/// PARSE-1). `written_for` says what yak wrote the file for, in the line of a file that cannot be read.
fn loaded(path: &Path, written_for: &str) -> Result<Value, Stop> {
    let shown = path.display();
    let bytes = fs::read(path).map_err(|error| {
        Stop::new(format!(
            "the hand-off file {shown} cannot be read ({error}); pass the path of the file yak wrote for \
             {written_for}"
        ))
    })?;
    let text = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);

    serde_json::from_slice(text).map_err(|error| {
        Stop::new(format!(
            "the hand-off file {shown} is not JSON (line {}, column {}); yak writes this file, so write it again \
             with yak",
            error.line(),
            error.column()
        ))
    })
}

/// The two formats of hand-off file: one checkout's, which the commands that read a checkout take, and a
/// store's, which the commands that read a store take (yak-graph spec HO-1, HO-4).
#[derive(Clone, Copy)]
enum Format {
    /// Format 1, one checkout's.
    Checkout,
    /// Format 2, a store's.
    Store,
}

impl Format {
    /// The format's version, as a file states it.
    const fn version(self) -> f64 {
        match self {
            Self::Checkout => 1.0,
            Self::Store => 2.0,
        }
    }

    /// The other format.
    const fn other(self) -> Self {
        match self {
            Self::Checkout => Self::Store,
            Self::Store => Self::Checkout,
        }
    }

    /// What a file of the format describes, for the line that refuses it.
    const fn describes(self) -> &'static str {
        match self {
            Self::Checkout => "one checkout",
            Self::Store => "a store",
        }
    }
}

/// What can be wrong with the format version: a format the analyzer does not read, or a shape.
enum Fault {
>>>>>>> replace
<<<<<<< find
/// Checks the format version, before any other field is looked at (spec HO-3).
fn format_version(fields: &Map<String, Value>, shown: &str) -> Result<(), Fault> {
    let stated = fields
        .get("formatVersion")
        .ok_or_else(|| Fault::Shape("`formatVersion` is missing".to_owned()))?
        .as_f64()
        .filter(|number| number.fract() == 0.0)
        .ok_or_else(|| Fault::Shape("`formatVersion` must be a whole number".to_owned()))?;
    let reads = HAND_OFF_FORMATS.map(|format| format.to_string()).join(", ");
=======
/// Checks the format version, before any other field is looked at (spec HO-3): the format the command
/// takes, and not the other one (yak-graph spec HO-4).
fn format_version(fields: &Map<String, Value>, shown: &str, wanted: Format) -> Result<(), Fault> {
    let stated = fields
        .get("formatVersion")
        .ok_or_else(|| Fault::Shape("`formatVersion` is missing".to_owned()))?
        .as_f64()
        .filter(|number| number.fract() == 0.0)
        .ok_or_else(|| Fault::Shape("`formatVersion` must be a whole number".to_owned()))?;
    let given = |format: Format| (stated - format.version()).abs() < f64::EPSILON;

    if given(wanted) {
        return Ok(());
    }

    let other = wanted.other();

    if given(other) {
        return Err(Fault::Stop(Stop::new(format!(
            "the hand-off file {shown} is format {stated}, which describes {}, and this command takes format {}, \
             which describes {}; pass the hand-off file yak writes for {}",
            other.describes(),
            wanted.version(),
            wanted.describes(),
            wanted.describes()
        ))));
    }

    let reads = HAND_OFF_FORMATS.map(|format| format.to_string()).join(", ");
>>>>>>> replace
```

```rust path=src/hand_off/rules.rs
//! The link rules a store's hand-off file carries: each of one of the four kinds the analyzer knows,
//! with everything else about it the rule's data, and the check of each rule's shape (yak-graph spec
//! RULE-1 to RULE-5, HO-3).
//!
//! What a rule means, which facts it makes link ends of, is the graph's; this part only reads what the
//! pack wrote.

#[cfg(test)]
mod tests;

use serde_json::{Map, Value};

use crate::declarations::glob_problem;

/// The kinds of rule the analyzer knows, as a hand-off file names them (yak-graph spec RULE-1).
const KINDS: [&str; 4] = ["httpRoute", "httpCall", "dispatch", "procedure"];

/// The lists a route rule may name (yak-graph spec RULE-2).
const ROUTE_FIELDS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];

/// The lists a call rule may name (yak-graph spec RULE-3).
const CALL_FIELDS: [&str; 4] = ["exports", "types", "files", "calls"];

/// The fields of a dispatch rule (yak-graph spec RULE-4).
const DISPATCH_FIELDS: [&str; 4] = ["handler", "message", "sends", "handles"];

/// The lists a procedure rule may name (yak-graph spec RULE-5).
const PROCEDURE_FIELDS: [&str; 3] = ["calls", "members", "constants"];

/// One rule, with the pack that states it.
#[derive(Debug, PartialEq)]
pub struct Rule {
    /// The pack that states the rule, which the lines about it name.
    pub pack: String,
    /// The rule's kind, with its data.
    pub kind: Kind,
}

/// A rule's kind, with its data.
#[derive(Debug, PartialEq)]
pub enum Kind {
    /// Makes HTTP route ends (yak-graph spec RULE-2).
    Route(Route),
    /// Makes HTTP call ends (yak-graph spec RULE-3).
    Call(Call),
    /// Links the places that send a message to its handler, through a mediator (yak-graph spec RULE-4).
    Dispatch(Dispatch),
    /// Makes procedure-call ends (yak-graph spec RULE-5).
    Procedure(Procedure),
}

/// Which string uses are route templates, and where their prefixes come from (yak-graph spec RULE-2).
#[derive(Debug, Default, PartialEq)]
pub struct Route {
    /// Calls whose argument is a route template, each name with its HTTP method.
    pub calls: Vec<Mapped>,
    /// Attributes on a method whose argument is a route template, each with its HTTP method.
    pub attributes: Vec<Mapped>,
    /// Types that supply a prefix, from a member, to the routes they group.
    pub group_types: Vec<GroupType>,
    /// Attributes on a type whose argument is a prefix to the routes of its methods.
    pub group_attributes: Vec<Argument>,
    /// Calls whose argument is a prefix to the routes mapped on the value they return.
    pub group_calls: Vec<Argument>,
}

/// Which string uses are request paths (yak-graph spec RULE-3).
#[derive(Debug, Default, PartialEq)]
pub struct Call {
    /// Exports whose object's string values are paths.
    pub exports: Vec<Valued>,
    /// Types whose members' string values are paths.
    pub types: Vec<Valued>,
    /// Files whose constants are paths.
    pub files: Vec<Globbed>,
    /// Calls whose argument is a path, each name with its HTTP method.
    pub calls: Vec<Mapped>,
}

/// A mediator's handler type, and how its messages are sent and handled (yak-graph spec RULE-4).
#[derive(Debug, PartialEq)]
pub struct Dispatch {
    /// The generic type a handler implements.
    pub handler: Name,
    /// The position of the message type among the handler type's type arguments, from 0.
    pub message: u32,
    /// The calls through which a reference to the message type sends it; with none, every reference does.
    pub sends: Vec<Name>,
    /// The names of a handler's handling methods.
    pub handles: Vec<String>,
}

/// Which string uses name a procedure (yak-graph spec RULE-5).
#[derive(Debug, Default, PartialEq)]
pub struct Procedure {
    /// Calls whose argument names the procedure.
    pub calls: Vec<Argument>,
    /// Members whose assigned value names the procedure, in a method that references the marker.
    pub members: Vec<Marked>,
    /// Markers whose reference makes the constants of a method that are shaped like an object's name
    /// procedure names.
    pub constants: Vec<Name>,
}

/// A call or attribute whose argument is a template or a path, with the HTTP method it means.
#[derive(Debug, PartialEq)]
pub struct Mapped {
    /// The call's or attribute's name.
    pub name: Name,
    /// The HTTP method it means.
    pub method: Method,
    /// Which of its arguments.
    pub argument: Position,
}

/// A call or attribute whose argument is a prefix or a procedure's name.
#[derive(Debug, PartialEq)]
pub struct Argument {
    /// The call's or attribute's name.
    pub name: Name,
    /// Which of its arguments.
    pub argument: Position,
}

/// A type that supplies a prefix to the routes it groups (yak-graph spec RULE-2).
#[derive(Debug, PartialEq)]
pub struct GroupType {
    /// The type a group type implements or extends.
    pub implements: Name,
    /// The property or constant whose value is the prefix.
    pub member: String,
    /// Which routes the prefix joins.
    pub joins: Joins,
}

/// Which routes a group type's prefix joins (yak-graph spec RULE-2).
#[derive(Debug, PartialEq)]
pub enum Joins {
    /// Those mapped in types of the group type's namespace, and not of namespaces under it.
    Namespace,
    /// Those mapped in types declared within the group type's body.
    Nested,
}

/// An export or a type whose string values are paths, with the HTTP method they mean.
#[derive(Debug, PartialEq)]
pub struct Valued {
    /// The export's or type's name.
    pub name: Name,
    /// The HTTP method its paths mean.
    pub method: Method,
}

/// Files whose constants are paths, with the HTTP method they mean.
#[derive(Debug, PartialEq)]
pub struct Globbed {
    /// The glob that matches the files, relative to the project's root.
    pub glob: String,
    /// The HTTP method their paths mean.
    pub method: Method,
}

/// A member whose assigned value names a procedure, in a method that references a marker.
#[derive(Debug, PartialEq)]
pub struct Marked {
    /// The member's name.
    pub member: String,
    /// The symbol the method must reference.
    pub marker: Name,
}

/// The HTTP method a source of templates or paths means.
#[derive(Debug, PartialEq)]
pub enum Method {
    /// Every method: the rule names none.
    Any,
    /// One method, in capitals.
    Named(String),
}

/// Which argument of a call or attribute.
#[derive(Debug, PartialEq)]
pub enum Position {
    /// The argument at this position, from 0.
    Index(u32),
    /// The argument of this name.
    Name(String),
}

/// A type's or member's name as a rule writes it (yak-graph spec RULE-1).
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    /// What comes before the simple name: a type's namespace, or a member's type.
    pub qualifier: Option<String>,
    /// The simple name.
    pub simple: String,
    /// The generic arity, where the rule gives one.
    pub arity: Option<u32>,
}

impl Name {
    /// Reads a name as a rule writes it, or nothing when it is not one.
    fn parse(text: &str) -> Option<Self> {
        let (path, arity) = match text.split_once('`') {
            Some((path, arity)) => (path, Some(Self::arity(arity)?)),
            None => (text, None),
        };

        if !path.split('.').all(is_identifier) {
            return None;
        }

        let (qualifier, simple) = path
            .rsplit_once('.')
            .map_or((None, path), |(qualifier, simple)| (Some(qualifier.to_owned()), simple));

        Some(Self {
            qualifier,
            simple: simple.to_owned(),
            arity,
        })
    }

    /// A generic arity as written after `` ` ``: a whole number from 1, with no leading 0.
    fn arity(text: &str) -> Option<u32> {
        if !text.is_empty() && !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit()) {
            text.parse().ok()
        } else {
            None
        }
    }
}

/// Why a rule cannot be used.
#[derive(Debug, PartialEq)]
pub struct Refusal {
    /// What is wrong with the rule.
    pub why: String,
    /// Whether the rule's kind is one this analyzer does not know, which a newer analyzer may.
    pub newer: bool,
}

impl Refusal {
    /// Where a person changes the rule: in the pack, or, for a kind the analyzer does not know, also by
    /// the update that brings a newer analyzer.
    pub const fn fix(&self) -> &'static str {
        if self.newer {
            "change it in the pack, or, if the kind is newer than this analyzer, update the analyzer's version \
             pinned in the pack"
        } else {
            "change it in the pack"
        }
    }
}

/// Reads one rule that the pack named states, from its object in the hand-off file.
pub fn read(pack: &str, rule: &Map<String, Value>) -> Result<Rule, Refusal> {
    let refused = |why: String| Refusal { why, newer: false };
    let kind = match required_text(rule, "kind").map_err(refused)? {
        "httpRoute" => route(rule).map(Kind::Route),
        "httpCall" => call(rule).map(Kind::Call),
        "dispatch" => dispatch(rule).map(Kind::Dispatch),
        "procedure" => procedure(rule).map(Kind::Procedure),
        other => {
            return Err(Refusal {
                why: format!(
                    "`{other}` is not a kind of rule this analyzer knows, which are {}",
                    listed(&KINDS)
                ),
                newer: true,
            });
        }
    }
    .map_err(refused)?;

    Ok(Rule {
        pack: pack.to_owned(),
        kind,
    })
}

/// A route rule's lists (yak-graph spec RULE-2).
fn route(rule: &Map<String, Value>) -> Result<Route, String> {
    only(rule, "httpRoute", &ROUTE_FIELDS)?;

    let route = Route {
        calls: entries(rule, "calls", mapped)?,
        attributes: entries(rule, "attributes", mapped)?,
        group_types: entries(rule, "groupTypes", group_type)?,
        group_attributes: entries(rule, "groupAttributes", argument)?,
        group_calls: entries(rule, "groupCalls", argument)?,
    };

    if route == Route::default() {
        Err(none_named("httpRoute", &ROUTE_FIELDS))
    } else {
        Ok(route)
    }
}

/// A call rule's lists (yak-graph spec RULE-3).
fn call(rule: &Map<String, Value>) -> Result<Call, String> {
    only(rule, "httpCall", &CALL_FIELDS)?;

    let call = Call {
        exports: entries(rule, "exports", valued)?,
        types: entries(rule, "types", valued)?,
        files: entries(rule, "files", globbed)?,
        calls: entries(rule, "calls", mapped)?,
    };

    if call == Call::default() {
        Err(none_named("httpCall", &CALL_FIELDS))
    } else {
        Ok(call)
    }
}

/// A dispatch rule's handler type, its message's position, and its sending and handling names
/// (yak-graph spec RULE-4).
fn dispatch(rule: &Map<String, Value>) -> Result<Dispatch, String> {
    only(rule, "dispatch", &DISPATCH_FIELDS)?;

    let handler = name_of(rule, "handler")?;
    let message = rule
        .get("message")
        .ok_or_else(|| "`message` is missing".to_owned())?
        .as_u64()
        .and_then(|position| u32::try_from(position).ok())
        .ok_or_else(|| {
            "`message` must be the position, from 0, of the message type among the handler type's type arguments"
                .to_owned()
        })?;

    if let Some(arity) = handler.arity.filter(|arity| message >= *arity) {
        return Err(format!(
            "`message` is {message}, and `{}` takes {arity} type arguments, counted from 0",
            handler.simple
        ));
    }

    let sends = texts(rule, "sends")?
        .into_iter()
        .map(|text| Name::parse(text).ok_or_else(|| not_a_name("sends", text)))
        .collect::<Result<Vec<_>, _>>()?;
    let methods = texts(rule, "handles")?
        .into_iter()
        .map(|text| {
            if is_identifier(text) {
                Ok(text.to_owned())
            } else {
                Err(not_an_identifier("handles", text))
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    if methods.is_empty() {
        return Err("`handles` must be a list of at least one method name".to_owned());
    }

    Ok(Dispatch {
        handler,
        message,
        sends,
        handles: methods,
    })
}

/// A procedure rule's lists (yak-graph spec RULE-5).
fn procedure(rule: &Map<String, Value>) -> Result<Procedure, String> {
    only(rule, "procedure", &PROCEDURE_FIELDS)?;

    let procedure = Procedure {
        calls: entries(rule, "calls", argument)?,
        members: entries(rule, "members", marked)?,
        constants: entries(rule, "constants", marker)?,
    };

    if procedure == Procedure::default() {
        Err(none_named("procedure", &PROCEDURE_FIELDS))
    } else {
        Ok(procedure)
    }
}

/// Refuses a field a rule of the kind does not have; `pack` and `kind` are every rule's.
fn only(rule: &Map<String, Value>, kind: &str, fields: &[&str]) -> Result<(), String> {
    match rule
        .keys()
        .find(|key| !matches!(key.as_str(), "pack" | "kind") && !fields.contains(&key.as_str()))
    {
        Some(other) => Err(format!("`{other}` is not a field of a rule of the kind `{kind}`")),
        None => Ok(()),
    }
}

/// Why a rule that names none of its kind's lists cannot be used.
fn none_named(kind: &str, fields: &[&str]) -> String {
    format!("a rule of the kind `{kind}` names at least one of {}", listed(fields))
}

/// Words, each in backticks, joined with commas and a last `and`.
fn listed(words: &[&str]) -> String {
    let quoted: Vec<String> = words.iter().map(|word| format!("`{word}`")).collect();

    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.concat(),
    }
}

/// The entries of a rule's list, each an object read by the function given; a list the rule does not
/// name is empty.
fn entries<T>(
    rule: &Map<String, Value>,
    field: &str,
    each: fn(&Map<String, Value>) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let Some(listed) = rule.get(field) else {
        return Ok(Vec::new());
    };
    let listed = listed.as_array().ok_or_else(|| format!("`{field}` must be a list"))?;

    listed
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let entry = entry
                .as_object()
                .ok_or_else(|| format!("`{field}[{index}]` must be an object"))?;

            each(entry).map_err(|problem| format!("in `{field}[{index}]`, {problem}"))
        })
        .collect()
}

/// A call or attribute whose argument is a template or a path.
fn mapped(entry: &Map<String, Value>) -> Result<Mapped, String> {
    only_in(entry, &["name", "method", "argument"])?;

    Ok(Mapped {
        name: name_of(entry, "name")?,
        method: method(entry)?,
        argument: position(entry)?,
    })
}

/// A call or attribute whose argument is a prefix or a procedure's name.
fn argument(entry: &Map<String, Value>) -> Result<Argument, String> {
    only_in(entry, &["name", "argument"])?;

    Ok(Argument {
        name: name_of(entry, "name")?,
        argument: position(entry)?,
    })
}

/// A type that supplies a prefix.
fn group_type(entry: &Map<String, Value>) -> Result<GroupType, String> {
    only_in(entry, &["implements", "member", "joins"])?;

    let implements = name_of(entry, "implements")?;
    let member = identifier(entry, "member")?;
    let joins = match required_text(entry, "joins")? {
        "namespace" => Joins::Namespace,
        "nested" => Joins::Nested,
        _ => return Err("`joins` must be `namespace` or `nested`".to_owned()),
    };

    Ok(GroupType {
        implements,
        member,
        joins,
    })
}

/// An export or a type whose string values are paths.
fn valued(entry: &Map<String, Value>) -> Result<Valued, String> {
    only_in(entry, &["name", "method"])?;

    Ok(Valued {
        name: name_of(entry, "name")?,
        method: method(entry)?,
    })
}

/// Files whose constants are paths.
fn globbed(entry: &Map<String, Value>) -> Result<Globbed, String> {
    only_in(entry, &["glob", "method"])?;

    let glob = required_text(entry, "glob")?;

    if let Some(problem) = glob_problem(glob) {
        return Err(format!("`glob`: {problem}"));
    }

    Ok(Globbed {
        glob: glob.to_owned(),
        method: method(entry)?,
    })
}

/// A member whose assigned value names a procedure.
fn marked(entry: &Map<String, Value>) -> Result<Marked, String> {
    only_in(entry, &["member", "marker"])?;

    Ok(Marked {
        member: identifier(entry, "member")?,
        marker: name_of(entry, "marker")?,
    })
}

/// A marker whose reference makes a method's constants procedure names.
fn marker(entry: &Map<String, Value>) -> Result<Name, String> {
    only_in(entry, &["marker"])?;

    name_of(entry, "marker")
}

/// Refuses a field an entry does not have.
fn only_in(entry: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    match entry.keys().find(|key| !fields.contains(&key.as_str())) {
        Some(other) => Err(format!("`{other}` is not a field of this entry")),
        None => Ok(()),
    }
}

/// The HTTP method an entry means: the one it names, in capitals, or every method.
fn method(entry: &Map<String, Value>) -> Result<Method, String> {
    let Some(written) = entry.get("method") else {
        return Ok(Method::Any);
    };

    written
        .as_str()
        .filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_uppercase()))
        .map(|text| Method::Named(text.to_owned()))
        .ok_or_else(|| "`method` must be an HTTP method in capitals, as `GET`".to_owned())
}

/// Which argument an entry means: a position from 0, or a name.
fn position(entry: &Map<String, Value>) -> Result<Position, String> {
    let written = entry
        .get("argument")
        .ok_or_else(|| "`argument` is missing".to_owned())?;

    written
        .as_u64()
        .and_then(|index| u32::try_from(index).ok())
        .map(Position::Index)
        .or_else(|| {
            written
                .as_str()
                .filter(|text| is_identifier(text))
                .map(|text| Position::Name(text.to_owned()))
        })
        .ok_or_else(|| "`argument` must be an argument's position, from 0, or its name".to_owned())
}

/// A field that must be text that is not empty.
fn required_text<'e>(entry: &'e Map<String, Value>, field: &str) -> Result<&'e str, String> {
    entry
        .get(field)
        .ok_or_else(|| format!("`{field}` is missing"))?
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("`{field}` must be text that is not empty"))
}

/// A field that must hold a name as a rule writes it.
fn name_of(entry: &Map<String, Value>, field: &str) -> Result<Name, String> {
    let text = required_text(entry, field)?;

    Name::parse(text).ok_or_else(|| not_a_name(field, text))
}

/// A field that must hold a simple name.
fn identifier(entry: &Map<String, Value>, field: &str) -> Result<String, String> {
    let text = required_text(entry, field)?;

    if is_identifier(text) {
        Ok(text.to_owned())
    } else {
        Err(not_an_identifier(field, text))
    }
}

/// A list of text a rule may leave out, which is then empty.
fn texts<'r>(rule: &'r Map<String, Value>, field: &str) -> Result<Vec<&'r str>, String> {
    let Some(listed) = rule.get(field) else {
        return Ok(Vec::new());
    };

    listed
        .as_array()
        .and_then(|listed| listed.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or_else(|| format!("`{field}` must be a list of text"))
}

/// Why text is not a name as a rule writes it.
fn not_a_name(field: &str, text: &str) -> String {
    format!(
        "`{field}` must be a name, with its namespace before it and `` `n `` after it where wanted, as \
         ``IHandler`2``, and `{text}` is not"
    )
}

/// Why text is not a simple name.
fn not_an_identifier(field: &str, text: &str) -> String {
    format!("`{field}` must be a name of letters, digits and `_`, and `{text}` is not")
}

/// Whether text is a simple name: ASCII letters, digits, `_` and `$`, not beginning with a digit.
fn is_identifier(text: &str) -> bool {
    let mut characters = text.chars();

    characters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_' || character == '$')
}
```

```rust path=src/hand_off/store.rs
//! Reads the hand-off file of format 2, which yak writes for a store: its projects, each with its
//! declarations and the link rules that apply to it, and the readers (yak-graph spec HO-1 to HO-4).
//!
//! The file is checked in format 1's order: that it can be read, its format version, the shape of each
//! field, and each stack's interface version; then each project's declarations and rules, which stop the
//! run naming who states them (yak-graph spec HO-3).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::rules::{self, Rule};
use super::{
    Fault, Format, Stack, absolute_path, folders, format_version, interface_version, loaded, stacks, truncated,
};
use crate::declarations;
use crate::files::{DECLARATION_ENDINGS, SCRIPT_ENDINGS};
use crate::stop::Stop;

/// The endings the built-in reader takes besides a script's and a type declaration's, which no reader
/// entry may name (yak-graph spec HO-2).
const PAGE_ENDINGS: [&str; 3] = [".vue", ".mdx", ".html"];

/// The words for what a reader's files supply, in the order the format lists them (yak-graph spec
/// LINK-6).
const SUPPLIES: [(&str, Supply); 4] = [
    ("route", Supply::Route),
    ("call", Supply::Call),
    ("procedure", Supply::Procedure),
    ("package", Supply::Package),
];

/// What the analyzer takes from a hand-off file of format 2.
#[derive(Debug, PartialEq)]
pub struct Store {
    /// The store's name, which answers print.
    pub name: String,
    /// The projects, in the file's order.
    pub projects: Vec<Project>,
    /// The reader programs, in the file's order.
    pub readers: Vec<Reader>,
}

/// One project of the store.
#[derive(Debug, PartialEq)]
pub struct Project {
    /// `<owner>/<repository>`, with `#<label>` after it for a labelled checkout.
    pub id: String,
    /// The folder to read.
    pub root: PathBuf,
    /// The folders yak's detection looked in, each relative to the root; the first is `.`.
    pub folders: Vec<String>,
    /// Whether yak's detection stopped at its limit.
    pub truncated: bool,
    /// The stacks that carry declarations, in the order yak applies them.
    pub stacks: Vec<Stack>,
    /// The link rules that apply to the project.
    pub rules: Vec<Rule>,
}

/// One reader program, or a language that has none on this machine.
#[derive(Debug, PartialEq)]
pub struct Reader {
    /// The reader's name.
    pub name: String,
    /// The reader's version.
    pub version: String,
    /// The extensions of the files it takes, in lower case.
    pub extensions: Vec<String>,
    /// The runtime it needs, as a person names it.
    pub runtime: String,
    /// The kinds of link end its files supply.
    pub supplies: Vec<Supply>,
    /// How it is started, or why it cannot be.
    pub start: Start,
}

/// A kind of link end a reader's files supply (yak-graph spec LINK-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// HTTP routes.
    Route,
    /// HTTP calls.
    Call,
    /// Procedure declarations.
    Procedure,
    /// Published packages.
    Package,
}

/// How a reader is started, or why it cannot be (yak-graph spec SKIP-2).
#[derive(Debug, PartialEq)]
pub enum Start {
    /// The program and arguments that start it, and the command a person runs to update it.
    Command {
        /// The program and its arguments.
        command: Vec<String>,
        /// The command that updates the reader.
        update: String,
    },
    /// Why it cannot be started, with the fix where there is one.
    Unavailable {
        /// Why it cannot be started.
        reason: String,
        /// What a person does about it.
        fix: Option<String>,
    },
}

/// A project's rules as written, not yet read: each rule's object, with the pack that states it.
type Written<'d> = Vec<(String, &'d Map<String, Value>)>;

/// A project as its shape was read, with its rules not yet read.
type Listed<'d> = (Project, Written<'d>);

/// Reads and checks the hand-off file of format 2 at the path given.
pub fn read(path: &Path) -> Result<Store, Stop> {
    checked(&loaded(path, "this store")?, &path.display().to_string())
}

/// Checks a parsed hand-off file of format 2, which every line names as `shown`.
fn checked(document: &Value, shown: &str) -> Result<Store, Stop> {
    let shape = |problem: String| {
        Stop::new(format!(
            "the hand-off file {shown} is not format 2: {problem}; yak writes this file, so write it again with \
             yak"
        ))
    };
    let fields = document
        .as_object()
        .ok_or_else(|| shape("the file must hold one object".to_owned()))?;

    format_version(fields, shown, Format::Store).map_err(|stopped| match stopped {
        Fault::Stop(stop) => stop,
        Fault::Shape(problem) => shape(problem),
    })?;

    // The fields are checked in the order the format lists them (yak-graph spec HO-2).
    let name = text(fields, "store").map_err(shape)?;
    let listed = projects(fields).map_err(shape)?;
    let readers = readers(fields).map_err(shape)?;

    distinct(&listed, &readers).map_err(shape)?;

    for (project, _) in &listed {
        for stack in &project.stacks {
            interface_version(stack, shown)?;
        }
    }

    let mut projects = Vec::with_capacity(listed.len());

    for (mut project, written) in listed {
        declarations::check(&project.stacks)?;

        for (index, (pack, rule)) in written.into_iter().enumerate() {
            let rule = rules::read(&pack, rule).map_err(|refusal| {
                Stop::new(format!(
                    "cannot use the rule `rules[{index}]` that the pack `{pack}` states for the project `{}` in \
                     {shown}: {}; {}",
                    project.id,
                    refusal.why,
                    refusal.fix()
                ))
            })?;

            project.rules.push(rule);
        }

        projects.push(project);
    }

    Ok(Store {
        name,
        projects,
        readers,
    })
}

/// The projects, each with an id, a root, the detection's folders, stacks and rules; a field the format
/// does not know is ignored, as at the top (design HAND-2).
fn projects(fields: &Map<String, Value>) -> Result<Vec<Listed<'_>>, String> {
    let listed = fields
        .get("projects")
        .ok_or_else(|| "`projects` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`projects` must be a list".to_owned())?;
    let mut projects = Vec::with_capacity(listed.len());

    for (index, project) in listed.iter().enumerate() {
        let within = |problem: String| format!("in `projects[{index}]`, {problem}");
        let project = project
            .as_object()
            .ok_or_else(|| format!("`projects[{index}]` must be an object"))?;
        let id = text(project, "id").map_err(within)?;

        if !is_id(&id) {
            return Err(within(format!(
                "`id` must be `<owner>/<repository>`, with `#<label>` after it for a labelled checkout, and \
                 `{id}` is not"
            )));
        }

        let root = absolute_path(project, "root").map_err(within)?;
        let folders = folders(project).map_err(within)?;
        let truncated = truncated(project).map_err(within)?;
        let stacks = stacks(project).map_err(within)?;
        let written = written_rules(project).map_err(within)?;

        projects.push((
            Project {
                id,
                root,
                folders,
                truncated,
                stacks,
                rules: Vec::new(),
            },
            written,
        ));
    }

    Ok(projects)
}

/// A project's rules, each an object naming the pack that states it; the rest of each is read once the
/// stacks are checked (yak-graph spec HO-3).
fn written_rules(project: &Map<String, Value>) -> Result<Written<'_>, String> {
    project
        .get("rules")
        .ok_or_else(|| "`rules` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`rules` must be a list".to_owned())?
        .iter()
        .enumerate()
        .map(|(index, rule)| {
            let rule = rule
                .as_object()
                .ok_or_else(|| format!("`rules[{index}]` must be an object"))?;
            let pack = text(rule, "pack").map_err(|problem| format!("in `rules[{index}]`, {problem}"))?;

            Ok((pack, rule))
        })
        .collect()
}

/// The readers, each with its name, version, extensions, the runtime it needs, what its files supply,
/// and how it is started or why it cannot be (yak-graph spec HO-2, SKIP-2). A field the format does not
/// know is ignored.
fn readers(fields: &Map<String, Value>) -> Result<Vec<Reader>, String> {
    let listed = fields
        .get("readers")
        .ok_or_else(|| "`readers` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`readers` must be a list".to_owned())?;
    let mut readers = Vec::with_capacity(listed.len());

    for (index, reader) in listed.iter().enumerate() {
        let within = |problem: String| format!("in `readers[{index}]`, {problem}");
        let reader = reader
            .as_object()
            .ok_or_else(|| format!("`readers[{index}]` must be an object"))?;

        readers.push(Reader {
            name: text(reader, "name").map_err(within)?,
            version: text(reader, "version").map_err(within)?,
            extensions: extensions(reader).map_err(within)?,
            runtime: text(reader, "runtime").map_err(within)?,
            supplies: supplies(reader).map_err(within)?,
            start: start(reader).map_err(within)?,
        });
    }

    Ok(readers)
}

/// A reader's extensions: at least one, each `.` and a name, kept in lower case, none twice.
fn extensions(reader: &Map<String, Value>) -> Result<Vec<String>, String> {
    let listed = reader
        .get("extensions")
        .ok_or_else(|| "`extensions` is missing".to_owned())?
        .as_array()
        .filter(|listed| !listed.is_empty())
        .ok_or_else(|| "`extensions` must be a list of at least one extension".to_owned())?;
    let mut extensions: Vec<String> = Vec::with_capacity(listed.len());

    for (index, extension) in listed.iter().enumerate() {
        let extension = extension
            .as_str()
            .filter(|extension| is_extension(extension))
            .map(str::to_lowercase)
            .ok_or_else(|| {
                format!("`extensions[{index}]` must be an extension: `.` and a name with no `/`, `\\` or space")
            })?;

        if extensions.contains(&extension) {
            return Err(format!("`extensions[{index}]` takes `{extension}` a second time"));
        }

        extensions.push(extension);
    }

    Ok(extensions)
}

/// Whether text is an extension: `.` and a name with no `/`, `\` or white space.
fn is_extension(text: &str) -> bool {
    text.len() > 1 && text.starts_with('.') && !text.contains(['/', '\\']) && !text.chars().any(char::is_whitespace)
}

/// What a reader's files supply, each word once.
fn supplies(reader: &Map<String, Value>) -> Result<Vec<Supply>, String> {
    let listed = reader
        .get("supplies")
        .ok_or_else(|| "`supplies` is missing".to_owned())?
        .as_array()
        .ok_or_else(|| "`supplies` must be a list".to_owned())?;
    let mut supplies = Vec::with_capacity(listed.len());

    for (index, word) in listed.iter().enumerate() {
        let word = word.as_str().unwrap_or_default();
        let supply = SUPPLIES
            .iter()
            .find(|(named, _)| *named == word)
            .map(|(_, supply)| *supply)
            .ok_or_else(|| format!("`supplies[{index}]` must be one of `route`, `call`, `procedure` and `package`"))?;

        if supplies.contains(&supply) {
            return Err(format!("`supplies[{index}]` names `{word}` a second time"));
        }

        supplies.push(supply);
    }

    Ok(supplies)
}

/// How a reader is started, with the command that updates it, or why it cannot be (yak-graph spec
/// SKIP-2).
fn start(reader: &Map<String, Value>) -> Result<Start, String> {
    match (reader.get("command"), reader.get("unavailable")) {
        (Some(command), None) => {
            let command = command
                .as_array()
                .filter(|words| !words.is_empty())
                .and_then(|words| {
                    words
                        .iter()
                        .map(|word| word.as_str().filter(|word| !word.is_empty()).map(str::to_owned))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| {
                    "`command` must be a list of at least one word, each text that is not empty".to_owned()
                })?;

            Ok(Start::Command {
                command,
                update: text(reader, "update")?,
            })
        }
        (None, Some(unavailable)) => {
            let unavailable = unavailable
                .as_object()
                .ok_or_else(|| "`unavailable` must be an object".to_owned())?;

            if let Some(other) = unavailable.keys().find(|key| !matches!(key.as_str(), "reason" | "fix")) {
                return Err(format!("`unavailable.{other}` is not a field of the format"));
            }

            let within = |problem: String| format!("in `unavailable`, {problem}");
            let reason = text(unavailable, "reason").map_err(within)?;
            let fix = unavailable
                .contains_key("fix")
                .then(|| text(unavailable, "fix"))
                .transpose()
                .map_err(within)?;

            Ok(Start::Unavailable { reason, fix })
        }
        _ => Err("a reader has a `command` or, when it cannot be started, `unavailable`, and not both".to_owned()),
    }
}

/// Refuses two projects with one id, a reader naming an extension the built-in reader takes, and two
/// readers taking one extension (yak-graph spec HO-2, HO-3).
fn distinct(projects: &[Listed<'_>], readers: &[Reader]) -> Result<(), String> {
    let mut ids = BTreeSet::new();

    if let Some((project, _)) = projects.iter().find(|(project, _)| !ids.insert(project.id.as_str())) {
        return Err(format!("two projects have the id `{}`", project.id));
    }

    let mut taken: BTreeMap<&str, &str> = BTreeMap::new();

    for reader in readers {
        for extension in &reader.extensions {
            let built_in = SCRIPT_ENDINGS
                .iter()
                .chain(&DECLARATION_ENDINGS)
                .chain(&PAGE_ENDINGS)
                .any(|ending| *ending == extension.as_str());

            if built_in {
                return Err(format!(
                    "the reader `{}` names `{extension}`, which the analyzer's own reader takes",
                    reader.name
                ));
            }

            if let Some(other) = taken.insert(extension, &reader.name) {
                return Err(format!(
                    "the readers `{other}` and `{}` both take `{extension}`",
                    reader.name
                ));
            }
        }
    }

    Ok(())
}

/// A field that must be text that is not empty.
fn text(fields: &Map<String, Value>, name: &str) -> Result<String, String> {
    fields
        .get(name)
        .ok_or_else(|| format!("`{name}` is missing"))?
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| format!("`{name}` must be text that is not empty"))
}

/// Whether text is a project's id: `<owner>/<repository>`, with `#<label>` after it for a labelled
/// checkout, no part empty or holding `/`, `#` or white space (yak-graph spec HO-2).
fn is_id(id: &str) -> bool {
    let plain = |part: &str| !part.is_empty() && !part.contains(['/', '#']) && !part.chars().any(char::is_whitespace);
    let (repository, label) = id
        .split_once('#')
        .map_or((id, None), |(repository, label)| (repository, Some(label)));

    repository
        .split_once('/')
        .is_some_and(|(owner, name)| plain(owner) && plain(name))
        && label.is_none_or(plain)
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --test hand-off --bins
```

Expected: every test passes, the new unit tests in `hand_off::store::tests` and
`hand_off::rules::tests` among them.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add src/hand_off.rs src/hand_off src/files.rs src/declarations.rs tests/hand-off.test.rs tests/hand-off
git commit -m "feat(hand-off): read and check a store's hand-off file"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem; the four gates pass; the commit is made on `feat/yak-graph`.

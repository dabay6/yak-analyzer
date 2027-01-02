//! A store's hand-off file, format 2: what is read from one the analyzer can use, each fault that stops
//! the run, and that the format's schema agrees with the analyzer (yak-graph spec HO-1 to HO-4).

use std::env;
use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value, json};

use super::{Project, Reader, Start, Store, Supply, checked, names_file, read};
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
                "fileNames": ["pyproject.toml", "Requirements*.txt"],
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
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }],
            "lends": true,
            "needsPrefix": true,
            "tokens": [{ "text": "[controller]", "from": "type", "trim": ["Controller"] }],
            "rootMarkers": ["/", "~/"]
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
                            method_argument: None,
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
                file_names: Vec::new(),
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
                // A file name is kept in lower case too.
                file_names: words(&["pyproject.toml", "requirements*.txt"]),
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
            "yak-analyzer: the hand-off file {SHOWN} is format 3, newer than any this analyzer reads (1, 2); update \
             the analyzer's version pinned in the pack"
        )
    );
    assert_eq!(
        refused(&older),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 0, older than any this analyzer reads (1, 2); update yak"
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
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
             checkout, and `acme` is not",
        ),
        (
            |handed| handed["projects"][0]["id"] = json!("acme/api#"),
            "in `projects[0]`, `id` must be `<owner>/<repository>`, with `#<label>` after it for a labeled \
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
        (
            // Two entries are two readers, though they share a name.
            |handed| {
                handed["readers"][0]["name"] = json!("python");
                handed["readers"][0]["fileNames"] = json!(["requirements.txt"]);
            },
            "the readers `python` and `python` name the file names `requirements.txt` and `requirements*.txt`, \
             which can name one file",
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
fn keeps_one_readers_file_names_that_can_name_one_file() {
    let mut handed = document();

    // Only the names of two different readers are compared (yak-graph Python spec HOX-2).
    handed["readers"][1]["fileNames"] = json!(["requirements*.txt", "requirements-dev.txt"]);

    let store = checked(&handed, SHOWN).expect("the file can be used");

    assert_eq!(
        store.readers[1].file_names,
        words(&["requirements*.txt", "requirements-dev.txt"])
    );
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
             `httpRoute`, `httpCall`, `dispatch` and `procedure`; change it in the pack, or, if the kind or a \
             field of it is newer than this analyzer, update the analyzer's version pinned in the pack"
        )
    );
}

#[test]
fn the_schema_takes_any_value_of_a_projects_and_the_declarations_check_names_the_key() {
    let mut handed = document();

    handed["projects"][0]["stacks"][0]["project"] = json!({ "commandFiles": [{ "file": "ci.yml" }] });

    let stop = checked(&handed, SHOWN).expect_err("only a pack may state the key");

    assert!(accepted(&handed));
    assert_eq!(
        stop.text(),
        "cannot use the declaration `commandFiles` that the project states for the stack `csharp`: only a pack \
         may state this key; change it in the project's own declarations"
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

    let wrong: [(&str, Change); 14] = [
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
        ("a file name with two stars", |handed| {
            handed["readers"][0]["fileNames"] = json!(["*-*.txt"]);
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
        let mut handed = document();

        change(&mut handed);

        assert!(!accepted(&handed), "{name}");
        assert!(checked(&handed, SHOWN).is_err(), "{name}");
    }
}

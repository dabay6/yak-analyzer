//! The reader protocol's messages, as the analyzer writes them and reads them, each checked against the
//! protocol's schema (yak-graph spec PROTO-2 to PROTO-6).

use std::path::Path;

use serde_json::{Value as Json, json};

use super::{Hello, Message, hello, message, read, shutdown};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, File, Given, Helper, Note, Piece, Published, Receiver, Reference,
    Relation, Site, StringUse, SymbolKind, Target, Unparsed, Value,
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
        subpath: None,
        module: None,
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
            value: Value::Constant("items".to_owned()),
            site: Site::Attribute {
                name: named("Route"),
                position: Position::Index(0),
                on: Some(3),
            },
            line: 2,
            passed: None,
            helper: None,
            decorator: false,
        },
        StringUse {
            within: Some("Api.Items.Get".to_owned()),
            value: Value::Unknown,
            site: Site::Assigned("CommandText".to_owned()),
            line: 7,
            passed: None,
            helper: None,
            decorator: false,
        },
        StringUse {
            within: Some("Api.Items".to_owned()),
            value: Value::Constant("x".to_owned()),
            site: Site::Declared("Name".to_owned()),
            line: 8,
            passed: None,
            helper: None,
            decorator: false,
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
        r#"{"within":"Api.Items","value":"items","site":{"attribute":{"name":{"name":"Route"},"position":0,"on":3}},"line":2},"#,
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
                candidates: Vec::new(),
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
        r#"{"type":"hello","protocols":[1],"name":"csharp","version":"1.0.0","extensions":[".cs"],"fileNames":["pyproject.toml"]}"#,
        r#"{"type":"unparsed","path":"src/Broken.cs","reason":"line 3: ; expected"}"#,
        r#"{"type":"published","ecosystem":"nuget","name":"Acme.Api","version":"2.1.0","file":"Api.csproj","line":4}"#,
        r#"{"type":"dependency","ecosystem":"npm","name":"left-pad","range":null,"file":"package.json","line":9}"#,
        r#"{"type":"note","path":"Api.csproj","text":"not followed: a condition"}"#,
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
                file_names: vec!["pyproject.toml".to_owned()],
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
                entries: Vec::new(),
                modules: Vec::new(),
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
                name: "left-pad".to_owned(),
                range: None,
                file: "package.json".to_owned(),
                line: 9,
            })),
            Ok(Message::Note(Note {
                path: "Api.csproj".to_owned(),
                text: "not followed: a condition".to_owned(),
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
                "in a `file` message, in `declarations[0]`, `kind` must be `type`, `member`, `procedure`, `object`, \
                 `export`, `module` or `function`"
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

#[test]
fn reads_the_call_a_helper_call_is_passed_to_and_the_helper_call_on_its_result() {
    let line = concat!(
        r#"{"type":"file","path":"src/items.ts","declarations":[],"references":[],"#,
        r#""strings":[{"within":"load","value":"items/{0}","#,
        r#""site":{"argument":{"call":{"name":"formatPath"},"position":0,"#,
        r#""passed":{"call":{"name":"client.get"},"position":0}}},"line":2},"#,
        r#"{"within":"load","value":null,"site":{"argument":{"call":{"name":"client.get"},"position":0}},"#,
        r#""helper":{"call":{"name":"formatPath"},"strings":[0,"values"]},"line":2}],"relations":[]}"#
    );
    let site = |call: &str| Argument {
        call: named(call),
        position: Position::Index(0),
        receiver: None,
    };

    assert!(valid(line));
    assert_eq!(
        message(line),
        Ok(Message::File(File {
            path: "src/items.ts".to_owned(),
            declarations: Vec::new(),
            references: Vec::new(),
            strings: vec![
                StringUse {
                    within: Some("load".to_owned()),
                    value: Value::Constant("items/{0}".to_owned()),
                    site: Site::Argument(site("formatPath")),
                    line: 2,
                    passed: Some(site("client.get")),
                    helper: None,
                    decorator: false,
                },
                StringUse {
                    within: Some("load".to_owned()),
                    value: Value::Unknown,
                    site: Site::Argument(site("client.get")),
                    line: 2,
                    passed: None,
                    helper: Some(Helper {
                        call: named("formatPath"),
                        receiver: None,
                        strings: vec![Position::Index(0), Position::Name("values".to_owned())],
                    }),
                    decorator: false,
                },
            ],
            relations: Vec::new(),
        }))
    );
}

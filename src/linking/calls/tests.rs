//! The call ends each source of request paths makes (yak-graph spec RULE-3, FACT-2, TEST-3).

use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{Argument, Facts, File, Helper, Receiver, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position};
use crate::linking::paths::form;
use crate::linking::sample::{
    argument, constant, declared, export, file, place, project, rule, string, template, top_type, unresolved,
};
use crate::linking::{End, EndKind, Index};

/// The call ends the rule written makes of the facts of the project `acme/web`.
fn read(facts: &Facts, written: &Json) -> Vec<End> {
    let Kind::Call(call) = rule(written).kind else {
        panic!("the rule is a call rule");
    };
    let project = project("acme/web", &[], facts);

    ends(&Index::new(&project), &call)
}

/// A call end of `acme/web`, with its path as written, or none.
fn call(file: &str, symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    End {
        place: place("acme/web", file, Some(symbol), line),
        kind: EndKind::Call {
            method,
            path: path.and_then(|written| form(&constant(written))),
            same_origin: false,
        },
    }
}

/// A value of the symbol it is in, by its name.
fn value(within: &str, name: &str, value: Value, line: u32) -> StringUse {
    string(within, value, Site::Declared(name.to_owned()), line)
}

#[test]
fn takes_the_string_values_of_an_exports_object_with_any_method_and_none_with_no_form() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![export("Uri", 1), export("Labels", 9)],
            strings: vec![
                value("Uri", "items.byId", constant("items/{0}"), 3),
                value("Uri", "items.list", constant("/items"), 4),
                value("Uri", "items.found", Value::Unknown, 5),
                value("Uri", "items.any", template(&[None]), 6),
                value("Uri", "items.near", template(&[Some("items"), None]), 7),
                value("Uri", "items.one", template(&[Some("items/"), None]), 8),
                value("Labels", "save", constant("Save"), 10),
            ],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(&facts, &json!({ "kind": "httpCall", "exports": [{ "name": "Uri" }] })),
        vec![
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("items/{0}")),
            call("src/api/uri.ts", "Uri", 4, Method::Any, Some("items")),
            call("src/api/uri.ts", "Uri", 8, Method::Any, Some("items/{id}")),
        ]
    );
}

#[test]
fn takes_the_string_values_of_a_types_members_with_the_rules_method() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Client", "Routes", 3),
                    declared(SymbolKind::Member, "Acme.Client.Routes", "Items", 5),
                ],
                strings: vec![value("Acme.Client.Routes.Items", "Items", constant("api/items"), 5)],
                ..file("Client/Routes.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Client", "Labels", 3),
                    declared(SymbolKind::Member, "Acme.Client.Labels", "Items", 5),
                ],
                strings: vec![value("Acme.Client.Labels.Items", "Items", constant("Items"), 5)],
                ..file("Client/Labels.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "types": [{ "name": "Routes", "method": "GET" }] })
        ),
        vec![call(
            "Client/Routes.cs",
            "Acme.Client.Routes.Items",
            5,
            Method::Named("GET".to_owned()),
            Some("api/items")
        )]
    );
}

#[test]
fn takes_the_constants_of_the_files_a_glob_matches() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![export("ORDERS", 1)],
                strings: vec![value("ORDERS", "ORDERS", constant("/orders"), 1)],
                ..file("src/routes/orders.ts")
            },
            File {
                declarations: vec![export("TITLE", 1)],
                strings: vec![value("TITLE", "TITLE", constant("Orders"), 1)],
                ..file("src/labels.ts")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "files": [{ "glob": "src/routes/*.ts", "method": "POST" }] })
        ),
        vec![call(
            "src/routes/orders.ts",
            "ORDERS",
            1,
            Method::Named("POST".to_owned()),
            Some("orders")
        )]
    );
}

#[test]
fn takes_a_calls_argument_and_marks_one_that_is_not_a_constant_unknown() {
    let get = || argument(unresolved("get", &[]), 0);
    let facts = Facts {
        files: vec![File {
            strings: vec![
                string("loadItem", constant("/items"), get(), 4),
                string("loadItem", template(&[Some("items/"), None]), get(), 5),
                string("loadItem", Value::Unknown, get(), 6),
                string("loadItem", template(&[None]), get(), 7),
                string("loadItem", constant("json"), argument(unresolved("get", &[]), 1), 8),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let get = || Method::Named("GET".to_owned());

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "get", "method": "GET", "argument": 0 }] })
        ),
        vec![
            call("src/client.ts", "loadItem", 4, get(), Some("items")),
            call("src/client.ts", "loadItem", 5, get(), Some("items/{id}")),
            call("src/client.ts", "loadItem", 6, get(), None),
            call("src/client.ts", "loadItem", 7, get(), None),
        ]
    );
}

#[test]
fn takes_the_string_values_of_every_member_under_an_export_and_of_no_other_object() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                export("Uri", 1),
                declared(SymbolKind::Member, "Uri", "billing", 2),
                declared(SymbolKind::Member, "Uri.billing", "run", 2),
                export("Labels", 4),
                declared(SymbolKind::Member, "Labels", "save", 5),
            ],
            strings: vec![
                value("Uri.billing.run", "billing.run", constant("billing/run/report"), 2),
                value("Uri", "count", constant("/count"), 3),
                value("Labels.save", "save", constant("Save"), 5),
            ],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };

    // The member's string is the export's at any depth; another export's member is not (yak-graph spec
    // RULE-3a).
    assert_eq!(
        read(&facts, &json!({ "kind": "httpCall", "exports": [{ "name": "Uri" }] })),
        vec![
            call(
                "src/api/uri.ts",
                "Uri.billing.run",
                2,
                Method::Any,
                Some("billing/run/report")
            ),
            call("src/api/uri.ts", "Uri", 3, Method::Any, Some("/count")),
        ]
    );
}

#[test]
fn takes_a_formats_argument_as_the_path_of_the_call_the_helper_call_is_passed_to() {
    let get = || Argument {
        call: unresolved("client.get", &[]),
        position: Position::Index(0),
        receiver: None,
    };
    let helper = |name: &str, strings: &[u32]| {
        Some(Helper {
            call: unresolved(name, &[]),
            receiver: None,
            strings: strings.iter().map(|at| Position::Index(*at)).collect(),
        })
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
        files: vec![File {
            strings: vec![
                // A helper the rule names, given a constant: the constant is the call's path.
                result(2, helper("formatPath", &[0, 1])),
                given(constant("items/{0}"), "formatPath", 0, 2, get()),
                given(Value::Unknown, "formatPath", 1, 2, get()),
                // Given a value known only at run time: one call end of no value.
                result(3, helper("formatPath", &[0])),
                given(Value::Unknown, "formatPath", 0, 3, get()),
                // A helper the rule does not name: its result stays a call end of no value.
                result(4, helper("encode", &[0])),
                given(constant("items"), "encode", 0, 4, get()),
                // A helper with no string at the format's position: its result stays.
                result(5, helper("formatPath", &[])),
                // A helper call passed to a call the rule does not name makes no end.
                given(
                    constant("other"),
                    "formatPath",
                    0,
                    6,
                    Argument {
                        call: unresolved("log", &[]),
                        ..get()
                    },
                ),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let rule = |formats: Json| {
        json!({
            "kind": "httpCall",
            "calls": [{ "name": "client.get", "method": "GET", "argument": 0 }],
            "formats": formats
        })
    };
    let at = |line: u32, path: Option<&str>| call("src/client.ts", "load", line, Method::Named("GET".to_owned()), path);
    let unchanged = vec![at(2, None), at(3, None), at(4, None), at(5, None)];

    assert_eq!(
        read(&facts, &rule(json!([{ "name": "formatPath", "argument": 0 }]))),
        vec![at(2, Some("items/{0}")), at(3, None), at(4, None), at(5, None)]
    );
    // With no formats, and with a format given by name, which no argument here is given by, each helper
    // call's result is a call end of no value, and no helper's argument makes one.
    assert_eq!(read(&facts, &rule(json!([]))), unchanged);
    assert_eq!(
        read(&facts, &rule(json!([{ "name": "formatPath", "argument": "template" }]))),
        unchanged
    );
}

#[test]
fn a_call_named_with_a_namespace_matches_a_chained_call_and_a_bare_name_any_call_of_it() {
    let post = |name: &str, receiver: Option<Box<Receiver>>| {
        Site::Argument(Argument {
            call: unresolved(name, &[]),
            position: Position::Index(0),
            receiver,
        })
    };
    let extend = Some(Box::new(Receiver {
        call: unresolved("client.extend", &[]),
        strings: Vec::new(),
        outer: None,
        bound: None,
    }));
    let facts = Facts {
        files: vec![File {
            strings: vec![
                string("upload", constant("/files"), post("post", extend), 2),
                string("mock", constant("/files"), post("http.post", None), 3),
            ],
            ..file("src/files.ts")
        }],
        ..Facts::default()
    };
    let posted = || Method::Named("POST".to_owned());

    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "client.extend.post", "method": "POST", "argument": 0 }] })
        ),
        vec![call("src/files.ts", "upload", 2, posted(), Some("files"))]
    );
    assert_eq!(
        read(
            &facts,
            &json!({ "kind": "httpCall", "calls": [{ "name": "post", "method": "POST", "argument": 0 }] })
        ),
        vec![
            call("src/files.ts", "upload", 2, posted(), Some("files")),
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

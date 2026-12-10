//! Each kind of link rule as a store's hand-off file writes it, and the reasons a rule is refused
//! (yak-graph spec RULE-1 to RULE-5, HO-3).

use serde_json::{Value, json};

use super::{
    Argument, Call, Dispatch, Globbed, GroupType, Joins, Kind, Mapped, Marked, Method, Name, Position, Procedure,
    Refusal, Registration, Route, Rule, Source, Token, Valued, read,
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
            ..Route::default()
        })))
    );
}

#[test]
fn reads_how_a_route_rule_composes_its_attribute_routes() {
    let rule = of(&json!({
        "kind": "httpRoute",
        "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
        "lends": true,
        "needsPrefix": true,
        "tokens": [
            { "text": "[controller]", "from": "type", "trim": ["Controller"] },
            { "text": "[action]", "from": "handler" }
        ],
        "rootMarkers": ["/", "~/"]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Route(Route {
            attributes: vec![Mapped {
                name: simple("HttpGet"),
                method: get(),
                argument: Position::Index(0),
                method_argument: None,
            }],
            lends: true,
            needs_prefix: true,
            tokens: vec![
                Token {
                    text: "[controller]".to_owned(),
                    from: Source::Type,
                    trim: vec!["Controller".to_owned()],
                },
                Token {
                    text: "[action]".to_owned(),
                    from: Source::Handler,
                    trim: Vec::new(),
                },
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
                method_argument: None,
            }],
            formats: Vec::new(),
            same_origin: false,
        })))
    );
}

#[test]
fn reads_a_call_rule_with_the_helper_calls_that_build_a_path() {
    let rule = of(&json!({
        "kind": "httpCall",
        "calls": [{ "name": "client.get", "method": "GET", "argument": 0 }],
        "formats": [
            { "name": "formatPath", "argument": 0 },
            { "name": "Paths.Format", "argument": "template" }
        ]
    }));

    assert_eq!(
        rule,
        Ok(generic(Kind::Call(Call {
            calls: vec![Mapped {
                name: name(Some("client"), "get", None),
                method: get(),
                argument: Position::Index(0),
                method_argument: None,
            }],
            formats: vec![
                Argument {
                    name: simple("formatPath"),
                    argument: Position::Index(0),
                },
                Argument {
                    name: name(Some("Paths"), "Format", None),
                    argument: Position::Name("template".to_owned()),
                },
            ],
            same_origin: false,
            ..Call::default()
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
fn reads_a_position_written_as_a_whole_number_with_a_fraction_of_zero() {
    let call = of(&json!({ "kind": "httpCall", "calls": [{ "name": "fetch", "argument": 1.0 }] }));
    let dispatch = of(&json!({ "kind": "dispatch", "handler": "IHandler`2", "message": 1.0, "handles": ["Handle"] }));

    assert_eq!(
        call,
        Ok(generic(Kind::Call(Call {
            exports: Vec::new(),
            types: Vec::new(),
            files: Vec::new(),
            calls: vec![Mapped {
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
        dispatch,
        Ok(generic(Kind::Dispatch(Dispatch {
            handler: name(None, "IHandler", Some(2)),
            message: 1,
            sends: Vec::new(),
            handles: vec!["Handle".to_owned()],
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
        "change it in the pack, or, if the kind or a field of it is newer than this analyzer, update the \
         analyzer's version pinned in the pack"
    );
}

#[test]
fn refuses_a_field_it_does_not_know_as_one_a_newer_analyzer_may() {
    let refusal = of(&json!({ "kind": "httpRoute", "path": "items", "calls": [{ "name": "MapGet", "argument": 0 }] }))
        .expect_err("the field is not known");

    assert_eq!(
        refusal,
        Refusal {
            why: "`path` is not a field of a rule of the kind `httpRoute`".to_owned(),
            newer: true,
        }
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
            json!({ "kind": "httpRoute", "lends": true }),
            "a rule of the kind `httpRoute` names at least one of `calls`, `attributes`, `groupTypes`, \
             `groupAttributes` and `groupCalls`",
        ),
        (
            json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "argument": 0 }], "lends": "yes" }),
            "`lends` must be `true` or `false`",
        ),
        (
            json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "argument": 0 }], "rootMarkers": [""] }),
            "`rootMarkers` must be a list of text that is not empty",
        ),
        (
            json!({
                "kind": "httpRoute",
                "attributes": [{ "name": "HttpGet", "argument": 0 }],
                "tokens": [{ "text": "[controller]", "from": "base" }]
            }),
            "in `tokens[0]`, `from` must be `type` or `handler`",
        ),
        (
            json!({
                "kind": "httpRoute",
                "attributes": [{ "name": "HttpGet", "argument": 0 }],
                "tokens": [{ "text": "[action]", "from": "handler", "trim": [""] }]
            }),
            "in `tokens[0]`, `trim` must be a list of text that is not empty",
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
        (
            json!({ "kind": "httpCall", "files": [{ "glob": "../api/**" }] }),
            "in `files[0]`, `glob`: the glob `../api/**` is absolute or steps out of its folder with `..`",
        ),
        (
            json!({ "kind": "httpCall", "formats": [{ "name": "formatPath", "argument": 0 }] }),
            "a rule of the kind `httpCall` names at least one of `exports`, `types`, `files` and `calls`",
        ),
        (
            json!({ "kind": "httpCall", "calls": [{ "name": "get", "argument": 0 }], "formats": [{ "argument": 0 }] }),
            "in `formats[0]`, `name` is missing",
        ),
        (
            json!({
                "kind": "httpCall",
                "calls": [{ "name": "get", "argument": 0 }],
                "formats": [{ "name": "formatPath", "argument": -1 }]
            }),
            "in `formats[0]`, `argument` must be an argument's position, from 0, or its name",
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
            "in `members[0]`, `member` must be a name of ASCII letters, digits, `_` and `$`, not beginning with a digit, and `Command Text` is not",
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

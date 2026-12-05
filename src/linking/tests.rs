//! The links the core makes between ends, and what it says of an end that matched nothing (yak-graph
//! spec LINK-2, LINK-3, LINK-5, LINK-6, RULE-7, TEST-3).

use serde_json::json;

use super::paths::{Path, form};
use super::procedures::ObjectName;
use super::sample::{
    argument, constant, declared, file, place, procedure, project, rule, string, top_type, unresolved,
};
use super::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, Unmatched, link};
use crate::facts::{Facts, File, SymbolKind, Value};
use crate::hand_off::rules::{Method, Rule};
use crate::hand_off::store::Supply;

/// The rule of an API that maps GET and DELETE routes.
fn api_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "httpRoute",
        "calls": [
            { "name": "MapGet", "method": "GET", "argument": 0 },
            { "name": "MapDelete", "method": "DELETE", "argument": 0 }
        ]
    }))]
}

/// The rule of a front end that sends a request with any method, or a POST.
fn web_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "httpCall",
        "calls": [{ "name": "request", "argument": 0 }, { "name": "post", "method": "POST", "argument": 0 }]
    }))]
}

/// An API whose one endpoint maps each route given: the call that maps it, its template and its line.
fn api(routes: &[(&str, &str, u32)]) -> Facts {
    Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Endpoints", 3),
                declared(SymbolKind::Member, "Acme.Api.Endpoints", "Map", 5),
            ],
            strings: routes
                .iter()
                .map(|(call, template, line)| {
                    string(
                        "Acme.Api.Endpoints.Map",
                        constant(template),
                        argument(unresolved(call, &[]), 0),
                        *line,
                    )
                })
                .collect(),
            ..file("Endpoints.cs")
        }],
        ..Facts::default()
    }
}

/// A front end whose `client` export sends each request given: the call, its path and its line.
fn web(calls: Vec<(&str, Value, u32)>) -> Facts {
    Facts {
        files: vec![File {
            strings: calls
                .into_iter()
                .map(|(call, path, line)| string("client", path, argument(unresolved(call, &[]), 0), line))
                .collect(),
            ..file("src/client.ts")
        }],
        ..Facts::default()
    }
}

/// The place of a route an API maps.
fn route_at(project: &str, line: u32) -> Place {
    place(project, "Endpoints.cs", Some("Acme.Api.Endpoints.Map"), line)
}

/// The place of a request the front end sends.
fn call_at(line: u32) -> Place {
    place("acme/web", "src/client.ts", Some("client"), line)
}

/// A path in the form it is compared in.
fn path(written: &str) -> Option<Path> {
    form(&constant(written))
}

/// The method of the name given.
fn method(name: &str) -> Method {
    Method::Named(name.to_owned())
}

/// A link of the kind given, exact.
fn exact(from: Place, to: Place, kind: LinkKind) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Exact,
    }
}

/// A link of the kind given, ambiguous among the other places given.
fn ambiguous(from: Place, to: Place, kind: LinkKind, others: Vec<Place>) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Ambiguous { others },
    }
}

#[test]
fn links_a_call_to_every_route_of_its_path_in_one_project_exactly() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6), ("MapDelete", "/items/{id:int}", 7)]);
    let web = web(vec![("request", constant("https://api.example.com/Items/{0}"), 3)]);

    // The projects are given out of the order of their ids, which is the order they are taken in.
    let graph = link(&[
        project("acme/web", &web_rules, &web),
        project("acme/api", &api_rules, &api),
    ]);

    assert_eq!(
        graph,
        Graph {
            ends: vec![
                End {
                    place: route_at("acme/api", 6),
                    kind: EndKind::Route {
                        method: method("GET"),
                        path: path("items/{id}"),
                    },
                },
                End {
                    place: route_at("acme/api", 7),
                    kind: EndKind::Route {
                        method: method("DELETE"),
                        path: path("items/{id}"),
                    },
                },
                End {
                    place: call_at(3),
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("items/{id}"),
                    },
                },
            ],
            links: vec![
                exact(call_at(3), route_at("acme/api", 6), LinkKind::Http),
                exact(call_at(3), route_at("acme/api", 7), LinkKind::Http),
            ],
            unmatched: Vec::new(),
        }
    );
}

#[test]
fn marks_a_call_ambiguous_when_its_route_is_in_two_projects() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let (first, next) = (api(&[("MapGet", "items/{id}", 6)]), api(&[("MapGet", "items/{id}", 6)]));
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        project("acme/api", &api_rules, &first),
        project("acme/api-next", &api_rules, &next),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(
                call_at(3),
                route_at("acme/api", 6),
                LinkKind::Http,
                vec![route_at("acme/api-next", 6)]
            ),
            ambiguous(
                call_at(3),
                route_at("acme/api-next", 6),
                LinkKind::Http,
                vec![route_at("acme/api", 6)]
            ),
        ]
    );
}

#[test]
fn marks_a_call_ambiguous_when_one_project_maps_its_method_and_path_twice() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6), ("MapGet", "/Items/{itemId}", 9)]);
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        project("acme/api", &api_rules, &api),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(
                call_at(3),
                route_at("acme/api", 6),
                LinkKind::Http,
                vec![route_at("acme/api", 9)]
            ),
            ambiguous(
                call_at(3),
                route_at("acme/api", 9),
                LinkKind::Http,
                vec![route_at("acme/api", 6)]
            ),
        ]
    );
}

#[test]
fn lists_a_call_that_matched_nothing_apart_and_links_none_made_at_run_time() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[("MapGet", "items/{id}", 6)]);
    let web = web(vec![
        ("post", constant("items/{0}"), 3),
        ("request", Value::Unknown, 4),
        ("request", constant("orders"), 5),
    ]);
    let graph = link(&[
        project("acme/api", &api_rules, &api),
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(graph.links, Vec::new());
    assert!(graph.ends.contains(&End {
        place: call_at(4),
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    }));
    assert_eq!(
        graph.unmatched,
        vec![
            Unmatched {
                end: End {
                    place: call_at(3),
                    kind: EndKind::Call {
                        method: method("POST"),
                        path: path("items/{id}"),
                    },
                },
                unknown: Vec::new(),
            },
            Unmatched {
                end: End {
                    place: call_at(5),
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: path("orders"),
                    },
                },
                unknown: Vec::new(),
            },
        ]
    );
}

#[test]
fn marks_a_call_that_matched_nothing_unknown_when_a_project_whose_routes_went_unread_could_hold_it() {
    let (api_rules, web_rules) = (api_rules(), web_rules());
    let api = api(&[]);
    let data = Facts::default();
    let web = web(vec![("request", constant("items/{0}"), 3)]);
    let graph = link(&[
        Project {
            id: "acme/api",
            rules: &api_rules,
            facts: &api,
            unread: &[Supply::Route, Supply::Package],
        },
        Project {
            id: "acme/data",
            rules: &[],
            facts: &data,
            unread: &[Supply::Procedure],
        },
        project("acme/web", &web_rules, &web),
    ]);

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: call_at(3),
                kind: EndKind::Call {
                    method: Method::Any,
                    path: path("items/{id}"),
                },
            },
            unknown: vec!["acme/api".to_owned()],
        }]
    );
}

#[test]
fn applies_a_rule_only_to_the_projects_it_is_listed_under() {
    let api_rules = api_rules();
    let (listed, other) = (api(&[("MapGet", "items/{id}", 6)]), api(&[("MapGet", "items/{id}", 6)]));
    let graph = link(&[
        project("acme/api", &api_rules, &listed),
        project("acme/other", &[], &other),
    ]);

    assert_eq!(
        graph.ends,
        vec![End {
            place: route_at("acme/api", 6),
            kind: EndKind::Route {
                method: method("GET"),
                path: path("items/{id}"),
            },
        }]
    );
}

/// The rule of a data layer that runs a procedure by the name passed to `ExecuteProcedure`.
fn data_rules() -> Vec<Rule> {
    vec![rule(&json!({
        "kind": "procedure",
        "calls": [{ "name": "ExecuteProcedure", "argument": 0 }]
    }))]
}

/// A data layer whose repository runs each procedure given: its name and its line.
fn data(calls: &[(&str, u32)]) -> Facts {
    Facts {
        files: vec![File {
            strings: calls
                .iter()
                .map(|(name, line)| {
                    string(
                        "Acme.Data.ItemRepository.Get",
                        constant(name),
                        argument(unresolved("ExecuteProcedure", &[]), 0),
                        *line,
                    )
                })
                .collect(),
            ..file("Data/ItemRepository.cs")
        }],
        ..Facts::default()
    }
}

/// A database project of the scripts given: each script's path, and the schema and name of the
/// procedure it creates or alters.
fn database(scripts: &[(&str, &str, &str)]) -> Facts {
    Facts {
        files: scripts
            .iter()
            .map(|(path, schema, name)| File {
                declarations: vec![procedure(schema, name)],
                ..file(path)
            })
            .collect(),
        ..Facts::default()
    }
}

/// The place of a procedure call the data layer makes.
fn run_at(line: u32) -> Place {
    place(
        "acme/data",
        "Data/ItemRepository.cs",
        Some("Acme.Data.ItemRepository.Get"),
        line,
    )
}

/// A procedure's name, as it is compared.
fn object(schema: &str, name: &str) -> ObjectName {
    ObjectName {
        schema: schema.to_owned(),
        name: name.to_owned(),
    }
}

#[test]
fn links_a_procedure_call_to_every_script_of_its_procedure_in_one_project_exactly() {
    let data_rules = data_rules();
    let data = data(&[("bp.get_item", 31), ("bp.missing", 32)]);
    let database = database(&[
        ("bp/get_item.sql", "bp", "get_item"),
        ("bp/alter_get_item.sql", "BP", "GET_ITEM"),
    ]);
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        project("acme/db", &[], &database),
    ]);

    assert_eq!(
        graph.links,
        vec![
            exact(
                run_at(31),
                place("acme/db", "bp/alter_get_item.sql", Some("BP.GET_ITEM"), 1),
                LinkKind::Procedure
            ),
            exact(
                run_at(31),
                place("acme/db", "bp/get_item.sql", Some("bp.get_item"), 1),
                LinkKind::Procedure
            ),
        ]
    );
    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: run_at(32),
                kind: EndKind::ProcedureCall {
                    name: Some(object("bp", "missing")),
                },
            },
            unknown: Vec::new(),
        }]
    );
}

#[test]
fn marks_a_procedure_call_ambiguous_when_two_projects_declare_its_procedure() {
    let data_rules = data_rules();
    let data = data(&[("[bp].[get_item]", 31)]);
    let (database, copy) = (
        database(&[("bp/get_item.sql", "bp", "get_item")]),
        database(&[("bp/get_item.sql", "bp", "get_item")]),
    );
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        project("acme/db", &[], &database),
        project("acme/db-copy", &[], &copy),
    ]);
    let original = place("acme/db", "bp/get_item.sql", Some("bp.get_item"), 1);
    let copied = place("acme/db-copy", "bp/get_item.sql", Some("bp.get_item"), 1);

    assert_eq!(
        graph.links,
        vec![
            ambiguous(run_at(31), original.clone(), LinkKind::Procedure, vec![copied.clone()]),
            ambiguous(run_at(31), copied, LinkKind::Procedure, vec![original]),
        ]
    );
}

#[test]
fn marks_a_procedure_call_that_matched_nothing_unknown_when_a_projects_scripts_went_unread() {
    let data_rules = data_rules();
    let data = data(&[("bp.get_item", 31)]);
    let web = Facts::default();
    let database = Facts::default();
    let graph = link(&[
        project("acme/data", &data_rules, &data),
        Project {
            id: "acme/db",
            rules: &[],
            facts: &database,
            unread: &[Supply::Procedure],
        },
        Project {
            id: "acme/web",
            rules: &[],
            facts: &web,
            unread: &[Supply::Route],
        },
    ]);

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: run_at(31),
                kind: EndKind::ProcedureCall {
                    name: Some(object("bp", "get_item")),
                },
            },
            unknown: vec!["acme/db".to_owned()],
        }]
    );
}

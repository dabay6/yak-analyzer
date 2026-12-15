//! The route ends each source of templates and prefixes makes (yak-graph spec RULE-2, TEST-3).

use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{
    Argument, Declaration, Facts, File, Given, Receiver, Reference, Relation, Site, StringUse, SymbolKind, Value,
};
use crate::hand_off::rules::{Kind, Method, Position, Route};
use crate::linking::paths::form;
use crate::linking::sample::{
    argument, constant, declared, file, place, project, resolved, rule, string, top_type, unresolved,
};
use crate::linking::{End, EndKind, Index};

/// The route ends the rule written makes of the facts of the project `acme/api`.
fn read(facts: &Facts, written: &Json) -> Vec<End> {
    let Kind::Route(route) = rule(written).kind else {
        panic!("the rule is a route rule");
    };
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &[&route])
}

/// A route end of `acme/api`, with its path as written, or none.
fn route(file: &str, symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    End {
        place: place("acme/api", file, Some(symbol), line),
        kind: EndKind::Route {
            method,
            path: path.and_then(|written| form(&constant(written))),
        },
    }
}

/// The method GET.
fn get() -> Method {
    Method::Named("GET".to_owned())
}

/// A type's relation to the type it implements, which a group type rule names.
fn implementing(from: &str, implemented: &str) -> Relation {
    Relation {
        from: from.to_owned(),
        to: unresolved(implemented, &["Acme.Web"]),
        arguments: Vec::new(),
    }
}

/// The value of the member of a group type that holds its prefix.
fn prefix(group: &str, member: &str, value: Value, line: u32) -> StringUse {
    string(
        &format!("{group}.{member}"),
        value,
        Site::Declared(member.to_owned()),
        line,
    )
}

/// A template passed to `MapGet` in the method given.
fn map_get(method: &str, template: Value, line: u32) -> StringUse {
    string(
        method,
        template,
        argument(unresolved("MapGet", &["Microsoft.AspNetCore.Builder"]), 0),
        line,
    )
}

/// An attribute's first argument, from a reader that does not give the line of its declaration.
fn attribute(name: &str) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
        on: None,
    }
}

/// An attribute's first argument, on the declaration on the line given (yak-graph spec FACT-11).
fn attribute_on(name: &str, on: u32) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
        on: Some(on),
    }
}

/// The route ends the rules written make of the facts of the project `acme/api`, each as the pack
/// `generic` states it.
fn read_all(facts: &Facts, written: &[Json]) -> Vec<End> {
    let routes: Vec<Route> = written
        .iter()
        .map(|written| {
            let Kind::Route(route) = rule(written).kind else {
                panic!("each rule is a route rule");
            };

            route
        })
        .collect();
    let project = project("acme/api", &[], facts);

    ends(&Index::new(&project), &routes.iter().collect::<Vec<_>>())
}

/// The rule for ASP.NET's attribute-routed controllers, as the generic pack states it (yak-graph spec
/// RULE-15).
fn controllers() -> Json {
    json!({
        "kind": "httpRoute",
        "attributes": [
            { "name": "HttpGet", "method": "GET", "argument": 0 },
            { "name": "HttpPost", "method": "POST", "argument": 0 },
            { "name": "HttpHead", "method": "HEAD", "argument": 0 },
            { "name": "Route", "argument": 0 }
        ],
        "groupAttributes": [{ "name": "Route", "argument": 0 }],
        "lends": true,
        "needsPrefix": true,
        "tokens": [
            { "text": "[controller]", "from": "type", "trim": ["Controller"] },
            { "text": "[action]", "from": "handler", "trim": ["Async"] }
        ],
        "rootMarkers": ["/", "~/"]
    })
}

/// The rule written, without the field named.
fn without(mut written: Json, field: &str) -> Json {
    written.as_object_mut().expect("a rule is an object").remove(field);
    written
}

/// The method POST.
fn post() -> Method {
    Method::Named("POST".to_owned())
}

/// The method HEAD.
fn head() -> Method {
    Method::Named("HEAD".to_owned())
}

/// The method PUT.
fn put() -> Method {
    Method::Named("PUT".to_owned())
}

/// The facts of one file of controllers in `Acme.Web`, `Controllers.cs`: its types and its methods, each
/// method with its type, declared on the lines given, and the strings given.
fn controllers_file(types: &[(&str, u32)], methods: &[(&str, &str, u32)], strings: Vec<StringUse>) -> Facts {
    Facts {
        files: vec![File {
            declarations: types
                .iter()
                .map(|&(name, line)| top_type("Acme.Web", name, line))
                .chain(
                    methods.iter().map(|&(owner, name, line)| {
                        declared(SymbolKind::Member, &format!("Acme.Web.{owner}"), name, line)
                    }),
                )
                .collect(),
            strings,
            ..file("Controllers.cs")
        }],
        ..Facts::default()
    }
}

/// A constant string used in `Acme.Web.<symbol>`.
fn web(symbol: &str, value: &str, site: Site, line: u32) -> StringUse {
    string(&format!("Acme.Web.{symbol}"), constant(value), site, line)
}

/// A route end of `Controllers.cs`, in `Acme.Web.<symbol>`, with its path as written, or none.
fn mapped(symbol: &str, line: u32, method: Method, path: Option<&str>) -> End {
    route("Controllers.cs", &format!("Acme.Web.{symbol}"), line, method, path)
}

/// A call whose result another call is made on, by name, with its string arguments, made on the call
/// given.
fn on(call: &str, strings: Vec<Given>, outer: Option<Box<Receiver>>) -> Box<Receiver> {
    Box::new(Receiver {
        call: unresolved(call, &[]),
        strings,
        outer,
        bound: None,
    })
}

/// A string argument at a position.
fn given(position: u32, value: Value) -> Given {
    Given {
        position: Position::Index(position),
        value,
    }
}

#[test]
fn joins_a_group_types_prefix_to_the_routes_mapped_in_its_namespace_only() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemsGroup", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemsGroup", "Prefix", 7),
                ],
                relations: vec![implementing("Acme.Api.Items.ItemsGroup", "IEndpointGroup")],
                strings: vec![prefix("Acme.Api.Items.ItemsGroup", "Prefix", constant("items"), 7)],
                ..file("Items/ItemsGroup.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItem", 4),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItem", "Map", 6),
                ],
                strings: vec![
                    map_get("Acme.Api.Items.GetItem.Map", constant("/{id}"), 8),
                    map_get("Acme.Api.Items.GetItem.Map", Value::Unknown, 9),
                    string(
                        "Acme.Api.Items.GetItem.Map",
                        constant("Done"),
                        argument(unresolved("Log", &[]), 0),
                        10,
                    ),
                ],
                ..file("Items/GetItem.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items.Parts", "GetPart", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.Parts.GetPart", "Map", 5),
                ],
                strings: vec![map_get("Acme.Api.Items.Parts.GetPart.Map", constant("/{id}"), 6)],
                ..file("Items/Parts/GetPart.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }]
            })
        ),
        vec![
            route(
                "Items/GetItem.cs",
                "Acme.Api.Items.GetItem.Map",
                8,
                get(),
                Some("items/{id}")
            ),
            route("Items/GetItem.cs", "Acme.Api.Items.GetItem.Map", 9, get(), None),
            route(
                "Items/Parts/GetPart.cs",
                "Acme.Api.Items.Parts.GetPart.Map",
                6,
                get(),
                Some("{id}")
            ),
        ]
    );
}

#[test]
fn maps_a_methods_attribute_with_an_empty_template_to_its_types_prefix_alone() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Web", "ItemsController", 4),
                declared(SymbolKind::Member, "Acme.Web.ItemsController", "List", 8),
            ],
            strings: vec![
                string("Acme.Web.ItemsController", constant("api/items"), attribute("Route"), 3),
                string("Acme.Web.ItemsController.List", constant(""), attribute("HttpGet"), 7),
            ],
            ..file("ItemsController.cs")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
                "groupAttributes": [{ "name": "Route", "argument": 0 }]
            })
        ),
        vec![route(
            "ItemsController.cs",
            "Acme.Web.ItemsController.List",
            7,
            get(),
            Some("api/items")
        )]
    );
}

#[test]
fn joins_the_prefix_of_a_partial_group_type_whose_parts_each_list_the_group_type_once() {
    let part = |path: &str| File {
        declarations: vec![top_type("Acme.Api.Items", "ItemsGroup", 5)],
        relations: vec![implementing("Acme.Api.Items.ItemsGroup", "IEndpointGroup")],
        ..file(path)
    };
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemsGroup", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemsGroup", "Prefix", 7),
                ],
                relations: vec![implementing("Acme.Api.Items.ItemsGroup", "IEndpointGroup")],
                strings: vec![prefix("Acme.Api.Items.ItemsGroup", "Prefix", constant("items"), 7)],
                ..file("Items/ItemsGroup.cs")
            },
            part("Items/ItemsGroup.Routes.cs"),
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItem", 4),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItem", "Map", 6),
                ],
                strings: vec![map_get("Acme.Api.Items.GetItem.Map", constant("/{id}"), 8)],
                ..file("Items/GetItem.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }]
            })
        ),
        vec![route(
            "Items/GetItem.cs",
            "Acme.Api.Items.GetItem.Map",
            8,
            get(),
            Some("items/{id}")
        )]
    );
}

#[test]
fn joins_a_group_types_prefix_to_the_routes_mapped_in_types_nested_in_it() {
    let facts = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api", "Catalog", 3),
                    declared(SymbolKind::Member, "Acme.Api.Catalog", "Path", 4),
                    declared(SymbolKind::Type, "Acme.Api.Catalog", "Books", 6),
                    declared(SymbolKind::Member, "Acme.Api.Catalog.Books", "Map", 8),
                ],
                relations: vec![implementing("Acme.Api.Catalog", "IArea")],
                strings: vec![
                    prefix("Acme.Api.Catalog", "Path", constant("catalog"), 4),
                    map_get("Acme.Api.Catalog.Books.Map", constant("books"), 9),
                ],
                ..file("Catalog.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api", "CatalogNotes", 3),
                    declared(SymbolKind::Member, "Acme.Api.CatalogNotes", "Map", 5),
                ],
                strings: vec![map_get("Acme.Api.CatalogNotes.Map", constant("notes"), 6)],
                ..file("CatalogNotes.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api", "Shelf", 3),
                    declared(SymbolKind::Member, "Acme.Api.Shelf", "Path", 4),
                    declared(SymbolKind::Type, "Acme.Api.Shelf", "Rows", 6),
                    declared(SymbolKind::Member, "Acme.Api.Shelf.Rows", "Map", 8),
                ],
                relations: vec![implementing("Acme.Api.Shelf", "IArea")],
                strings: vec![
                    prefix("Acme.Api.Shelf", "Path", Value::Unknown, 4),
                    map_get("Acme.Api.Shelf.Rows.Map", constant("rows"), 9),
                ],
                ..file("Shelf.cs")
            },
        ],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupTypes": [{ "implements": "IArea", "member": "Path", "joins": "nested" }]
            })
        ),
        vec![
            route(
                "Catalog.cs",
                "Acme.Api.Catalog.Books.Map",
                9,
                get(),
                Some("catalog/books")
            ),
            route("CatalogNotes.cs", "Acme.Api.CatalogNotes.Map", 6, get(), Some("notes")),
            route("Shelf.cs", "Acme.Api.Shelf.Rows.Map", 9, get(), None),
        ]
    );
}

#[test]
fn joins_the_prefixes_of_the_group_calls_along_the_receiver_chain_outermost_first() {
    let chained = |version: Value, line: u32| {
        string(
            "Acme.Api.Routes.Map",
            constant("/{id}"),
            Site::Argument(Argument {
                call: unresolved("MapGet", &[]),
                position: Position::Index(0),
                receiver: Some(on(
                    "MapGroup",
                    vec![given(0, constant("/items"))],
                    Some(on(
                        "WithOpenApi",
                        Vec::new(),
                        Some(on("MapGroup", vec![given(0, version)], None)),
                    )),
                )),
            }),
            line,
        )
    };
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 2),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 4),
            ],
            strings: vec![chained(constant("/v1"), 6), chained(Value::Unknown, 7)],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
            })
        ),
        vec![
            route("Routes.cs", "Acme.Api.Routes.Map", 6, get(), Some("v1/items/{id}")),
            route("Routes.cs", "Acme.Api.Routes.Map", 7, get(), None),
        ]
    );
}

#[test]
fn a_group_call_named_with_a_namespace_matches_by_its_chained_name() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 2),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 4),
            ],
            strings: vec![string(
                "Acme.Api.Routes.Map",
                constant("/{id}"),
                Site::Argument(Argument {
                    call: unresolved("MapGet", &[]),
                    position: Position::Index(0),
                    receiver: Some(on(
                        "MapGroup",
                        vec![given(0, constant("/items"))],
                        Some(on(
                            "WithOpenApi",
                            Vec::new(),
                            Some(on("MapGroup", vec![given(0, constant("/v1"))], None)),
                        )),
                    )),
                }),
                6,
            )],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };

    // Only the group call made on `WithOpenApi`'s result has the chained name the rule gives.
    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
                "groupCalls": [{ "name": "MapGroup.WithOpenApi.MapGroup", "argument": 0 }]
            })
        ),
        vec![route("Routes.cs", "Acme.Api.Routes.Map", 6, get(), Some("items/{id}"))]
    );
}

#[test]
fn maps_a_methods_attribute_under_its_types_attribute_and_none_for_the_type_itself() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Web", "ItemsController", 4),
                declared(SymbolKind::Member, "Acme.Web.ItemsController", "Get", 8),
                declared(SymbolKind::Member, "Acme.Web.ItemsController", "List", 12),
            ],
            strings: vec![
                string("Acme.Web.ItemsController", constant("api/items"), attribute("Route"), 3),
                string(
                    "Acme.Web.ItemsController.Get",
                    constant("{id}"),
                    attribute("HttpGet"),
                    7,
                ),
                string("Acme.Web.ItemsController.List", constant("all"), attribute("Route"), 11),
            ],
            ..file("ItemsController.cs")
        }],
        ..Facts::default()
    };

    assert_eq!(
        read(
            &facts,
            &json!({
                "kind": "httpRoute",
                "attributes": [
                    { "name": "HttpGet", "method": "GET", "argument": 0 },
                    { "name": "Route", "argument": 0 }
                ],
                "groupAttributes": [{ "name": "Route", "argument": 0 }]
            })
        ),
        vec![
            route(
                "ItemsController.cs",
                "Acme.Web.ItemsController.Get",
                7,
                get(),
                Some("api/items/{id}")
            ),
            route(
                "ItemsController.cs",
                "Acme.Web.ItemsController.List",
                11,
                Method::Any,
                Some("api/items/all")
            ),
        ]
    );
}

#[test]
fn an_empty_template_lends_its_method_to_the_handlers_route_that_names_none() {
    let facts = controllers_file(
        &[("ItemsController", 2)],
        &[
            ("ItemsController", "Get", 5),
            ("ItemsController", "Both", 9),
            ("ItemsController", "List", 12),
            ("ItemsController", "Find", 15),
            ("ItemsController", "Probe", 20),
        ],
        vec![
            web("ItemsController", "api/items", attribute_on("Route", 2), 1),
            web("ItemsController.Get", "", attribute_on("HttpGet", 5), 3),
            web("ItemsController.Get", "{id}", attribute_on("Route", 5), 4),
            web("ItemsController.Both", "", attribute_on("HttpGet", 9), 7),
            web("ItemsController.Both", "x", attribute_on("HttpPost", 9), 8),
            web("ItemsController.List", "", attribute_on("HttpGet", 12), 11),
            web("ItemsController.Find", "find", attribute_on("Route", 15), 14),
            web("ItemsController.Probe", "", attribute_on("HttpGet", 20), 17),
            web("ItemsController.Probe", "", attribute_on("HttpHead", 20), 18),
            web("ItemsController.Probe", "{id}/probe", attribute_on("Route", 20), 19),
        ],
    );

    // `[HttpGet]` with `[Route("{id}")]` is one route, with `[HttpHead]` too two, and with
    // `[HttpPost("x")]` two of their own; an empty template on one method lends nothing to another's
    // (RULE-11).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.Get", 4, get(), Some("api/items/{id}")),
            mapped("ItemsController.Both", 7, get(), Some("api/items")),
            mapped("ItemsController.Both", 8, post(), Some("api/items/x")),
            mapped("ItemsController.List", 11, get(), Some("api/items")),
            mapped("ItemsController.Find", 14, Method::Any, Some("api/items/find")),
            mapped("ItemsController.Probe", 19, get(), Some("api/items/{id}/probe")),
            mapped("ItemsController.Probe", 19, head(), Some("api/items/{id}/probe")),
        ]
    );

    // A rule that does not set it keeps each attribute's own route (RULE-8).
    assert_eq!(
        read(&facts, &without(controllers(), "lends")),
        vec![
            mapped("ItemsController.Get", 3, get(), Some("api/items")),
            mapped("ItemsController.Get", 4, Method::Any, Some("api/items/{id}")),
            mapped("ItemsController.Both", 7, get(), Some("api/items")),
            mapped("ItemsController.Both", 8, post(), Some("api/items/x")),
            mapped("ItemsController.List", 11, get(), Some("api/items")),
            mapped("ItemsController.Find", 14, Method::Any, Some("api/items/find")),
            mapped("ItemsController.Probe", 17, get(), Some("api/items")),
            mapped("ItemsController.Probe", 18, head(), Some("api/items")),
            mapped("ItemsController.Probe", 19, Method::Any, Some("api/items/{id}/probe")),
        ]
    );
}

#[test]
fn overloads_are_told_apart_by_the_line_of_their_declarations() {
    let facts = |site: fn(&str, u32) -> Site| {
        controllers_file(
            &[("ItemsController", 2)],
            &[("ItemsController", "Get", 4)],
            vec![
                web("ItemsController", "api/items", site("Route", 2), 1),
                web("ItemsController.Get", "", site("HttpGet", 4), 3),
                web("ItemsController.Get", "", site("HttpGet", 8), 6),
                web("ItemsController.Get", "{id}", site("Route", 8), 7),
            ],
        )
    };
    let unknown = |name: &str, _: u32| attribute(name);

    // `[HttpGet] Get()` beside `[HttpGet] [Route("{id}")] Get(int id)` is two routes (FACT-11).
    assert_eq!(
        read(&facts(attribute_on), &controllers()),
        vec![
            mapped("ItemsController.Get", 3, get(), Some("api/items")),
            mapped("ItemsController.Get", 7, get(), Some("api/items/{id}")),
        ]
    );

    // A reader that does not give the line leaves every attribute of the method on one handler.
    assert_eq!(
        read(&facts(unknown), &controllers()),
        vec![mapped("ItemsController.Get", 7, get(), Some("api/items/{id}"))]
    );
}

#[test]
fn an_empty_template_under_no_prefix_makes_no_route_where_the_rule_says_so() {
    let facts = controllers_file(
        &[("Plain", 2), ("Rooted", 12)],
        &[("Plain", "List", 4), ("Plain", "Get", 8), ("Rooted", "List", 14)],
        vec![
            web("Plain.List", "", attribute_on("HttpGet", 4), 3),
            web("Plain.Get", "", attribute_on("HttpGet", 8), 6),
            web("Plain.Get", "{id}", attribute_on("Route", 8), 7),
            web("Rooted", "", attribute_on("Route", 12), 11),
            web("Rooted.List", "", attribute_on("HttpGet", 14), 13),
        ],
    );

    // A type with no prefix maps no empty template, though what it lends stands; a prefix attribute given
    // no argument is a prefix (RULE-12).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("Plain.Get", 7, get(), Some("{id}")),
            mapped("Rooted.List", 13, get(), Some("")),
        ]
    );

    // A rule that does not set it keeps the root path (RULE-8).
    assert_eq!(
        read(&facts, &without(controllers(), "needsPrefix")),
        vec![
            mapped("Plain.List", 3, get(), Some("")),
            mapped("Plain.Get", 7, get(), Some("{id}")),
            mapped("Rooted.List", 13, get(), Some("")),
        ]
    );
}

#[test]
fn a_token_is_replaced_by_the_types_or_the_handlers_name_with_its_ending_trimmed() {
    let mut facts = controllers_file(
        &[("PartsController", 2), ("Stock", 10)],
        &[
            ("PartsController", "GetAsync", 5),
            ("PartsController", "Area", 8),
            ("Stock", "List", 12),
        ],
        vec![
            web("PartsController", "api/[controller]", attribute_on("Route", 2), 1),
            web(
                "PartsController.GetAsync",
                "[action]/{id}",
                attribute_on("HttpGet", 5),
                4,
            ),
            web("PartsController.Area", "[area]/x", attribute_on("HttpGet", 8), 7),
            web("Stock", "api/[Controller]", attribute_on("Route", 10), 9),
            web("Stock.List", "", attribute_on("HttpGet", 12), 11),
            web("Map", "[controller]", attribute_on("HttpGet", 20), 19),
        ],
    );

    // A method outside every type, as a top-level function.
    facts.files[0].declarations.push(Declaration {
        kind: SymbolKind::Member,
        name: "Map".to_owned(),
        namespace: Some("Acme.Web".to_owned()),
        within: None,
        arity: 0,
        line: 20,
    });

    // `[controller]` takes the type's name and `[action]` the method's, each trimmed; a token is found
    // whatever its case; a name without the ending stays whole; a token with no name to take leaves the
    // route with no path; a bracketed text no rule names stays (RULE-13).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("PartsController.GetAsync", 4, get(), Some("api/Parts/Get/{id}")),
            mapped("PartsController.Area", 7, get(), Some("api/Parts/[area]/x")),
            mapped("Stock.List", 11, get(), Some("api/Stock")),
            mapped("Map", 19, get(), None),
        ]
    );

    // Tokens pool: a second pack's token is read in the first pack's routes (RULE-13).
    let routes = json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }] });
    let tokens = json!({
        "kind": "httpRoute",
        "groupAttributes": [{ "name": "Route", "argument": 0 }],
        "tokens": [{ "text": "[controller]", "from": "type", "trim": ["Controller"] }]
    });

    assert_eq!(
        read_all(&facts, &[routes, tokens]),
        vec![
            mapped("PartsController.GetAsync", 4, get(), Some("api/Parts/[action]/{id}")),
            mapped("PartsController.Area", 7, get(), Some("api/Parts/[area]/x")),
            mapped("Stock.List", 11, get(), Some("api/Stock")),
            mapped("Map", 19, get(), None),
        ]
    );
}

#[test]
fn a_template_starting_with_a_root_marker_takes_no_prefix() {
    let facts = controllers_file(
        &[("ItemsController", 2)],
        &[
            ("ItemsController", "Health", 4),
            ("ItemsController", "Root", 6),
            ("ItemsController", "List", 8),
            ("ItemsController", "Put", 10),
        ],
        vec![
            web("ItemsController", "~/api/items", attribute_on("Route", 2), 1),
            web("ItemsController.Health", "/health", attribute_on("HttpGet", 4), 3),
            web("ItemsController.Root", "/", attribute_on("HttpGet", 6), 5),
            web("ItemsController.List", "all", attribute_on("HttpGet", 8), 7),
            web("ItemsController.Put", "/x", attribute_on("HttpPut", 10), 9),
        ],
    );

    // A marker on a template drops every prefix, `/` alone being the root path; a marker on a prefix is
    // taken off and the prefix joins (RULE-14).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.Health", 3, get(), Some("health")),
            mapped("ItemsController.Root", 5, get(), Some("")),
            mapped("ItemsController.List", 7, get(), Some("api/items/all")),
        ]
    );

    // A rule that names none joins as before.
    assert_eq!(
        read(&facts, &without(controllers(), "rootMarkers")),
        vec![
            mapped("ItemsController.Health", 3, get(), Some("~/api/items/health")),
            mapped("ItemsController.Root", 5, get(), Some("~/api/items")),
            mapped("ItemsController.List", 7, get(), Some("~/api/items/all")),
        ]
    );

    // Markers do not pool: a decorator under another rule, which names none, has its `/` joined.
    let puts = json!({ "kind": "httpRoute", "attributes": [{ "name": "HttpPut", "method": "PUT", "argument": 0 }] });
    assert_eq!(
        read_all(&facts, &[controllers(), puts]),
        vec![
            mapped("ItemsController.Health", 3, get(), Some("health")),
            mapped("ItemsController.Root", 5, get(), Some("")),
            mapped("ItemsController.List", 7, get(), Some("api/items/all")),
            mapped("ItemsController.Put", 9, put(), Some("~/api/items/x")),
        ]
    );
}

#[test]
fn each_prefix_attribute_of_a_type_or_a_type_it_extends_is_a_prefix_of_its_own() {
    let mut facts = controllers_file(
        &[
            ("ItemsController", 3),
            ("BaseController", 12),
            ("PartsController", 16),
            ("Other", 20),
        ],
        &[
            ("ItemsController", "List", 5),
            ("PartsController", "List", 18),
            ("Other", "List", 22),
        ],
        vec![
            web("ItemsController", "api/items", attribute_on("Route", 3), 1),
            web("ItemsController", "v2/items", attribute_on("Route", 3), 2),
            web("ItemsController.List", "all", attribute_on("HttpGet", 5), 4),
            web("BaseController", "api/[controller]", attribute_on("Route", 12), 11),
            web("PartsController.List", "", attribute_on("HttpGet", 18), 17),
            web("Other.List", "", attribute_on("HttpGet", 22), 21),
        ],
    );

    facts.files[0].relations = vec![
        Relation {
            from: "Acme.Web.PartsController".to_owned(),
            to: resolved("BaseController", "Acme.Web.BaseController"),
            arguments: Vec::new(),
        },
        Relation {
            from: "Acme.Web.Other".to_owned(),
            to: unresolved("ControllerBase", &["Microsoft.AspNetCore.Mvc"]),
            arguments: Vec::new(),
        },
    ];

    // Two `Route`s are two routes; a base controller's `Route` reaches the controller that extends it, with
    // that controller's name; a base type the reader did not resolve gives none (RULE-16).
    assert_eq!(
        read(&facts, &controllers()),
        vec![
            mapped("ItemsController.List", 4, get(), Some("api/items/all")),
            mapped("ItemsController.List", 4, get(), Some("v2/items/all")),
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

#[test]
fn a_router_given_no_prefix_takes_its_registrations_prefix_alone() {
    let app = *bound("fastapi.FastAPI", "app.main.app", None);
    let items = bound("fastapi.APIRouter", "app.items.router", None);
    let facts = Facts {
        files: vec![File {
            strings: vec![
                python(
                    "app.items.show",
                    constant("/{id}"),
                    "get",
                    &items,
                    Position::Index(0),
                    3,
                ),
                registered_with("include_router", &app, "prefix", "/items", 8),
            ],
            references: vec![registering("app.items.router", "include_router", &app, 8)],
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

    // A named prefix argument left out is no prefix, not an unknown one (yak-graph Python spec RT-1).
    assert_eq!(
        read(&facts, &fastapi),
        vec![route("app/main.py", "app.items.show", 3, get(), Some("items/{id}"))]
    );
}

#[test]
fn a_router_given_a_prefix_that_cannot_be_read_maps_no_path() {
    let app = *bound("fastapi.FastAPI", "app.main.app", None);
    let mut items = bound("fastapi.APIRouter", "app.items.router", None);
    items.strings = vec![Given {
        position: Position::Name("prefix".to_owned()),
        value: Value::Unknown,
    }];
    let facts = Facts {
        files: vec![File {
            strings: vec![
                python(
                    "app.items.show",
                    constant("/{id}"),
                    "get",
                    &items,
                    Position::Index(0),
                    3,
                ),
                registered_with("include_router", &app, "prefix", "/items", 8),
            ],
            references: vec![registering("app.items.router", "include_router", &app, 8)],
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

    // A named prefix argument given but not read is reported with an unknown value, as
    // `APIRouter(prefix=PREFIX)`, so the route's path is unknown rather than its registration's alone.
    assert_eq!(
        read(&facts, &fastapi),
        vec![route("app/main.py", "app.items.show", 3, get(), None)]
    );
}

/// A Flask blueprint given no `url_prefix`, with one route.
fn unprefixed_blueprint(references: Vec<Reference>) -> Facts {
    let items = bound("flask.Blueprint", "app.items.bp", None);

    Facts {
        files: vec![File {
            strings: vec![python(
                "app.items.list",
                constant("/list"),
                "route",
                &items,
                Position::Index(0),
                3,
            )],
            references,
            ..file("app/items.py")
        }],
        ..Facts::default()
    }
}

#[test]
fn a_blueprint_given_no_prefix_and_registered_with_none_maps_its_template_alone() {
    let app = *bound("flask.Flask", "app.main.app", None);
    let facts = unprefixed_blueprint(vec![registering("app.items.bp", "register_blueprint", &app, 8)]);

    assert_eq!(
        read(&facts, &flask()),
        vec![route("app/items.py", "app.items.list", 3, get(), Some("list"))]
    );
}

#[test]
fn a_blueprint_given_no_prefix_and_never_registered_maps_its_template_alone() {
    assert_eq!(
        read(&unprefixed_blueprint(Vec::new()), &flask()),
        vec![route("app/items.py", "app.items.list", 3, get(), Some("list"))]
    );
}

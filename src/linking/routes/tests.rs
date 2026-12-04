//! The route ends each source of templates and prefixes makes (yak-graph spec RULE-2, TEST-3).

use serde_json::{Value as Json, json};

use super::ends;
use crate::facts::{Argument, Facts, File, Given, Receiver, Relation, Site, StringUse, SymbolKind, Value};
use crate::hand_off::rules::{Kind, Method, Position};
use crate::linking::paths::form;
use crate::linking::sample::{argument, constant, declared, file, place, project, rule, string, top_type, unresolved};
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

/// An attribute's first argument.
fn attribute(name: &str) -> Site {
    Site::Attribute {
        name: unresolved(name, &["Microsoft.AspNetCore.Mvc"]),
        position: Position::Index(0),
    }
}

/// A call whose result another call is made on, by name, with its string arguments, made on the call
/// given.
fn on(call: &str, strings: Vec<Given>, outer: Option<Box<Receiver>>) -> Box<Receiver> {
    Box::new(Receiver {
        call: unresolved(call, &[]),
        strings,
        outer,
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

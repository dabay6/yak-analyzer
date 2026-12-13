//! The links a mediator's dispatch makes, from the places that send a message to its handler (yak-graph
//! spec RULE-4, CS-4, TEST-3).

use serde_json::{Value as Json, json};

use super::links;
use crate::facts::{Argument, Facts, File, Reference, Relation, SymbolKind};
use crate::hand_off::rules::{Kind, Position};
use crate::linking::sample::{declared, file, place, project, resolved, rule, top_type, unresolved};
use crate::linking::{Index, Link, LinkKind, Place, State};

/// The links the rule written makes of the API below.
fn read(written: &Json) -> Vec<Link> {
    let Kind::Dispatch(rule) = rule(written).kind else {
        panic!("the rule is a dispatch rule");
    };
    let facts = api();
    let project = project("acme/api", &[], &facts);

    links(&Index::new(&project), &rule)
}

/// An API whose endpoint sends a query through a mediator to its handler, and whose test only builds
/// the query.
fn api() -> Facts {
    let mut handler = unresolved("IRequestHandler", &["Acme.Mediator"]);
    let query = || resolved("GetItem", "Acme.Api.Items.GetItem");

    handler.arity = 2;

    Facts {
        files: vec![
            File {
                declarations: vec![top_type("Acme.Api.Items", "GetItem", 3)],
                ..file("Items/GetItem.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemHandler", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemHandler", "Handle", 9),
                ],
                relations: vec![Relation {
                    from: "Acme.Api.Items.GetItemHandler".to_owned(),
                    to: handler,
                    arguments: vec![query(), resolved("Item", "Acme.Api.Items.Item")],
                }],
                ..file("Items/GetItemHandler.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemEndpoint", 4),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemEndpoint", "Map", 6),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Items.GetItemEndpoint.Map".to_owned()),
                    to: query(),
                    call: Some(Argument {
                        call: unresolved("Send", &["Acme.Mediator"]),
                        position: Position::Index(0),
                        receiver: None,
                    }),
                    line: 8,
                    candidates: Vec::new(),
                }],
                ..file("Items/GetItemEndpoint.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Tests", "GetItemTests", 3),
                    declared(SymbolKind::Member, "Acme.Api.Tests.GetItemTests", "Builds", 6),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Tests.GetItemTests.Builds".to_owned()),
                    to: query(),
                    call: None,
                    line: 12,
                    candidates: Vec::new(),
                }],
                ..file("Tests/GetItemTests.cs")
            },
        ],
        ..Facts::default()
    }
}

/// The handler type's place.
fn handler() -> Place {
    place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler"),
        5,
    )
}

/// The handling method's place.
fn handle() -> Place {
    place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler.Handle"),
        9,
    )
}

/// The relation another part of the partial handler type gives, naming the handler type again.
fn part() -> Relation {
    Relation {
        from: "Acme.Api.Items.GetItemHandler".to_owned(),
        to: unresolved("IRequestHandler", &["Acme.Mediator"]),
        arguments: vec![resolved("GetItem", "Acme.Api.Items.GetItem")],
    }
}

/// A dispatch link, exact.
fn dispatched(from: Place, to: Place) -> Link {
    Link {
        from,
        to,
        kind: LinkKind::Dispatch,
        state: State::Exact,
    }
}

#[test]
fn links_a_place_that_sends_the_message_to_its_handler_and_its_handling_members() {
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );

    assert_eq!(
        read(&json!({
            "kind": "dispatch",
            "handler": "IRequestHandler`2",
            "message": 0,
            "sends": ["Send"],
            "handles": ["Handle", "HandleAsync"]
        })),
        vec![dispatched(map.clone(), handler()), dispatched(map, handle())]
    );
}

#[test]
fn links_every_place_that_references_the_message_when_the_rule_names_no_call() {
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let builds = place(
        "acme/api",
        "Tests/GetItemTests.cs",
        Some("Acme.Api.Tests.GetItemTests.Builds"),
        12,
    );

    assert_eq!(
        read(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })),
        vec![
            dispatched(map.clone(), handler()),
            dispatched(map, handle()),
            dispatched(builds.clone(), handler()),
            dispatched(builds, handle()),
        ]
    );
}

#[test]
fn links_a_file_that_passes_the_message_on_when_the_rule_names_no_call() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let mut facts = api();

    // A re-export statement's use, held by its file as a whole (re-export spec REX-2, REX-5).
    facts.files.push(File {
        references: vec![Reference {
            within: None,
            to: resolved("GetItem", "Acme.Api.Items.GetItem"),
            call: None,
            line: 2,
            candidates: Vec::new(),
        }],
        ..file("src/index.ts")
    });

    let project = project("acme/api", &[], &facts);

    assert!(
        links(&Index::new(&project), &rule)
            .contains(&dispatched(place("acme/api", "src/index.ts", None, 2), handler())),
        "the file is a sender"
    );
}

#[test]
fn makes_no_link_for_another_handler_type_or_arity() {
    for handler in ["INotificationHandler", "IRequestHandler`1"] {
        assert_eq!(
            read(&json!({ "kind": "dispatch", "handler": handler, "message": 0, "handles": ["Handle"] })),
            Vec::new(),
            "{handler}"
        );
    }
}

#[test]
fn links_a_sender_whose_message_went_unresolved_through_the_namespaces_its_file_brings_in() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let sent = |namespaces: &[&str]| {
        let mut facts = api();

        facts.files.truncate(3);
        facts.files[2].references[0].to = unresolved("GetItem", namespaces);
        facts
    };
    let (found, elsewhere) = (sent(&["System", "Acme.Api.Items"]), sent(&["Acme.Other"]));
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );

    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &found)), &rule),
        vec![dispatched(map.clone(), handler()), dispatched(map, handle())]
    );
    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &elsewhere)), &rule),
        Vec::new()
    );
}

#[test]
fn marks_a_sender_ambiguous_when_its_unresolved_message_may_be_two_message_types() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let mut facts = api();

    facts.files.truncate(3);
    facts.files[2].references[0].to = unresolved("GetItem", &["Acme.Api.Items", "Acme.Api.Orders"]);
    facts.files.push(File {
        declarations: vec![top_type("Acme.Api.Orders", "GetItemHandler", 4)],
        relations: vec![Relation {
            from: "Acme.Api.Orders.GetItemHandler".to_owned(),
            to: unresolved("IRequestHandler", &["Acme.Mediator"]),
            arguments: vec![resolved("GetItem", "Acme.Api.Orders.GetItem")],
        }],
        ..file("Orders/GetItemHandler.cs")
    });

    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let orders = place(
        "acme/api",
        "Orders/GetItemHandler.cs",
        Some("Acme.Api.Orders.GetItemHandler"),
        4,
    );
    let ambiguous = |to: Place, others: Vec<Place>| Link {
        from: map.clone(),
        to,
        kind: LinkKind::Dispatch,
        state: State::Ambiguous { others },
    };

    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &facts)), &rule),
        vec![
            ambiguous(handler(), vec![handle(), orders.clone()]),
            ambiguous(handle(), vec![handler(), orders.clone()]),
            ambiguous(orders, vec![handler(), handle()]),
        ]
    );
}

#[test]
fn reaches_a_handler_type_listed_twice_once() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );

    // A partial handler type whose parts each name the handler type.
    let mut partial = api();

    partial.files.truncate(3);
    partial.files.push(File {
        relations: vec![part()],
        ..file("Items/GetItemHandler.Part.cs")
    });

    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &partial)), &rule),
        vec![dispatched(map.clone(), handler()), dispatched(map.clone(), handle())]
    );

    // One handler type that handles both message types the sender's message may be.
    let mut both = api();

    both.files.truncate(3);
    both.files[2].references[0].to = unresolved("GetItem", &["Acme.Api.Items", "Acme.Api.Orders"]);
    both.files[1].relations.push(Relation {
        from: "Acme.Api.Items.GetItemHandler".to_owned(),
        to: unresolved("IRequestHandler", &["Acme.Mediator"]),
        arguments: vec![resolved("GetItem", "Acme.Api.Orders.GetItem")],
    });

    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &both)), &rule),
        vec![dispatched(map.clone(), handler()), dispatched(map, handle())]
    );
}

#[test]
fn names_each_other_candidate_once_when_a_handler_type_is_listed_twice() {
    let Kind::Dispatch(rule) =
        rule(&json!({ "kind": "dispatch", "handler": "IRequestHandler", "message": 0, "handles": ["Handle"] })).kind
    else {
        panic!("the rule is a dispatch rule");
    };
    let mut facts = api();

    facts.files.truncate(3);
    facts.files[2].references[0].to = unresolved("GetItem", &["Acme.Api.Items", "Acme.Api.Orders"]);
    facts.files.push(File {
        relations: vec![part()],
        ..file("Items/GetItemHandler.Part.cs")
    });
    facts.files.push(File {
        declarations: vec![top_type("Acme.Api.Orders", "GetItemHandler", 4)],
        relations: vec![Relation {
            from: "Acme.Api.Orders.GetItemHandler".to_owned(),
            to: unresolved("IRequestHandler", &["Acme.Mediator"]),
            arguments: vec![resolved("GetItem", "Acme.Api.Orders.GetItem")],
        }],
        ..file("Orders/GetItemHandler.cs")
    });

    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let orders = place(
        "acme/api",
        "Orders/GetItemHandler.cs",
        Some("Acme.Api.Orders.GetItemHandler"),
        4,
    );
    let ambiguous = |to: Place, others: Vec<Place>| Link {
        from: map.clone(),
        to,
        kind: LinkKind::Dispatch,
        state: State::Ambiguous { others },
    };

    assert_eq!(
        links(&Index::new(&project("acme/api", &[], &facts)), &rule),
        vec![
            ambiguous(handler(), vec![handle(), orders.clone()]),
            ambiguous(handle(), vec![handler(), orders.clone()]),
            ambiguous(orders, vec![handler(), handle()]),
        ]
    );
}

//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places, the nearest the change, and the direct uses no cut leaves out (yak-graph spec IMP-4,
//! IMP-6; impact closeness spec NEAR-1 to NEAR-3, TOTAL-2, DIRECT-1, DIRECT-3, PROOF-1, PROOF-2, PROOF-3a,
//! PROOF-5, PROOF-6).

use std::iter;

use serde_json::json;

use super::cut;
use crate::facts::{Facts, File, Reference, SymbolKind, Value};
use crate::hand_off::rules::Method;
use crate::hand_off::store::Supply;
use crate::impact::{Affected, Answer, Cut, Question, answer};
use crate::linking::sample::{
    argument, constant, declared, export, file, place, procedure, project, resolved, rule, string, top_type, unresolved,
};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, link};

/// An API that runs the database's procedure by name in a repository method, which a route's method
/// uses, and in the same method runs one by a name from run time; that runs another by a name from run
/// time; and that runs one by a name no project declares.
fn store_api() -> Facts {
    let runs = |within: &str, value: Value, line: u32| {
        string(within, value, argument(unresolved("ExecuteProcedure", &[]), 0), line)
    };
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "Endpoints", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.Endpoints", "Map", 5),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Items.Endpoints.Map".to_owned()),
                    to: resolved("repository.GetItem", "Acme.Api.Items.ItemRepository.GetItem"),
                    call: None,
                    line: 7,
                    candidates: Vec::new(),
                }],
                strings: vec![string(
                    "Acme.Api.Items.Endpoints.Map",
                    constant("items/{id}"),
                    argument(unresolved("MapGet", &[]), 0),
                    6,
                )],
                ..file("Items/Endpoints.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemRepository", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "GetItem", 9),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "Run", 15),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "Find", 20),
                ],
                strings: vec![
                    runs("Acme.Api.Items.ItemRepository.GetItem", constant("dbo.get_item"), 10),
                    runs("Acme.Api.Items.ItemRepository.GetItem", Value::Unknown, 11),
                    runs("Acme.Api.Items.ItemRepository.Run", Value::Unknown, 16),
                    runs("Acme.Api.Items.ItemRepository.Find", constant("dbo.find_item"), 21),
                ],
                ..file("Items/ItemRepository.cs")
            },
        ],
        ..Facts::default()
    }
}

/// The call sites that may be affected when the question is asked of a store of four projects, each by
/// its place, what kind of call it is, and the projects that could hold its match.
///
/// A database declares a procedure. An API runs it by name in one method, which a route's method uses,
/// and in the same method runs one by a name from run time; it runs another by a name from run time, and
/// one by a name no project declares. A front end calls the route from one export, which also makes a
/// call at run time, and from another makes a call at run time and calls a path no project maps. A last
/// project's routes were not read.
fn possible(project_id: &str, path: &str, symbol: Option<&str>) -> Vec<(Place, &'static str, Vec<String>)> {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let api = store_api();
    let sends =
        |within: &str, value: Value, line: u32| string(within, value, argument(unresolved("get", &[]), 0), line);
    let web = Facts {
        files: vec![File {
            declarations: vec![export("load", 2), export("save", 8)],
            strings: vec![
                sends("load", constant("items/{id}"), 3),
                sends("load", Value::Unknown, 4),
                sends("save", Value::Unknown, 9),
                sends("save", constant("orders"), 10),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let legacy = Facts::default();
    let api_rules = vec![
        rule(&json!({ "kind": "procedure", "calls": [{ "name": "ExecuteProcedure", "argument": 0 }] })),
        rule(&json!({ "kind": "httpRoute", "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }] })),
    ];
    let web_rules = vec![rule(
        &json!({ "kind": "httpCall", "calls": [{ "name": "get", "method": "GET", "argument": 0 }] }),
    )];
    let projects = [
        project("acme/api", &api_rules, &api),
        project("acme/db", &[], &database),
        Project {
            id: "acme/legacy",
            rules: &[],
            facts: &legacy,
            unread: &[Supply::Route],
        },
        project("acme/web", &web_rules, &web),
    ];
    let graph = link(&projects);

    answer(
        &projects,
        &graph,
        &Question {
            project: project_id,
            path,
            symbol,
            direct: false,
        },
    )
    .expect("the question is answered")
    .possible
    .into_iter()
    .map(|possible| {
        let kind = match possible.end.kind {
            EndKind::Call { path: None, .. } => "a call made at run time",
            EndKind::Call { .. } => "a call that matched nothing",
            EndKind::ProcedureCall { name: None } => "a procedure run by a name from run time",
            EndKind::ProcedureCall { .. } => "a procedure call that matched nothing",
            EndKind::Route { .. }
            | EndKind::Procedure { .. }
            | EndKind::Dependency { .. }
            | EndKind::Publication { .. } => "another end",
        };

        (possible.end.place, kind, possible.unknown)
    })
    .collect()
}

/// The answer when the API's one route is changed, and so many places of a front end call it, and so
/// many calls of the front end are made at run time.
fn cut_at(affected: u32, unknown: u32, direct: bool) -> Answer {
    let api = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 1),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 2),
            ],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };
    let web = Facts::default();
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Map"), 2);
    let graph = Graph {
        ends: iter::once(End {
            place: map.clone(),
            kind: EndKind::Route {
                method: Method::Any,
                path: None,
            },
        })
        .chain((1..=unknown).map(|line| End {
            place: place("acme/web", "src/unknown.ts", Some("send"), line),
            kind: EndKind::Call {
                method: Method::Any,
                path: None,
                same_origin: false,
            },
        }))
        .collect(),
        links: (1..=affected)
            .map(|line| Link {
                from: place("acme/web", "src/calls.ts", Some(format!("call{line}").as_str()), line),
                to: map.clone(),
                kind: LinkKind::Http,
                state: State::Exact,
            })
            .collect(),
        unmatched: Vec::new(),
    };

    answer(
        &projects,
        &graph,
        &Question {
            project: "acme/api",
            path: "Routes.cs",
            symbol: None,
            direct,
        },
    )
    .expect("the question is answered")
}

#[test]
fn a_changed_procedure_lists_the_procedure_and_http_calls_not_yet_reached_that_may_reach_it() {
    let repository = |member: &str, line: u32| {
        place(
            "acme/api",
            "Items/ItemRepository.cs",
            Some(format!("Acme.Api.Items.ItemRepository.{member}").as_str()),
            line,
        )
    };
    let save = |line: u32| place("acme/web", "src/client.ts", Some("save"), line);

    // The calls in `GetItem` and `load`, which the change reaches, are left out.
    assert_eq!(
        possible("acme/db", "dbo/get_item.sql", None),
        vec![
            (
                repository("Run", 16),
                "a procedure run by a name from run time",
                Vec::new()
            ),
            (
                repository("Find", 21),
                "a procedure call that matched nothing",
                Vec::new()
            ),
            (save(9), "a call made at run time", Vec::new()),
            (save(10), "a call that matched nothing", vec!["acme/legacy".to_owned()]),
        ]
    );
}

#[test]
fn a_changed_route_lists_only_the_http_calls_and_a_change_to_neither_lists_none() {
    let save = |line: u32| place("acme/web", "src/client.ts", Some("save"), line);

    assert_eq!(
        possible("acme/api", "Items/Endpoints.cs", Some("Endpoints.Map")),
        vec![
            (save(9), "a call made at run time", Vec::new()),
            (save(10), "a call that matched nothing", vec!["acme/legacy".to_owned()]),
        ]
    );
    assert_eq!(
        possible("acme/api", "Items/ItemRepository.cs", Some("ItemRepository.Run")),
        Vec::new()
    );
}

#[test]
fn an_answer_is_cut_at_500_places_keeping_the_affected_ones_first() {
    let lines = |answer: &Answer| {
        (
            answer.affected.last().map(|affected| affected.place.line),
            answer
                .possible
                .iter()
                .map(|possible| possible.end.place.line)
                .collect::<Vec<_>>(),
        )
    };

    let answer = cut_at(498, 4, false);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            498,
            2,
            &Some(Cut {
                affected: 0,
                possible: 2,
                direct: 0
            })
        )
    );
    assert_eq!(lines(&answer), (Some(498), vec![1, 2]));

    let answer = cut_at(501, 3, false);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            500,
            0,
            &Some(Cut {
                affected: 1,
                possible: 3,
                direct: 1
            })
        )
    );
    assert_eq!(lines(&answer), (Some(500), Vec::new()));

    let answer = cut_at(497, 3, false);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (497, 3, &None)
    );
}

/// What changing the route `Map` affects in a front end whose `src/z.ts` declares `near` exports, each of
/// which calls it by an exact link; whose `src/y.ts`'s `maybe` calls it by an ambiguous link, when `maybe`
/// is set; and whose `src/a.ts` declares `far` exports, each of which uses `src/z.ts`'s first export. The
/// places nearest the change sort last. Only the direct uses are asked for when `direct` is set.
fn nearest(near: u32, maybe: bool, far: u32, direct: bool) -> Answer {
    let api = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 1),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 2),
            ],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: (1..=far).map(|line| export(&format!("far{line}"), line)).collect(),
                references: (1..=far)
                    .map(|line| Reference {
                        within: Some(format!("far{line}")),
                        to: resolved("near1", "near1"),
                        call: None,
                        line,
                        candidates: Vec::new(),
                    })
                    .collect(),
                ..file("src/a.ts")
            },
            File {
                declarations: (1..=near).map(|line| export(&format!("near{line}"), line)).collect(),
                ..file("src/z.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Map"), 2);
    let exact = (1..=near).map(|line| Link {
        from: place("acme/web", "src/z.ts", Some(format!("near{line}").as_str()), line),
        to: map.clone(),
        kind: LinkKind::Http,
        state: State::Exact,
    });
    let ambiguous = maybe.then(|| Link {
        from: place("acme/web", "src/y.ts", Some("maybe"), 1),
        to: map.clone(),
        kind: LinkKind::Http,
        state: State::Ambiguous {
            others: vec![place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Other"), 3)],
        },
    });
    let graph = Graph {
        ends: Vec::new(),
        links: exact.chain(ambiguous).collect(),
        unmatched: Vec::new(),
    };

    answer(
        &projects,
        &graph,
        &Question {
            project: "acme/api",
            path: "Routes.cs",
            symbol: Some("Routes.Map"),
            direct,
        },
    )
    .expect("the question is answered")
}

/// The symbols of an answer's affected places, in its order.
fn symbols(answer: &Answer) -> Vec<&str> {
    answer
        .affected
        .iter()
        .filter_map(|affected| affected.place.symbol.as_deref())
        .collect()
}

#[test]
fn a_cut_keeps_the_places_nearest_the_change_and_lists_them_in_their_order() {
    let answer = nearest(1, false, 500, false);
    let kept = symbols(&answer);

    // Of the places two steps away, the last in order is the one left out.
    assert_eq!(
        answer.cut,
        Some(Cut {
            affected: 1,
            possible: 0,
            direct: 0
        })
    );
    assert_eq!(kept.len(), 500);
    assert_eq!((kept[0], kept[498], kept[499]), ("far1", "far499", "near1"));
}

#[test]
fn a_cut_drops_an_uncertain_place_near_the_change_before_a_certain_one_farther_away() {
    let answer = nearest(499, true, 1, false);
    let kept = symbols(&answer);

    assert_eq!(
        answer.cut,
        Some(Cut {
            affected: 1,
            possible: 0,
            direct: 1
        })
    );
    assert!(kept.contains(&"far1"), "{kept:?}");
    assert!(!kept.contains(&"maybe"), "{kept:?}");
}

#[test]
fn every_direct_use_is_listed_uncut_and_nothing_farther() {
    let answer = nearest(600, false, 3, true);
    let kept = symbols(&answer);

    assert_eq!(answer.cut, None);
    assert_eq!(kept.len(), 600);
    assert!(kept.iter().all(|symbol| symbol.starts_with("near")), "{kept:?}");
}

#[test]
fn asked_for_the_direct_uses_the_places_that_may_be_affected_have_the_limit_to_themselves() {
    let answer = cut_at(600, 501, true);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            600,
            500,
            &Some(Cut {
                affected: 0,
                possible: 1,
                direct: 0
            })
        )
    );
}

#[test]
fn a_cut_counts_a_certain_place_an_uncertain_chain_of_length_1_reaches_as_a_direct_use() {
    let certain = |line: u32, shown: usize, nearest: usize| {
        (
            shown,
            nearest,
            Affected {
                place: place("acme/web", "src/z.ts", Some(format!("use{line}").as_str()), line),
                chain: Vec::new(),
                ambiguous: false,
            },
        )
    };
    // The last place is shown at its exact chain of length 2, and an ambiguous link reaches it at 1.
    let affected = (1..=500)
        .map(|line| certain(line, 1, 1))
        .chain(iter::once(certain(501, 2, 1)))
        .collect();

    let (kept, left_out) = cut(affected, &mut Vec::new(), false);

    assert_eq!(kept.len(), 500);
    assert_eq!(
        left_out,
        Some(Cut {
            affected: 1,
            possible: 0,
            direct: 1
        })
    );
}

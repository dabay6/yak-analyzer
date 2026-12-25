//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, what only an ambiguous link reaches, the one package a place is part of, and the
//! direct uses alone (yak-graph spec IMP-1, IMP-3, IMP-4, IMP-7, TEST-7; impact closeness spec DIRECT-2,
//! PROOF-6).

// cspell:ignore destructures

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Dependency, Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type, unresolved};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

/// A use of a symbol, in the symbol of the full name given or outside every symbol.
fn reference(within: Option<&str>, to: Target, line: u32) -> Reference {
    Reference {
        within: within.map(str::to_owned),
        to,
        call: None,
        line,
        candidates: Vec::new(),
    }
}

/// What the type or member of the full name given implements, extends or overrides.
fn relation(from: &str, to: Target) -> Relation {
    Relation {
        from: from.to_owned(),
        to,
        arguments: Vec::new(),
    }
}

/// An exact link of the kind given, from the place that depends to the place it depends on.
fn link(from: Place, to: Place, kind: LinkKind) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Exact,
    }
}

/// A graph of the links given, with no ends.
fn graph(links: Vec<Link>) -> Graph {
    Graph {
        ends: Vec::new(),
        links,
        unmatched: Vec::new(),
    }
}

/// How an exact link of the kind given reaches a place.
fn by(kind: LinkKind) -> How {
    How::Link {
        kind,
        state: State::Exact,
    }
}

/// How a place that uses the interface or base member of the full name given, by a use or an exact link,
/// is reached from a member that implements or overrides it.
fn through(member: &str) -> How {
    How::Through {
        member: member.to_owned(),
        ambiguous: false,
    }
}

/// What changing a project's file, or a symbol in it, affects.
fn ask(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: Option<&str>) -> Answer {
    answer(
        projects,
        graph,
        &Question {
            project,
            path,
            symbol,
            direct: false,
        },
    )
    .expect("the question is answered")
}

/// The direct uses of a change to a project's symbol, its places affected.
fn direct_uses(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: &str) -> Vec<Affected> {
    answer(
        projects,
        graph,
        &Question {
            project,
            path,
            symbol: Some(symbol),
            direct: true,
        },
    )
    .expect("the question is answered")
    .affected
}

/// A chain with one more step: the place given, reached as given from the chain's last place.
fn then<'p>(chain: &[(&'p Place, How)], place: &'p Place, how: How) -> Vec<(&'p Place, How)> {
    let mut longer = chain.to_vec();

    longer.push((place, how));
    longer
}

/// A place reached by the chain given, each place with how it was reached from the one before, the first
/// a changed place.
fn reached(chain: &[(&Place, How)], ambiguous: bool) -> Affected {
    let chain: Vec<Step> = chain
        .iter()
        .map(|(place, how)| Step {
            place: (*place).clone(),
            how: how.clone(),
        })
        .collect();

    Affected {
        place: chain.last().expect("a chain has a step").place.clone(),
        chain,
        ambiguous,
    }
}

/// An API whose endpoint sends a message to a handler, which runs the repository's method through its
/// interface.
fn chain_api() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemEndpoint", 6),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemEndpoint", "Map", 8),
                ],
                ..file("Items/GetItemEndpoint.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemHandler", 7),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemHandler", "Handle", 12),
                ],
                references: vec![reference(
                    Some("Acme.Api.Items.GetItemHandler.Handle"),
                    resolved("repository.GetItem", "Acme.Api.Items.IItemRepository.GetItem"),
                    14,
                )],
                ..file("Items/GetItemHandler.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "IItemRepository", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.IItemRepository", "GetItem", 5),
                ],
                ..file("Items/IItemRepository.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemRepository", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "GetItem", 9),
                ],
                relations: vec![
                    relation(
                        "Acme.Api.Items.ItemRepository",
                        resolved("IItemRepository", "Acme.Api.Items.IItemRepository"),
                    ),
                    relation(
                        "Acme.Api.Items.ItemRepository.GetItem",
                        resolved("GetItem", "Acme.Api.Items.IItemRepository.GetItem"),
                    ),
                ],
                ..file("Items/ItemRepository.cs")
            },
        ],
        ..Facts::default()
    }
}

/// A front end whose route constant one file's export uses, and another file's top-level code.
fn chain_web() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![export("Uri", 1)],
                ..file("src/api/uri.ts")
            },
            File {
                declarations: vec![export("loadItem", 3)],
                references: vec![reference(Some("loadItem"), resolved("Uri", "Uri"), 5)],
                ..file("src/items/load.ts")
            },
            File {
                references: vec![reference(None, resolved("Uri", "Uri"), 2)],
                ..file("src/items/view.tsx")
            },
        ],
        ..Facts::default()
    }
}

#[test]
fn a_procedure_reaches_the_front_end_through_the_api_each_step_named() {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let (api, web) = (chain_api(), chain_web());
    let projects = [
        project("acme/db", &[], &database),
        project("acme/api", &[], &api),
        project("acme/web", &[], &web),
    ];
    let get_item = place("acme/db", "dbo/get_item.sql", Some("dbo.get_item"), 1);
    let repository = place(
        "acme/api",
        "Items/ItemRepository.cs",
        Some("Acme.Api.Items.ItemRepository.GetItem"),
        9,
    );
    let handler = place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler"),
        7,
    );
    let handle = place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler.Handle"),
        12,
    );
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let uri = place("acme/web", "src/api/uri.ts", Some("Uri"), 1);
    let load = place("acme/web", "src/items/load.ts", Some("loadItem"), 3);
    let view = place("acme/web", "src/items/view.tsx", None, 0);
    // A link's places are where its ends are; the answer holds each symbol at its declaration.
    let links = graph(vec![
        link(
            Place {
                line: 10,
                ..repository.clone()
            },
            get_item.clone(),
            LinkKind::Procedure,
        ),
        link(Place { line: 9, ..map.clone() }, handler, LinkKind::Dispatch),
        link(Place { line: 9, ..map.clone() }, handle.clone(), LinkKind::Dispatch),
        link(
            Place { line: 2, ..uri.clone() },
            Place { line: 9, ..map.clone() },
            LinkKind::Http,
        ),
    ]);
    let answer = ask(&projects, &links, "acme/db", "dbo/get_item.sql", None);
    let to_map = [
        (&get_item, How::Changed),
        (&repository, by(LinkKind::Procedure)),
        (&handle, through("Acme.Api.Items.IItemRepository.GetItem")),
        (&map, by(LinkKind::Dispatch)),
    ];
    let to_uri = then(&to_map, &uri, by(LinkKind::Http));

    assert_eq!(
        answer.changed,
        vec![place("acme/db", "dbo/get_item.sql", None, 0), get_item.clone()]
    );
    assert_eq!(
        answer.affected,
        vec![
            reached(&to_map, false),
            reached(&to_map[..3], false),
            reached(&to_map[..2], false),
            reached(&to_uri, false),
            reached(&then(&to_uri, &load, How::Reference), false),
            reached(&then(&to_uri, &view, How::Reference), false),
        ]
    );
}

#[test]
fn an_interface_reaches_its_implementations_and_an_implementation_what_uses_the_interface() {
    let api = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Store", "IStore", 3),
                    declared(SymbolKind::Member, "Acme.Store.IStore", "Save", 5),
                ],
                ..file("IStore.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Saver", 2),
                    declared(SymbolKind::Member, "Acme.Store.Saver", "Run", 6),
                ],
                references: vec![reference(
                    Some("Acme.Store.Saver.Run"),
                    resolved("store.Save", "Acme.Store.IStore.Save"),
                    8,
                )],
                ..file("Saver.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Store", 4),
                    declared(SymbolKind::Member, "Acme.Store.Store", "Save", 8),
                ],
                relations: vec![
                    relation("Acme.Store.Store", resolved("IStore", "Acme.Store.IStore")),
                    relation("Acme.Store.Store.Save", resolved("Save", "Acme.Store.IStore.Save")),
                ],
                ..file("Store.cs")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api)];
    let none = graph(Vec::new());
    let interface = place("acme/api", "IStore.cs", Some("Acme.Store.IStore"), 3);
    let save = place("acme/api", "IStore.cs", Some("Acme.Store.IStore.Save"), 5);
    let run = place("acme/api", "Saver.cs", Some("Acme.Store.Saver.Run"), 6);
    let store = place("acme/api", "Store.cs", Some("Acme.Store.Store"), 4);
    let saved = place("acme/api", "Store.cs", Some("Acme.Store.Store.Save"), 8);

    // The type that uses the interface is not reached through its member.
    assert_eq!(
        ask(&projects, &none, "acme/api", "IStore.cs", Some("IStore")).affected,
        vec![
            reached(&[(&save, How::Changed), (&run, How::Reference)], false),
            reached(&[(&interface, How::Changed), (&store, How::Implements)], false),
            reached(&[(&save, How::Changed), (&saved, How::Implements)], false),
        ]
    );
    // The implementing member reaches what uses the interface's member, and neither the interface nor its
    // own type.
    assert_eq!(
        ask(&projects, &none, "acme/api", "Store.cs", Some("Store.Save")).affected,
        vec![reached(
            &[(&saved, How::Changed), (&run, through("Acme.Store.IStore.Save"))],
            false
        )]
    );
}

#[test]
fn a_place_is_reached_once_at_its_shortest_chain_and_the_first_of_those_in_order() {
    let uses = |name: &str, line: u32, used: &[&str]| File {
        declarations: vec![export(name, line)],
        references: used
            .iter()
            .zip(2..)
            .map(|(used, line)| reference(Some(name), resolved(used, used), line))
            .collect(),
        ..file(&format!("src/{name}.ts"))
    };
    // `a` uses `e`, which uses `a`, so the walk comes back to a changed place.
    let web = Facts {
        files: vec![
            uses("a", 1, &["e"]),
            uses("b", 1, &["a"]),
            uses("c", 1, &["a"]),
            uses("d", 1, &["c", "b"]),
            uses("e", 1, &["d", "a"]),
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let at = |name: &str| place("acme/web", &format!("src/{name}.ts"), Some(name), 1);
    let (at_a, at_b, at_c, at_d, at_e) = (at("a"), at("b"), at("c"), at("d"), at("e"));

    assert_eq!(
        ask(&projects, &graph(Vec::new()), "acme/web", "src/a.ts", None).affected,
        vec![
            reached(&[(&at_a, How::Changed), (&at_b, How::Reference)], false),
            reached(&[(&at_a, How::Changed), (&at_c, How::Reference)], false),
            reached(
                &[(&at_a, How::Changed), (&at_b, How::Reference), (&at_d, How::Reference)],
                false
            ),
            reached(&[(&at_a, How::Changed), (&at_e, How::Reference)], false),
        ]
    );
}

#[test]
fn a_place_shows_its_chain_shortest_by_the_steps_that_count() {
    // `Uri` holds `Uri.billing`. `pay` uses `Uri`, and `a`, which uses `Uri.billing`: both of `pay`'s
    // chains have three steps, but in the one through `Uri` the step onto the object does not count.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("a", 1)],
                references: vec![reference(Some("a"), resolved("Uri.billing", "Uri.billing"), 2)],
                ..file("src/a.ts")
            },
            File {
                declarations: vec![export("pay", 1)],
                references: vec![
                    reference(Some("pay"), resolved("a", "a"), 2),
                    reference(Some("pay"), resolved("Uri", "Uri"), 3),
                ],
                ..file("src/pay.ts")
            },
            File {
                declarations: vec![export("Uri", 1), declared(SymbolKind::Member, "Uri", "billing", 2)],
                references: vec![reference(Some("Uri"), resolved("Uri.billing", "Uri.billing"), 2)],
                ..file("src/uri.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let billing = place("acme/web", "src/uri.ts", Some("Uri.billing"), 2);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let a = place("acme/web", "src/a.ts", Some("a"), 1);
    let pay = place("acme/web", "src/pay.ts", Some("pay"), 1);
    let to_uri = [(&billing, How::Changed), (&uri, How::Reference)];

    assert_eq!(
        ask(
            &projects,
            &graph(Vec::new()),
            "acme/web",
            "src/uri.ts",
            Some("Uri.billing")
        )
        .affected,
        vec![
            reached(&[(&billing, How::Changed), (&a, How::Reference)], false),
            reached(&then(&to_uri, &pay, How::Reference), false),
            reached(&to_uri, false),
        ]
    );
}

#[test]
fn a_place_reached_only_through_an_ambiguous_link_is_marked_and_one_an_exact_chain_reaches_is_not() {
    let api = |namespace: &str| Facts {
        files: vec![File {
            declarations: vec![
                top_type(namespace, "Items", 2),
                declared(SymbolKind::Member, &format!("{namespace}.Items"), "Map", 4),
            ],
            ..file("Items.cs")
        }],
        ..Facts::default()
    };
    let (ours, theirs) = (api("Acme.Api"), api("Acme.Other"));
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Orders", 1)],
                ..file("src/orders.ts")
            },
            File {
                declarations: vec![export("Uri", 1)],
                ..file("src/uri.ts")
            },
            File {
                declarations: vec![export("x", 1)],
                references: vec![
                    reference(Some("x"), resolved("Uri", "Uri"), 2),
                    reference(Some("x"), resolved("y", "y"), 3),
                ],
                ..file("src/x.ts")
            },
            File {
                declarations: vec![export("y", 1)],
                references: vec![reference(Some("y"), resolved("Orders", "Orders"), 2)],
                ..file("src/y.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [
        project("acme/api", &[], &ours),
        project("acme/other", &[], &theirs),
        project("acme/web", &[], &web),
    ];
    let map = place("acme/api", "Items.cs", Some("Acme.Api.Items.Map"), 4);
    let other = place("acme/other", "Items.cs", Some("Acme.Other.Items.Map"), 4);
    let orders = place("acme/web", "src/orders.ts", Some("Orders"), 1);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let x = place("acme/web", "src/x.ts", Some("x"), 1);
    let y = place("acme/web", "src/y.ts", Some("y"), 1);
    let ambiguous = |others: &Place| State::Ambiguous {
        others: vec![others.clone()],
    };
    let links = graph(vec![
        Link {
            state: ambiguous(&other),
            ..link(uri.clone(), map.clone(), LinkKind::Http)
        },
        Link {
            state: ambiguous(&map),
            ..link(uri.clone(), other.clone(), LinkKind::Http)
        },
        link(orders.clone(), map.clone(), LinkKind::Http),
    ]);
    let through_orders = [
        (&map, How::Changed),
        (&orders, by(LinkKind::Http)),
        (&y, How::Reference),
    ];

    assert_eq!(
        ask(&projects, &links, "acme/api", "Items.cs", Some("Items.Map")).affected,
        vec![
            reached(&through_orders[..2], false),
            reached(
                &[
                    (&map, How::Changed),
                    (
                        &uri,
                        How::Link {
                            kind: LinkKind::Http,
                            state: ambiguous(&other)
                        }
                    )
                ],
                true
            ),
            reached(&then(&through_orders, &x, How::Reference), false),
            reached(&through_orders, false),
        ]
    );
}

#[test]
fn a_package_is_affected_by_every_place_of_the_project_that_publishes_it() {
    let ui = Facts {
        files: vec![
            File {
                declarations: vec![export("Button", 1)],
                ..file("src/button.ts")
            },
            File {
                declarations: vec![export("theme", 1)],
                ..file("src/theme.ts")
            },
        ],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("dark", 3)],
                ..file("src/dark.ts")
            },
            File {
                declarations: vec![export("View", 2)],
                ..file("src/view.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/ui", &[], &ui), project("acme/web", &[], &web)];
    let button = place("acme/ui", "src/button.ts", Some("Button"), 1);
    let changed = place("acme/ui", "src/button.ts", None, 0);
    let published = place("acme/ui", "package.json", None, 0);
    let depends = place("acme/web", "package.json", None, 0);
    let dark = place("acme/web", "src/dark.ts", Some("dark"), 3);
    let view = place("acme/web", "src/view.ts", Some("View"), 2);
    let package = || {
        by(LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: Some("1.2.0".to_owned()),
        })
    };
    let package_link = |from: Place, to: Place| Link {
        from,
        to,
        kind: LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: Some("1.2.0".to_owned()),
        },
        state: State::Exact,
    };
    // The dependency and the reference that lands on the package as a whole link to the publication's
    // place; the reference that lands on `Button` links to it.
    let links = Graph {
        ends: vec![End {
            place: place("acme/ui", "package.json", None, 2),
            kind: EndKind::Publication {
                ecosystem: Ecosystem::Npm,
                name: "@acme/ui".to_owned(),
                version: Some("1.2.0".to_owned()),
            },
        }],
        links: vec![
            package_link(
                place("acme/web", "package.json", None, 12),
                place("acme/ui", "package.json", None, 2),
            ),
            package_link(
                place("acme/web", "src/dark.ts", Some("dark"), 4),
                place("acme/ui", "package.json", None, 2),
            ),
            package_link(
                place("acme/web", "src/view.ts", Some("View"), 4),
                place("acme/ui", "src/button.ts", Some("Button"), 1),
            ),
        ],
        unmatched: Vec::new(),
    };
    let to_package = [(&changed, How::Changed), (&published, How::Published)];

    assert_eq!(
        ask(&projects, &links, "acme/ui", "src/button.ts", None).affected,
        vec![
            reached(&to_package, false),
            reached(&then(&to_package, &depends, package()), false),
            reached(&then(&to_package, &dark, package()), false),
            reached(&[(&button, How::Changed), (&view, package())], false),
        ]
    );
}

/// The publication end of a package of the ecosystem and name given, which the file given publishes.
fn publication(project: &str, file: &str, ecosystem: Ecosystem, name: &str) -> End {
    End {
        place: place(project, file, None, 2),
        kind: EndKind::Publication {
            ecosystem,
            name: name.to_owned(),
            version: Some("1.0.0".to_owned()),
        },
    }
}

/// A package of the ecosystem and name given that the file given depends on.
fn dependency(file: &str, ecosystem: Ecosystem, name: &str) -> Dependency {
    Dependency {
        ecosystem,
        name: name.to_owned(),
        range: Some("1.0.0".to_owned()),
        file: file.to_owned(),
        line: 4,
    }
}

/// The places of the packages a change to the file given reaches, in the order of their places.
fn packages_reached(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str) -> Vec<Place> {
    ask(projects, graph, project, path, None)
        .affected
        .into_iter()
        .filter(|affected| {
            matches!(
                affected.chain.last(),
                Some(Step {
                    how: How::Published,
                    ..
                })
            )
        })
        .map(|affected| affected.place)
        .collect()
}

#[test]
fn a_change_reaches_only_the_package_of_the_workspace_folder_that_holds_its_file() {
    // A workspace whose root publishes a tool, with two published packages and a private one, which
    // the reader knows of by its dependency.
    let shop = Facts {
        files: vec![
            file("packages/a/src/a.ts"),
            file("packages/b/src/b.ts"),
            file("packages/c/src/c.ts"),
            file("tools/run.ts"),
        ],
        dependencies: vec![dependency("packages/c/package.json", Ecosystem::Npm, "@x/a")],
        ..Facts::default()
    };
    let projects = [project("acme/shop", &[], &shop)];
    let graph = Graph {
        ends: vec![
            publication("acme/shop", "package.json", Ecosystem::Npm, "@x/tools"),
            publication("acme/shop", "packages/a/package.json", Ecosystem::Npm, "@x/a"),
            publication("acme/shop", "packages/b/package.json", Ecosystem::Npm, "@x/b"),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "packages/a/src/a.ts"),
        vec![place("acme/shop", "packages/a/package.json", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "tools/run.ts"),
        vec![place("acme/shop", "package.json", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/shop", "packages/c/src/c.ts"),
        Vec::new()
    );
}

#[test]
fn a_change_reaches_only_the_package_of_the_csharp_project_whose_folder_holds_its_file() {
    // Two C# projects that publish, and a test project under one of them, which publishes nothing and
    // is known by its package reference.
    let services = Facts {
        files: vec![
            file("Orders/Place.cs"),
            file("Orders/Tests/PlaceTests.cs"),
            file("Billing/Charge.cs"),
        ],
        dependencies: vec![dependency(
            "Orders/Tests/Tests.csproj",
            Ecosystem::NuGet,
            "Acme.Testing",
        )],
        ..Facts::default()
    };
    let projects = [project("acme/services", &[], &services)];
    let graph = Graph {
        ends: vec![
            publication("acme/services", "Orders/Orders.csproj", Ecosystem::NuGet, "Acme.Orders"),
            publication(
                "acme/services",
                "Billing/Billing.csproj",
                Ecosystem::NuGet,
                "Acme.Billing",
            ),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/services", "Orders/Place.cs"),
        vec![place("acme/services", "Orders/Orders.csproj", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/services", "Orders/Tests/PlaceTests.cs"),
        Vec::new()
    );
}

#[test]
fn a_change_to_a_python_file_reaches_the_python_package_of_its_project_and_not_its_npm_package() {
    let app = Facts {
        files: vec![file("src/shared/models.py"), file("web/main.ts")],
        ..Facts::default()
    };
    let projects = [project("acme/app", &[], &app)];
    let graph = Graph {
        ends: vec![
            publication("acme/app", "pyproject.toml", Ecosystem::Python, "acme-shared"),
            publication("acme/app", "package.json", Ecosystem::Npm, "@acme/web"),
        ],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "src/shared/models.py"),
        vec![place("acme/app", "pyproject.toml", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "web/main.ts"),
        vec![place("acme/app", "package.json", None, 0)]
    );
}

#[test]
fn a_requirements_file_does_not_shadow_the_python_package_and_a_change_to_one_reaches_it() {
    let app = Facts {
        files: vec![file("src/shared/models.py"), file("src/requirements.txt")],
        dependencies: vec![dependency("src/requirements.txt", Ecosystem::Python, "flask")],
        ..Facts::default()
    };
    let projects = [project("acme/app", &[], &app)];
    let graph = Graph {
        ends: vec![publication(
            "acme/app",
            "pyproject.toml",
            Ecosystem::Python,
            "acme-shared",
        )],
        links: Vec::new(),
        unmatched: Vec::new(),
    };

    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "src/shared/models.py"),
        vec![place("acme/app", "pyproject.toml", None, 0)]
    );
    assert_eq!(
        packages_reached(&projects, &graph, "acme/app", "src/requirements.txt"),
        vec![place("acme/app", "pyproject.toml", None, 0)]
    );
}

#[test]
fn a_link_to_an_export_reaches_from_its_own_file_and_not_from_another_file_exporting_its_name() {
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Button", 2)],
                ..file("src/index.ts")
            },
            File {
                declarations: vec![export("Button", 4)],
                ..file("src/button.ts")
            },
            file("src/app.ts"),
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let button = place("acme/web", "src/button.ts", Some("Button"), 4);
    let app = place("acme/web", "src/app.ts", None, 0);
    let links = graph(vec![link(
        Place { line: 3, ..app.clone() },
        Place {
            line: 5,
            ..button.clone()
        },
        LinkKind::Http,
    )]);

    assert_eq!(
        ask(&projects, &links, "acme/web", "src/button.ts", Some("Button")).affected,
        vec![reached(&[(&button, How::Changed), (&app, by(LinkKind::Http))], false)]
    );
    assert_eq!(
        ask(&projects, &links, "acme/web", "src/index.ts", Some("Button")).affected,
        Vec::new()
    );
}

#[test]
fn a_use_of_a_packages_symbol_is_not_followed_to_the_projects_own_symbol_of_its_name() {
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Button", 2)],
                ..file("src/button.ts")
            },
            File {
                references: vec![reference(
                    None,
                    Target {
                        package: Some("@acme/ui".to_owned()),
                        ..resolved("Button", "Button")
                    },
                    4,
                )],
                ..file("src/app.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];

    assert_eq!(
        ask(
            &projects,
            &graph(Vec::new()),
            "acme/web",
            "src/button.ts",
            Some("Button")
        )
        .affected,
        Vec::new()
    );
}

/// A library with an interface and a type that implements it, its member implementing the interface's.
fn store_library() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Store", "IStore", 3),
                    declared(SymbolKind::Member, "Acme.Store.IStore", "Save", 5),
                ],
                ..file("IStore.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Store", 4),
                    declared(SymbolKind::Member, "Acme.Store.Store", "Save", 8),
                ],
                relations: vec![
                    relation("Acme.Store.Store", resolved("IStore", "Acme.Store.IStore")),
                    relation("Acme.Store.Store.Save", resolved("Save", "Acme.Store.IStore.Save")),
                ],
                ..file("Store.cs")
            },
        ],
        ..Facts::default()
    }
}

/// A consumer of the library, whose method uses the interface's member.
fn store_consumer() -> Facts {
    Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.App", "Saver", 2),
                declared(SymbolKind::Member, "Acme.App.Saver", "Run", 6),
            ],
            ..file("Saver.cs")
        }],
        ..Facts::default()
    }
}

/// What changing the library's implementing member affects, when the consumer's use of the interface's
/// member lands on it through a package link in the state given.
fn store_change(state: State) -> Vec<Affected> {
    let (store, app) = (store_library(), store_consumer());
    let projects = [project("acme/app", &[], &app), project("acme/store", &[], &store)];
    let links = graph(vec![Link {
        from: place("acme/app", "Saver.cs", Some("Acme.App.Saver.Run"), 8),
        to: place("acme/store", "IStore.cs", Some("Acme.Store.IStore.Save"), 5),
        kind: LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: Some("1.2.0".to_owned()),
        },
        state,
    }]);

    ask(&projects, &links, "acme/store", "Store.cs", Some("Store.Save")).affected
}

#[test]
fn an_implementation_reaches_what_uses_the_interface_from_another_project_through_a_package() {
    let saved = place("acme/store", "Store.cs", Some("Acme.Store.Store.Save"), 8);
    let run = place("acme/app", "Saver.cs", Some("Acme.App.Saver.Run"), 6);

    assert_eq!(
        store_change(State::Exact),
        vec![reached(
            &[(&saved, How::Changed), (&run, through("Acme.Store.IStore.Save"))],
            false
        )]
    );
}

#[test]
fn a_use_of_the_interface_through_an_ambiguous_link_is_reached_from_an_implementation_as_ambiguous() {
    let saved = place("acme/store", "Store.cs", Some("Acme.Store.Store.Save"), 8);
    let run = place("acme/app", "Saver.cs", Some("Acme.App.Saver.Run"), 6);
    let ambiguous = How::Through {
        member: "Acme.Store.IStore.Save".to_owned(),
        ambiguous: true,
    };

    assert_eq!(
        store_change(State::Ambiguous {
            others: vec![place("acme/other", "IStore.cs", Some("Acme.Store.IStore.Save"), 5)],
        }),
        vec![reached(&[(&saved, How::Changed), (&run, ambiguous)], true)]
    );
}

#[test]
fn a_use_with_several_candidates_reaches_each_as_ambiguous_naming_the_others() {
    let candidates = |within: &str, line: u32, names: &[&str]| Reference {
        candidates: names.iter().map(|name| (*name).to_owned()).collect(),
        ..reference(Some(within), unresolved("save", &[]), line)
    };
    let app = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("app.models", "Base", 1),
                    declared(SymbolKind::Member, "app.models.Base", "save", 2),
                    top_type("app.models", "A", 4),
                    declared(SymbolKind::Member, "app.models.A", "save", 5),
                    top_type("app.models", "B", 7),
                    declared(SymbolKind::Member, "app.models.B", "save", 8),
                ],
                relations: vec![relation("app.models.A.save", resolved("save", "app.models.Base.save"))],
                ..file("app/models.py")
            },
            File {
                declarations: vec![
                    declared(SymbolKind::Function, "app.jobs", "run", 3),
                    declared(SymbolKind::Function, "app.jobs", "other", 7),
                ],
                references: vec![
                    candidates("app.jobs.run", 4, &["app.models.A.save", "app.models.B.save"]),
                    candidates("app.jobs.other", 8, &["app.models.Base.save"]),
                ],
                ..file("app/jobs.py")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/app", &[], &app)];
    let none = graph(Vec::new());
    let saved = place("acme/app", "app/models.py", Some("app.models.A.save"), 5);
    let run = place("acme/app", "app/jobs.py", Some("app.jobs.run"), 3);
    let other = place("acme/app", "app/jobs.py", Some("app.jobs.other"), 7);

    assert_eq!(
        ask(&projects, &none, "acme/app", "app/models.py", Some("A.save")).affected,
        vec![
            reached(
                &[
                    (&saved, How::Changed),
                    (
                        &run,
                        How::Candidate {
                            others: vec![place("acme/app", "app/models.py", Some("app.models.B.save"), 8)],
                        }
                    )
                ],
                true
            ),
            reached(
                &[
                    (&saved, How::Changed),
                    (
                        &other,
                        How::Through {
                            member: "app.models.Base.save".to_owned(),
                            ambiguous: true,
                        }
                    )
                ],
                true
            ),
        ]
    );
}

#[test]
fn a_use_of_an_export_several_other_files_declare_depends_on_each_of_them() {
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Button", 2)],
                ..file("src/index.ts")
            },
            File {
                declarations: vec![export("Button", 4)],
                ..file("src/button.ts")
            },
            File {
                references: vec![reference(None, resolved("Button", "Button"), 3)],
                ..file("src/app.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let none = graph(Vec::new());
    let app = place("acme/web", "src/app.ts", None, 0);

    for (path, line) in [("src/button.ts", 4), ("src/index.ts", 2)] {
        let button = place("acme/web", path, Some("Button"), line);

        assert_eq!(
            ask(&projects, &none, "acme/web", path, Some("Button")).affected,
            vec![reached(&[(&button, How::Changed), (&app, How::Reference)], false)],
            "asking about {path}"
        );
    }
}

#[test]
fn the_direct_uses_hold_an_uncertain_one_marked_at_its_uncertain_chain_and_nothing_farther() {
    let api = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Items", 2),
                declared(SymbolKind::Member, "Acme.Api.Items", "Map", 4),
            ],
            ..file("Items.cs")
        }],
        ..Facts::default()
    };
    // `x` calls the route by an ambiguous link and uses `Orders`, which calls it by an exact one; `z` uses
    // `x`.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Orders", 1)],
                ..file("src/orders.ts")
            },
            File {
                declarations: vec![export("x", 1)],
                references: vec![reference(Some("x"), resolved("Orders", "Orders"), 2)],
                ..file("src/x.ts")
            },
            File {
                declarations: vec![export("z", 1)],
                references: vec![reference(Some("z"), resolved("x", "x"), 2)],
                ..file("src/z.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Items.cs", Some("Acme.Api.Items.Map"), 4);
    let orders = place("acme/web", "src/orders.ts", Some("Orders"), 1);
    let x = place("acme/web", "src/x.ts", Some("x"), 1);
    let maybe = State::Ambiguous {
        others: vec![place("acme/other", "Items.cs", Some("Acme.Other.Items.Map"), 4)],
    };
    let links = graph(vec![
        link(orders.clone(), map.clone(), LinkKind::Http),
        Link {
            state: maybe.clone(),
            ..link(x.clone(), map.clone(), LinkKind::Http)
        },
    ]);
    let to_orders = [(&map, How::Changed), (&orders, by(LinkKind::Http))];

    // Asked for everything, `x` is certain, two steps away.
    assert!(
        ask(&projects, &links, "acme/api", "Items.cs", Some("Items.Map"))
            .affected
            .contains(&reached(&then(&to_orders, &x, How::Reference), false))
    );
    assert_eq!(
        direct_uses(&projects, &links, "acme/api", "Items.cs", "Items.Map"),
        vec![
            reached(&to_orders, false),
            reached(
                &[
                    (&map, How::Changed),
                    (
                        &x,
                        How::Link {
                            kind: LinkKind::Http,
                            state: maybe
                        }
                    )
                ],
                true
            ),
        ]
    );
}

#[test]
fn a_reader_of_an_object_that_holds_the_member_changed_is_a_direct_use() {
    // `pick` destructures `Uri`, which holds `Uri.billing`, which holds `Uri.billing.run`; `deep` uses
    // `pick`.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("deep", 1)],
                references: vec![reference(Some("deep"), resolved("pick", "pick"), 2)],
                ..file("src/deep.ts")
            },
            File {
                declarations: vec![export("pick", 1)],
                references: vec![reference(Some("pick"), resolved("Uri", "Uri"), 2)],
                ..file("src/pick.ts")
            },
            File {
                declarations: vec![
                    export("Uri", 1),
                    declared(SymbolKind::Member, "Uri", "billing", 2),
                    declared(SymbolKind::Member, "Uri.billing", "run", 2),
                ],
                references: vec![
                    reference(Some("Uri"), resolved("Uri.billing", "Uri.billing"), 2),
                    reference(Some("Uri.billing"), resolved("Uri.billing.run", "Uri.billing.run"), 2),
                ],
                ..file("src/uri.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let run = place("acme/web", "src/uri.ts", Some("Uri.billing.run"), 2);
    let billing = place("acme/web", "src/uri.ts", Some("Uri.billing"), 2);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let pick = place("acme/web", "src/pick.ts", Some("pick"), 1);
    let to_uri = [(&run, How::Changed), (&billing, How::Reference), (&uri, How::Reference)];

    assert_eq!(
        direct_uses(
            &projects,
            &graph(Vec::new()),
            "acme/web",
            "src/uri.ts",
            "Uri.billing.run"
        ),
        vec![
            reached(&then(&to_uri, &pick, How::Reference), false),
            reached(&to_uri, false),
            reached(&to_uri[..2], false),
        ]
    );
}

#[test]
fn a_caller_of_a_member_implementing_the_interface_member_changed_is_a_direct_use() {
    let api = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Store", "Caller", 2),
                    declared(SymbolKind::Member, "Acme.Store.Caller", "Run", 4),
                ],
                references: vec![reference(
                    Some("Acme.Store.Caller.Run"),
                    resolved("store.Save", "Acme.Store.Store.Save"),
                    5,
                )],
                ..file("Caller.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "IStore", 3),
                    declared(SymbolKind::Member, "Acme.Store.IStore", "Save", 5),
                ],
                ..file("IStore.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Outer", 2),
                    declared(SymbolKind::Member, "Acme.Store.Outer", "Go", 4),
                ],
                references: vec![reference(
                    Some("Acme.Store.Outer.Go"),
                    resolved("caller.Run", "Acme.Store.Caller.Run"),
                    5,
                )],
                ..file("Outer.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Store", 4),
                    declared(SymbolKind::Member, "Acme.Store.Store", "Save", 8),
                ],
                relations: vec![
                    relation("Acme.Store.Store", resolved("IStore", "Acme.Store.IStore")),
                    relation("Acme.Store.Store.Save", resolved("Save", "Acme.Store.IStore.Save")),
                ],
                ..file("Store.cs")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api)];
    let save = place("acme/api", "IStore.cs", Some("Acme.Store.IStore.Save"), 5);
    let saved = place("acme/api", "Store.cs", Some("Acme.Store.Store.Save"), 8);
    let run = place("acme/api", "Caller.cs", Some("Acme.Store.Caller.Run"), 4);
    let to_saved = [(&save, How::Changed), (&saved, How::Implements)];

    assert_eq!(
        direct_uses(&projects, &graph(Vec::new()), "acme/api", "IStore.cs", "IStore.Save"),
        vec![
            reached(&then(&to_saved, &run, How::Reference), false),
            reached(&to_saved, false),
        ]
    );
}

#[test]
fn another_projects_use_of_the_package_as_a_whole_is_a_direct_use() {
    let ui = Facts {
        files: vec![File {
            declarations: vec![export("Button", 1)],
            ..file("src/button.ts")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("dark", 3)],
                ..file("src/dark.ts")
            },
            File {
                declarations: vec![export("deeper", 1)],
                references: vec![reference(Some("deeper"), resolved("dark", "dark"), 2)],
                ..file("src/deeper.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/ui", &[], &ui), project("acme/web", &[], &web)];
    let button = place("acme/ui", "src/button.ts", Some("Button"), 1);
    let published = place("acme/ui", "package.json", None, 0);
    let dark = place("acme/web", "src/dark.ts", Some("dark"), 3);
    let kind = LinkKind::Package {
        range: Some("^1.0.0".to_owned()),
        version: Some("1.2.0".to_owned()),
    };
    // `dark`'s import lands on the package as a whole.
    let links = Graph {
        ends: vec![publication("acme/ui", "package.json", Ecosystem::Npm, "@acme/ui")],
        links: vec![link(
            place("acme/web", "src/dark.ts", Some("dark"), 4),
            place("acme/ui", "package.json", None, 2),
            kind.clone(),
        )],
        unmatched: Vec::new(),
    };
    let to_package = [(&button, How::Changed), (&published, How::Published)];

    assert_eq!(
        direct_uses(&projects, &links, "acme/ui", "src/button.ts", "Button"),
        vec![
            reached(&to_package, false),
            reached(&then(&to_package, &dark, by(kind)), false),
        ]
    );
}

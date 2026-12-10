//! The package links between the projects of one store, and where a reference into a package lands
//! (yak-graph spec RULE-6, LINK-4, LINK-5, LINK-6, TEST-3).

use crate::facts::{Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, SymbolKind, Target};
use crate::hand_off::store::Supply;
use crate::linking::sample::{file, place, project, top_type, unresolved};
use crate::linking::{End, EndKind, Link, LinkKind, Place, Project, State, Unmatched, link};

/// A package a project publishes from its file and line.
fn published(ecosystem: Ecosystem, name: &str, version: &str, file: &str, line: u32) -> Published {
    Published {
        ecosystem,
        name: name.to_owned(),
        version: Some(version.to_owned()),
        file: file.to_owned(),
        line,
        entries: Vec::new(),
        modules: Vec::new(),
    }
}

/// A package a project depends on, from its file and line.
fn dependency(ecosystem: Ecosystem, name: &str, range: &str, file: &str, line: u32) -> Dependency {
    Dependency {
        ecosystem,
        name: name.to_owned(),
        range: Some(range.to_owned()),
        file: file.to_owned(),
        line,
    }
}

/// A package link with the range asked for and the version published.
fn package(range: &str, version: &str) -> LinkKind {
    LinkKind::Package {
        range: Some(range.to_owned()),
        version: Some(version.to_owned()),
    }
}

/// A front end that depends on the shared interface package and on a package from outside the store.
fn web() -> Facts {
    Facts {
        dependencies: vec![
            dependency(Ecosystem::Npm, "@acme/ui", "^1.2.0", "package.json", 12),
            dependency(Ecosystem::Npm, "react", "^19.0.0", "package.json", 13),
        ],
        ..Facts::default()
    }
}

/// A project that publishes the shared interface package.
fn ui(version: &str) -> Facts {
    Facts {
        published: vec![published(Ecosystem::Npm, "@acme/ui", version, "package.json", 2)],
        ..Facts::default()
    }
}

/// The place of a package a project's `package.json` names on the line given.
fn manifest(project: &str, line: u32) -> Place {
    place(project, "package.json", None, line)
}

#[test]
fn links_a_dependency_to_the_project_that_publishes_it_with_both_versions() {
    let (web, ui) = (web(), ui("1.4.0"));
    let graph = link(&[project("acme/web", &[], &web), project("acme/ui", &[], &ui)]);

    assert_eq!(
        graph.ends,
        vec![
            End {
                place: manifest("acme/ui", 2),
                kind: EndKind::Publication {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    version: Some("1.4.0".to_owned()),
                },
            },
            End {
                place: manifest("acme/web", 12),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    range: Some("^1.2.0".to_owned()),
                },
            },
            End {
                place: manifest("acme/web", 13),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "react".to_owned(),
                    range: Some("^19.0.0".to_owned()),
                },
            },
        ]
    );
    assert_eq!(
        graph.links,
        vec![Link {
            from: manifest("acme/web", 12),
            to: manifest("acme/ui", 2),
            kind: package("^1.2.0", "1.4.0"),
            state: State::Exact,
        }]
    );
    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: graph.ends[2].clone(),
            unknown: Vec::new(),
        }]
    );
}

#[test]
fn links_a_python_dependency_to_its_publisher_by_the_name_pep_503_normalises() {
    let app = Facts {
        dependencies: vec![
            dependency(Ecosystem::Python, "Acme_Shared.Models", ">=1.0", "requirements.txt", 3),
            // An npm package of the same name is another package.
            dependency(Ecosystem::Npm, "acme-shared-models", "^1.0.0", "package.json", 4),
        ],
        ..Facts::default()
    };
    let shared = Facts {
        published: vec![published(
            Ecosystem::Python,
            "acme--shared-models",
            "1.2.0",
            "pyproject.toml",
            2,
        )],
        ..Facts::default()
    };
    let graph = link(&[project("acme/app", &[], &app), project("acme/shared", &[], &shared)]);

    assert_eq!(
        graph.links,
        vec![Link {
            from: place("acme/app", "requirements.txt", None, 3),
            to: place("acme/shared", "pyproject.toml", None, 2),
            kind: package(">=1.0", "1.2.0"),
            state: State::Exact,
        }]
    );
    assert_eq!(graph.unmatched.len(), 1);
    assert_eq!(graph.unmatched[0].end.place, place("acme/app", "package.json", None, 4));
}

#[test]
fn marks_a_dependency_ambiguous_when_two_projects_publish_its_name() {
    let (web, ui, next) = (web(), ui("1.4.0"), ui("2.0.0"));
    let graph = link(&[
        project("acme/web", &[], &web),
        project("acme/ui", &[], &ui),
        project("acme/ui-next", &[], &next),
    ]);

    assert_eq!(
        graph.links,
        vec![
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui", 2),
                kind: package("^1.2.0", "1.4.0"),
                state: State::Ambiguous {
                    others: vec![manifest("acme/ui-next", 2)],
                },
            },
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui-next", 2),
                kind: package("^1.2.0", "2.0.0"),
                state: State::Ambiguous {
                    others: vec![manifest("acme/ui", 2)],
                },
            },
        ]
    );
}

#[test]
fn lands_a_reference_into_a_package_on_the_symbol_of_its_name_or_on_the_package() {
    let reference = |name: &str, line: u32| Reference {
        within: Some("Acme.Client.Loader.Load".to_owned()),
        to: Target {
            package: Some("acme.sdk".to_owned()),
            ..unresolved(name, &["Acme.Sdk", "System"])
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let client = Facts {
        files: vec![File {
            references: vec![reference("ItemClient", 14), reference("Missing", 15)],
            ..file("Client/Loader.cs")
        }],
        dependencies: vec![dependency(
            Ecosystem::NuGet,
            "acme.sdk",
            "2.0.0",
            "Client/Client.csproj",
            9,
        )],
        ..Facts::default()
    };
    let sdk = Facts {
        files: vec![File {
            declarations: vec![top_type("Acme.Sdk", "ItemClient", 6)],
            ..file("Sdk/ItemClient.cs")
        }],
        published: vec![published(Ecosystem::NuGet, "Acme.Sdk", "2.1.0", "Sdk/Sdk.csproj", 4)],
        ..Facts::default()
    };
    let graph = link(&[project("acme/client", &[], &client), project("acme/sdk", &[], &sdk)]);
    let load = |line: u32| place("acme/client", "Client/Loader.cs", Some("Acme.Client.Loader.Load"), line);
    let exact = |from: Place, to: Place| Link {
        from,
        to,
        kind: package("2.0.0", "2.1.0"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            exact(
                place("acme/client", "Client/Client.csproj", None, 9),
                place("acme/sdk", "Sdk/Sdk.csproj", None, 4)
            ),
            exact(
                load(14),
                place("acme/sdk", "Sdk/ItemClient.cs", Some("Acme.Sdk.ItemClient"), 6)
            ),
            exact(load(15), place("acme/sdk", "Sdk/Sdk.csproj", None, 4)),
        ]
    );
}

#[test]
fn lands_an_import_of_an_entry_point_on_the_export_that_declares_its_name_or_on_all_of_the_file() {
    // The publisher serves `.` from its index, which declares `Card` and passes the button's `Button` on,
    // as itself and renamed `Btn`, and `./button` from the button's file. A name the index neither
    // declares nor passes on lands on the package as a whole, since all of the index reaches nothing of
    // the files it passes names on from; one the button's file does not list lands on all of it, which
    // passes nothing on. An import of an entry point it does not serve lands as any other reference does
    // (yak-graph spec LINK-4).
    let import = |name: &str, subpath: &str, line: u32| Reference {
        within: None,
        to: Target {
            package: Some("@acme/ui".to_owned()),
            subpath: Some(subpath.to_owned()),
            ..unresolved(name, &[])
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let export = |path: &str, name: &str, line: u32| Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: Some(path.to_owned()),
        within: None,
        arity: 0,
        line,
    };
    // An entry passes a name on when one of its exports lies in another file.
    let entry = |subpath: &str, file: &str, exports: &[(&str, &str)]| Entry {
        subpath: subpath.to_owned(),
        files: vec![file.to_owned()],
        exports: exports
            .iter()
            .map(|(name, full)| ((*name).to_owned(), (*full).to_owned()))
            .collect(),
        passes: exports.iter().any(|(_, full)| !full.starts_with(file)),
    };
    let app = Facts {
        files: vec![File {
            references: vec![
                import("Button", "./button", 3),
                import("Card", ".", 4),
                import("Missing", ".", 5),
                import("Dialog", "./dialog", 6),
                import("Button", ".", 7),
                import("Btn", ".", 8),
                import("default", "./button", 9),
            ],
            ..file("src/app.ts")
        }],
        ..web()
    };
    let ui = Facts {
        files: vec![
            File {
                declarations: vec![export("src/index.ts", "*", 1), export("src/index.ts", "Card", 2)],
                ..file("src/index.ts")
            },
            File {
                declarations: vec![export("src/button.ts", "*", 1), export("src/button.ts", "Button", 4)],
                ..file("src/button.ts")
            },
        ],
        published: vec![Published {
            entries: vec![
                entry(
                    ".",
                    "src/index.ts",
                    &[
                        ("Btn", "src/button.ts.Button"),
                        ("Button", "src/button.ts.Button"),
                        ("Card", "src/index.ts.Card"),
                    ],
                ),
                entry("./button", "src/button.ts", &[("Button", "src/button.ts.Button")]),
            ],
            modules: Vec::new(),
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
    };
    let graph = link(&[project("acme/web", &[], &app), project("acme/ui", &[], &ui)]);
    let exact = |line: u32, to: Place| Link {
        from: place("acme/web", "src/app.ts", None, line),
        to,
        kind: package("^1.2.0", "1.2.3"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui", 2),
                kind: package("^1.2.0", "1.2.3"),
                state: State::Exact,
            },
            exact(3, place("acme/ui", "src/button.ts", Some("src/button.ts.Button"), 4)),
            exact(4, place("acme/ui", "src/index.ts", Some("src/index.ts.Card"), 2)),
            exact(5, manifest("acme/ui", 2)),
            exact(6, manifest("acme/ui", 2)),
            exact(7, place("acme/ui", "src/button.ts", Some("src/button.ts.Button"), 4)),
            exact(8, place("acme/ui", "src/button.ts", Some("src/button.ts.Button"), 4)),
            exact(9, place("acme/ui", "src/button.ts", Some("src/button.ts.*"), 1)),
        ]
    );
}

#[test]
fn lands_an_import_of_a_namespace_an_entry_point_passes_on_on_all_of_its_file() {
    // The index passes the icons' file on as the namespace `Icons`, which offers that file's `*` and each
    // of its exports; an import of it lands on all of them, in one file and so not ambiguous (yak-graph
    // spec LINK-4).
    let export = |name: &str, line: u32| Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: Some("src/icons.ts".to_owned()),
        within: None,
        arity: 0,
        line,
    };
    let app = Facts {
        files: vec![File {
            references: vec![Reference {
                within: None,
                to: Target {
                    package: Some("@acme/ui".to_owned()),
                    subpath: Some(".".to_owned()),
                    ..unresolved("Icons", &[])
                },
                call: None,
                line: 3,
                candidates: Vec::new(),
            }],
            ..file("src/app.ts")
        }],
        ..web()
    };
    let ui = Facts {
        files: vec![File {
            declarations: vec![export("*", 1), export("Star", 2)],
            ..file("src/icons.ts")
        }],
        published: vec![Published {
            entries: vec![Entry {
                subpath: ".".to_owned(),
                files: vec!["src/index.ts".to_owned()],
                exports: vec![
                    ("Icons".to_owned(), "src/icons.ts.*".to_owned()),
                    ("Icons".to_owned(), "src/icons.ts.Star".to_owned()),
                ],
                passes: true,
            }],
            modules: Vec::new(),
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
    };
    let graph = link(&[project("acme/web", &[], &app), project("acme/ui", &[], &ui)]);
    let exact = |symbol: &str, line: u32| Link {
        from: place("acme/web", "src/app.ts", None, 3),
        to: place("acme/ui", "src/icons.ts", Some(symbol), line),
        kind: package("^1.2.0", "1.2.3"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui", 2),
                kind: package("^1.2.0", "1.2.3"),
                state: State::Exact,
            },
            exact("src/icons.ts.*", 1),
            exact("src/icons.ts.Star", 2),
        ]
    );
}

#[test]
fn marks_a_reference_into_a_package_ambiguous_between_two_symbols_of_one_file() {
    // A use of `Widget` that may be in either of two namespaces finds a `Widget` of each in one file of the
    // publisher: two symbols, so a choice, though in one file (yak-graph spec LINK-4, CS-3).
    let client = Facts {
        files: vec![File {
            references: vec![Reference {
                within: None,
                to: Target {
                    package: Some("acme.sdk".to_owned()),
                    ..unresolved("Widget", &["Acme.A", "Acme.B"])
                },
                call: None,
                line: 14,
                candidates: Vec::new(),
            }],
            ..file("Client/Loader.cs")
        }],
        dependencies: vec![dependency(
            Ecosystem::NuGet,
            "acme.sdk",
            "2.0.0",
            "Client/Client.csproj",
            9,
        )],
        ..Facts::default()
    };
    let sdk = Facts {
        files: vec![File {
            declarations: vec![top_type("Acme.A", "Widget", 3), top_type("Acme.B", "Widget", 8)],
            ..file("Sdk/Widgets.cs")
        }],
        published: vec![published(Ecosystem::NuGet, "Acme.Sdk", "2.1.0", "Sdk/Sdk.csproj", 4)],
        ..Facts::default()
    };
    let graph = link(&[project("acme/client", &[], &client), project("acme/sdk", &[], &sdk)]);
    let widget =
        |namespace: &str, line: u32| place("acme/sdk", "Sdk/Widgets.cs", Some(&format!("{namespace}.Widget")), line);
    let ambiguous = |to: Place, other: Place| Link {
        from: place("acme/client", "Client/Loader.cs", None, 14),
        to,
        kind: package("2.0.0", "2.1.0"),
        state: State::Ambiguous { others: vec![other] },
    };

    assert_eq!(
        graph.links[1..],
        [
            ambiguous(widget("Acme.A", 3), widget("Acme.B", 8)),
            ambiguous(widget("Acme.B", 8), widget("Acme.A", 3)),
        ]
    );
}

#[test]
fn marks_a_dependency_that_matched_nothing_unknown_when_another_projects_packages_went_unread() {
    let web = Facts {
        dependencies: vec![
            dependency(Ecosystem::Npm, "@acme/ui", "^1.2.0", "package.json", 12),
            dependency(Ecosystem::Npm, "@acme/web-kit", "^1.0.0", "package.json", 14),
        ],
        published: vec![published(
            Ecosystem::Npm,
            "@acme/web-kit",
            "1.0.0",
            "packages/kit/package.json",
            2,
        )],
        ..Facts::default()
    };
    let ui = Facts::default();
    let graph = link(&[
        Project {
            id: "acme/ui",
            rules: &[],
            facts: &ui,
            unread: &[Supply::Package],
        },
        // The front end's own packages went unread in part too, which never makes it hold its own match.
        Project {
            id: "acme/web",
            rules: &[],
            facts: &web,
            unread: &[Supply::Package],
        },
    ]);

    // A dependency on a package the front end publishes itself is neither linked nor unmatched.
    assert_eq!(graph.links, Vec::new());

    assert_eq!(
        graph.unmatched,
        vec![Unmatched {
            end: End {
                place: manifest("acme/web", 12),
                kind: EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "@acme/ui".to_owned(),
                    range: Some("^1.2.0".to_owned()),
                },
            },
            unknown: vec!["acme/ui".to_owned()],
        }]
    );
}

#[test]
fn lands_a_reference_once_when_several_manifests_name_its_package() {
    let client = Facts {
        files: vec![File {
            references: vec![Reference {
                within: Some("Acme.Client.Loader.Load".to_owned()),
                to: Target {
                    package: Some("acme.sdk".to_owned()),
                    ..unresolved("Missing", &["Acme.Sdk"])
                },
                call: None,
                line: 15,
                candidates: Vec::new(),
            }],
            ..file("Client/Loader.cs")
        }],
        dependencies: vec![
            dependency(Ecosystem::NuGet, "acme.sdk", "2.0.0", "Client/Client.csproj", 9),
            dependency(Ecosystem::NuGet, "Acme.Sdk", "2.1.0", "Tools/Tools.csproj", 7),
        ],
        ..Facts::default()
    };
    let sdk = Facts {
        published: vec![published(Ecosystem::NuGet, "Acme.Sdk", "2.1.0", "Sdk/Sdk.csproj", 4)],
        ..Facts::default()
    };
    let graph = link(&[project("acme/client", &[], &client), project("acme/sdk", &[], &sdk)]);
    let sdk = place("acme/sdk", "Sdk/Sdk.csproj", None, 4);
    let exact = |from: Place, range: &str| Link {
        from,
        to: sdk.clone(),
        kind: package(range, "2.1.0"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            exact(place("acme/client", "Client/Client.csproj", None, 9), "2.0.0"),
            exact(
                place("acme/client", "Client/Loader.cs", Some("Acme.Client.Loader.Load"), 15),
                "2.0.0"
            ),
            exact(place("acme/client", "Tools/Tools.csproj", None, 7), "2.1.0"),
        ]
    );
}

#[test]
fn lands_a_python_import_on_the_member_class_or_module_of_its_dotted_name_or_on_the_package() {
    // `shared.models.Item.save` is declared; `shared.models.Item.gone` is not, so it lands on its class;
    // `shared.models.missing` on its module; `shared.absent.thing` on the package; and an import of a
    // module no publisher holds lands nowhere.
    let reference = |module: &str, name: &str, line: u32| Reference {
        within: Some("app.jobs.run".to_owned()),
        to: Target {
            module: Some(module.to_owned()),
            ..unresolved(name, &[])
        },
        call: None,
        line,
        candidates: Vec::new(),
    };
    let app = Facts {
        files: vec![File {
            references: vec![
                reference("shared.models", "shared.models.Item.save", 5),
                reference("shared.models", "shared.models.Item.gone", 6),
                reference("shared.models", "shared.models.missing", 7),
                reference("shared.absent", "shared.absent.thing", 8),
                reference("other.models", "other.models.Item", 9),
            ],
            ..file("app/jobs.py")
        }],
        dependencies: vec![dependency(
            Ecosystem::Python,
            "Acme-Shared",
            ">=1.0",
            "requirements.txt",
            2,
        )],
        ..Facts::default()
    };
    let module = Declaration {
        kind: SymbolKind::Module,
        name: "src.shared.models".to_owned(),
        namespace: None,
        within: None,
        arity: 0,
        line: 1,
    };
    let shared = Facts {
        files: vec![File {
            declarations: vec![
                module,
                top_type("src.shared.models", "Item", 3),
                Declaration {
                    kind: SymbolKind::Member,
                    name: "save".to_owned(),
                    namespace: None,
                    within: Some("src.shared.models.Item".to_owned()),
                    arity: 0,
                    line: 4,
                },
            ],
            ..file("src/shared/models.py")
        }],
        published: vec![Published {
            modules: vec!["src/shared".to_owned()],
            ..published(Ecosystem::Python, "acme_shared", "1.0.0", "pyproject.toml", 2)
        }],
        ..Facts::default()
    };
    let graph = link(&[project("acme/app", &[], &app), project("acme/shared", &[], &shared)]);
    let run = |line: u32| place("acme/app", "app/jobs.py", Some("app.jobs.run"), line);
    let models = |symbol: &str, line: u32| place("acme/shared", "src/shared/models.py", Some(symbol), line);
    let exact = |from: Place, to: Place| Link {
        from,
        to,
        kind: package(">=1.0", "1.0.0"),
        state: State::Exact,
    };
    let pyproject = place("acme/shared", "pyproject.toml", None, 2);

    assert_eq!(
        graph.links,
        vec![
            exact(run(5), models("src.shared.models.Item.save", 4)),
            exact(run(6), models("src.shared.models.Item", 3)),
            exact(run(7), models("src.shared.models", 1)),
            exact(run(8), pyproject.clone()),
            exact(place("acme/app", "requirements.txt", None, 2), pyproject),
        ]
    );
}

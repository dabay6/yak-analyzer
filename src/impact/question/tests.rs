//! What a question changes, and the questions refused (yak-graph spec IMP-1, IMP-2).

// cspell:ignore tems

use std::collections::BTreeMap;

use super::changed;
use crate::facts::{Declaration, Facts, File, SymbolKind};
use crate::impact::{Question, Symbols};
use crate::linking::sample::{declared, export, file, place, procedure, project, top_type};
use crate::linking::{Place, Project};

/// An API file that declares a type with an overloaded member and a nested type, and two types of one
/// simple name; a file that declares another member of the first type, as a partial type does; and a
/// file that declares nothing.
fn api() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api", "Items", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items", "Get", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items", "Get", 7),
                    declared(SymbolKind::Type, "Acme.Api.Items", "Route", 9),
                    declared(SymbolKind::Member, "Acme.Api.Items.Route", "Map", 11),
                    top_type("Acme.Api", "Orders", 20),
                    top_type("Acme.Other", "Orders", 30),
                ],
                ..file("Api/Items.cs")
            },
            File {
                declarations: vec![declared(SymbolKind::Member, "Acme.Api.Items", "Put", 4)],
                ..file("Api/Items.Put.cs")
            },
            file("Api/Blank.cs"),
        ],
        ..Facts::default()
    }
}

/// What the question changes in the projects given, or the line that refuses it.
fn ask(projects: &[Project<'_>], question: &Question<'_>) -> Result<Vec<Place>, String> {
    let symbols: BTreeMap<&str, Symbols<'_>> = projects
        .iter()
        .map(|project| (project.id, Symbols::new(project.facts)))
        .collect();

    changed(projects, &symbols, question).map_err(|stop| stop.line())
}

/// What a question about a file of the API changes.
fn in_api(path: &str, symbol: Option<&str>) -> Result<Vec<Place>, String> {
    let facts = api();

    ask(
        &[project("acme/api", &[], &facts)],
        &Question {
            project: "acme/api",
            path,
            symbol,
            direct: false,
        },
    )
}

/// A place in the API.
fn api_at(file: &str, symbol: Option<&str>, line: u32) -> Place {
    place("acme/api", file, symbol, line)
}

#[test]
fn a_file_changes_as_a_whole_with_every_symbol_it_declares_and_every_one_within_them() {
    assert_eq!(
        in_api("Api/Items.cs", None),
        Ok(vec![
            api_at("Api/Items.Put.cs", Some("Acme.Api.Items.Put"), 4),
            api_at("Api/Items.cs", None, 0),
            api_at("Api/Items.cs", Some("Acme.Api.Items"), 3),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route"), 9),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11),
            api_at("Api/Items.cs", Some("Acme.Api.Orders"), 20),
            api_at("Api/Items.cs", Some("Acme.Other.Orders"), 30),
        ])
    );
}

#[test]
fn a_type_changes_with_every_symbol_within_it_at_any_depth_and_a_member_alone() {
    assert_eq!(
        in_api("Api/Items.cs", Some("Items")),
        Ok(vec![
            api_at("Api/Items.Put.cs", Some("Acme.Api.Items.Put"), 4),
            api_at("Api/Items.cs", Some("Acme.Api.Items"), 3),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route"), 9),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11),
        ])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Items.Get")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5)])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Items.Route.Map")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11)])
    );
}

#[test]
fn a_symbol_whose_short_name_matches_several_is_written_with_its_namespace() {
    assert_eq!(
        in_api("Api/Items.cs", Some("Orders")),
        Err(
            "yak-analyzer: the symbol Orders names more than one in Api/Items.cs of the project acme/api: \
             Acme.Api.Orders, Acme.Other.Orders; give the namespace before it"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Other.Orders")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Other.Orders"), 30)])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Acme.Api.Orders")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Orders"), 20)])
    );
}

#[test]
fn a_full_name_written_whole_picks_its_symbol_where_it_ends_another() {
    let facts = Facts {
        files: vec![File {
            declarations: vec![
                Declaration {
                    namespace: None,
                    ..top_type("", "Items", 2)
                },
                top_type("Acme", "Items", 5),
            ],
            ..file("Items.cs")
        }],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &facts)];
    let in_file = |symbol| {
        ask(
            &projects,
            &Question {
                project: "acme/api",
                path: "Items.cs",
                symbol: Some(symbol),
                direct: false,
            },
        )
    };

    assert_eq!(
        in_file("Items"),
        Ok(vec![place("acme/api", "Items.cs", Some("Items"), 2)])
    );
    assert_eq!(
        in_file("Acme.Items"),
        Ok(vec![place("acme/api", "Items.cs", Some("Acme.Items"), 5)])
    );
}

#[test]
fn a_file_that_declares_nothing_changes_as_a_whole() {
    assert_eq!(in_api("Api/Blank.cs", None), Ok(vec![api_at("Api/Blank.cs", None, 0)]));
}

#[test]
fn a_sql_object_is_named_by_schema_and_name_and_an_export_by_its_name() {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![File {
            declarations: vec![export("Uri", 3)],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };
    let projects = [project("acme/db", &[], &database), project("acme/web", &[], &web)];

    assert_eq!(
        ask(
            &projects,
            &Question {
                project: "acme/db",
                path: "dbo/get_item.sql",
                symbol: Some("dbo.get_item"),
                direct: false,
            }
        ),
        Ok(vec![place("acme/db", "dbo/get_item.sql", Some("dbo.get_item"), 1)])
    );
    assert_eq!(
        ask(
            &projects,
            &Question {
                project: "acme/web",
                path: "src/api/uri.ts",
                symbol: Some("Uri"),
                direct: false,
            }
        ),
        Ok(vec![place("acme/web", "src/api/uri.ts", Some("Uri"), 3)])
    );
}

#[test]
fn an_export_is_changed_in_the_file_asked_about_when_another_file_exports_its_name() {
    // The barrel `src/index.ts` comes first and re-exports a `Button` of its own name.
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
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let in_web = |path, symbol| {
        ask(
            &projects,
            &Question {
                project: "acme/web",
                path,
                symbol,
                direct: false,
            },
        )
    };

    assert_eq!(
        in_web("src/button.ts", None),
        Ok(vec![
            place("acme/web", "src/button.ts", None, 0),
            place("acme/web", "src/button.ts", Some("Button"), 4),
        ])
    );
    assert_eq!(
        in_web("src/button.ts", Some("Button")),
        Ok(vec![place("acme/web", "src/button.ts", Some("Button"), 4)])
    );
}

#[test]
fn refuses_a_project_a_file_or_a_symbol_the_graph_does_not_hold() {
    let facts = api();

    assert_eq!(
        ask(
            &[project("acme/api", &[], &facts)],
            &Question {
                project: "acme/web",
                path: "Api/Items.cs",
                symbol: None,
                direct: false,
            }
        ),
        Err("yak-analyzer: no project acme/web in the hand-off file; give the id of a project it lists".to_owned())
    );
    assert_eq!(
        in_api("api/items.cs", None),
        Err(
            "yak-analyzer: no file api/items.cs in the project acme/api; give its path from the project's root, \
             as git lists it"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("tems")),
        Err(
            "yak-analyzer: no symbol tems in Api/Items.cs of the project acme/api; it declares Acme.Api.Items, \
             Acme.Api.Items.Get, Acme.Api.Items.Route, Acme.Api.Items.Route.Map, Acme.Api.Orders, Acme.Other.Orders"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Blank.cs", Some("Items")),
        Err("yak-analyzer: no symbol Items in Api/Blank.cs of the project acme/api; it declares no symbol".to_owned())
    );
}

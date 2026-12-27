//! The graph's places, ends and links as JSON, and the text of a path and of a procedure's name
//! (yak-graph spec CMD-1, CMD-2, CMD-4).

// cspell:ignore getitem

use serde_json::json;

use super::{end, link, method_text, name_text, path_text, place, unmatched};
use crate::facts::Ecosystem;
use crate::hand_off::rules::Method;
use crate::linking::paths::{Path, Segment};
use crate::linking::procedures::ObjectName;
use crate::linking::sample::place as at;
use crate::linking::{End, EndKind, Link, LinkKind, State, Unmatched};

/// The path `api/items/{}`.
fn items() -> Path {
    Path(vec![
        Segment::Constant("api".to_owned()),
        Segment::Constant("items".to_owned()),
        Segment::Parameter,
    ])
}

/// The procedure `dbo.getitem`.
fn get_item() -> ObjectName {
    ObjectName {
        schema: "dbo".to_owned(),
        name: "getitem".to_owned(),
    }
}

#[test]
fn writes_a_path_with_each_parameter_as_braces() {
    assert_eq!(path_text(&items()), "api/items/{}");
    assert_eq!(
        path_text(&Path(vec![Segment::Constant("files".to_owned()), Segment::Spanning])),
        "files/{*}"
    );
    assert_eq!(name_text(&get_item()), "dbo.getitem");
    assert_eq!(method_text(&Method::Any), None);
    assert_eq!(method_text(&Method::Named("GET".to_owned())), Some("GET"));
}

#[test]
fn writes_a_place_with_its_symbol_or_null() {
    assert_eq!(
        place(&at("acme/api", "Items.cs", None, 0)),
        json!({ "project": "acme/api", "file": "Items.cs", "symbol": null, "line": 0 })
    );
}

#[test]
fn writes_each_kind_of_end() {
    let route = End {
        place: at("acme/api", "Items.cs", Some("Acme.Items.Get"), 12),
        kind: EndKind::Route {
            method: Method::Named("GET".to_owned()),
            path: Some(items()),
        },
    };
    let call = End {
        place: at("acme/web", "src/app.ts", None, 3),
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
            same_origin: false,
        },
    };
    let procedure = End {
        place: at("acme/db", "GetItem.sql", Some("dbo.GetItem"), 1),
        kind: EndKind::ProcedureCall { name: Some(get_item()) },
    };
    let dependency = End {
        place: at("acme/web", "package.json", None, 0),
        kind: EndKind::Dependency {
            ecosystem: Ecosystem::NuGet,
            name: "Acme.Client".to_owned(),
            range: Some("1.2.0".to_owned()),
        },
    };

    assert_eq!(end(&route)["kind"], "route");
    assert_eq!(end(&route)["method"], "GET");
    assert_eq!(end(&route)["path"], "api/items/{}");
    assert_eq!(end(&call)["method"], json!(null));
    assert_eq!(end(&call)["path"], json!(null));
    assert_eq!(end(&procedure)["kind"], "procedureCall");
    assert_eq!(end(&procedure)["name"], "dbo.getitem");
    assert_eq!(end(&dependency)["ecosystem"], "nuget");
    assert_eq!(end(&dependency)["range"], "1.2.0");
}

#[test]
fn writes_a_link_with_its_kind_and_state() {
    let other = at("acme/api", "Other.cs", Some("Acme.Other.Get"), 4);
    let written = link(&Link {
        from: at("acme/web", "src/app.ts", None, 3),
        to: at("acme/api", "Items.cs", Some("Acme.Items.Get"), 12),
        kind: LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: None,
        },
        state: State::Ambiguous {
            others: vec![other.clone()],
        },
    });

    assert_eq!(
        written["kind"],
        json!({ "kind": "package", "range": "^1.0.0", "version": null })
    );
    assert_eq!(
        written["state"],
        json!({ "state": "ambiguous", "others": [place(&other)] })
    );
}

#[test]
fn writes_an_end_that_matched_nothing_with_the_projects_not_read_whole() {
    let written = unmatched(&Unmatched {
        end: End {
            place: at("acme/web", "src/app.ts", None, 3),
            kind: EndKind::ProcedureCall { name: None },
        },
        unknown: vec!["acme/db".to_owned()],
    });

    assert_eq!(written["unknown"], json!(["acme/db"]));
    assert_eq!(written["end"]["name"], json!(null));
}

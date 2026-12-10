//! The graph's places, link ends and links as JSON, as `impact` and `links` print them, and the text of
//! a path and of a procedure's name (yak-graph spec CMD-1, CMD-2).
//!
//! An object's keys are sorted, so the same graph always prints the same bytes (yak-graph spec CMD-4).
//! A path is its segments joined by `/`, each parameter written `{}`; a procedure's name is its schema
//! and name joined by `.`, in lower case, as they are compared; and an HTTP method that is any method is
//! `null`.

#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use super::paths::{Path, Segment};
use super::procedures::ObjectName;
use super::{End, EndKind, Link, LinkKind, Place, State, Unmatched};
use crate::facts::Ecosystem;
use crate::hand_off::rules::Method;

/// A place: its project, file, symbol (or `null`) and line.
pub fn place(place: &Place) -> Value {
    json!({
        "project": place.project,
        "file": place.file,
        "symbol": place.symbol,
        "line": place.line,
    })
}

/// A link end: its place and what it means.
pub fn end(end: &End) -> Value {
    let at = place(&end.place);

    match &end.kind {
        EndKind::Route { method, path } => json!({
            "place": at,
            "kind": "route",
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::Call { method, path, .. } => json!({
            "place": at,
            "kind": "call",
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::ProcedureCall { name } => json!({
            "place": at,
            "kind": "procedureCall",
            "name": name.as_ref().map(name_text),
        }),
        EndKind::Procedure { name } => json!({
            "place": at,
            "kind": "procedure",
            "name": name_text(name),
        }),
        EndKind::Dependency { ecosystem, name, range } => json!({
            "place": at,
            "kind": "dependency",
            "ecosystem": ecosystem_text(*ecosystem),
            "name": name,
            "range": range,
        }),
        EndKind::Publication {
            ecosystem,
            name,
            version,
        } => json!({
            "place": at,
            "kind": "publication",
            "ecosystem": ecosystem_text(*ecosystem),
            "name": name,
            "version": version,
        }),
    }
}

/// A link: the place that depends, the place it depends on, what made it and its state.
pub fn link(link: &Link) -> Value {
    json!({
        "from": place(&link.from),
        "to": place(&link.to),
        "kind": link_kind(&link.kind),
        "state": state(&link.state),
    })
}

/// What made a link: `http`, `dispatch`, `procedure`, or `package` with the range asked for and the
/// version published.
pub fn link_kind(kind: &LinkKind) -> Value {
    match kind {
        LinkKind::Http => json!({ "kind": "http" }),
        LinkKind::Dispatch => json!({ "kind": "dispatch" }),
        LinkKind::Procedure => json!({ "kind": "procedure" }),
        LinkKind::Package { range, version } => json!({
            "kind": "package",
            "range": range,
            "version": version,
        }),
    }
}

/// A link's state: `exact`, or `ambiguous` with the other candidates.
pub fn state(state: &State) -> Value {
    match state {
        State::Exact => json!({ "state": "exact" }),
        State::Ambiguous { others } => json!({
            "state": "ambiguous",
            "others": others.iter().map(place).collect::<Vec<_>>(),
        }),
    }
}

/// An end that matched nothing, with the projects that could hold its match but were not read whole.
pub fn unmatched(unmatched: &Unmatched) -> Value {
    json!({
        "end": end(&unmatched.end),
        "unknown": unmatched.unknown,
    })
}

/// A path's text: its segments joined by `/`, a parameter written `{}` and one that spans segments `{*}`.
pub fn path_text(path: &Path) -> String {
    path.0
        .iter()
        .map(|segment| match segment {
            Segment::Constant(text) => text.as_str(),
            Segment::Parameter => "{}",
            Segment::Spanning => "{*}",
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// A procedure's name as it is compared: its schema and name, joined by `.`.
pub fn name_text(name: &ObjectName) -> String {
    format!("{}.{}", name.schema, name.name)
}

/// An HTTP method's text, or nothing for any method.
pub fn method_text(method: &Method) -> Option<&str> {
    match method {
        Method::Any => None,
        Method::Named(method) => Some(method),
    }
}

/// An ecosystem's name.
pub const fn ecosystem_text(ecosystem: Ecosystem) -> &'static str {
    match ecosystem {
        Ecosystem::Npm => "npm",
        Ecosystem::NuGet => "nuget",
        Ecosystem::Python => "python",
    }
}

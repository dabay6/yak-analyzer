//! The route ends the HTTP route rules of a project make: each string a rule says is a route template,
//! with the prefixes of the groups it is mapped under, outermost first: a group type's, then each group
//! call's along the receiver chain from the outermost call in, or an attribute's on the type before one
//! on the method (yak-graph spec RULE-2).
//!
//! A route takes the prefixes of every route rule that applies to its project, not only those of the
//! rule that maps it: a source two rules both name (the same kind, name, member or argument, and
//! joins) is one source, and a call or attribute two rules both name maps one route, so nothing is
//! joined twice (yak-graph spec RULE-9).
//!
//! A route whose template or one of whose prefixes is not a constant, whose group type's prefix cannot
//! be read, or whose group call does not give the argument the rule names, is an end with no path,
//! which matches nothing.

#[cfg(test)]
mod tests;

use super::names::names;
use super::paths::joined;
use super::{End, EndKind, Index};
use crate::facts::{Receiver, Site, SymbolKind, Value};
use crate::hand_off::rules::{self, GroupType, Joins, Mapped, Route};

/// A type that supplies a prefix to the routes it groups.
struct Group<'a> {
    /// The group type's full name.
    name: String,
    /// Which routes its prefix joins.
    joins: &'a Joins,
    /// Its prefix, or nothing when the member that holds it has no constant value.
    prefix: Option<&'a Value>,
}

/// The route ends the route rules that apply to the project make of its facts, each route with the
/// prefixes of every one of the rules.
pub fn ends(index: &Index<'_>, rules: &[&Route]) -> Vec<End> {
    let group_types = distinct(rules.iter().flat_map(|rule| &rule.group_types));
    let group_attributes = distinct(rules.iter().flat_map(|rule| &rule.group_attributes));
    let group_calls = distinct(rules.iter().flat_map(|rule| &rule.group_calls));
    let groups = groups(index, &group_types);
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            let within = string.within.as_deref();
            let owner = within.and_then(|symbol| index.type_of(symbol));
            let on_method = within
                .and_then(|symbol| index.declaration(symbol))
                .is_some_and(|declaration| declaration.kind != SymbolKind::Type);
            // Each rule maps the string by the first of its calls or attributes that names it; the same
            // call or attribute in two rules maps it once.
            let (mapped, inner): (Vec<&Mapped>, _) = match &string.site {
                Site::Argument(argument) => (
                    distinct(rules.iter().filter_map(|rule| {
                        rule.calls
                            .iter()
                            .find(|mapped| names(&mapped.name, &argument.call) && mapped.argument == argument.position)
                    })),
                    called(&group_calls, argument.receiver.as_deref()),
                ),
                // An attribute on a method maps a route; one on a type only supplies a prefix.
                Site::Attribute { name, position } if on_method => (
                    distinct(rules.iter().filter_map(|rule| {
                        rule.attributes
                            .iter()
                            .find(|mapped| names(&mapped.name, name) && mapped.argument == *position)
                    })),
                    Some(
                        owner
                            .as_deref()
                            .map_or_else(Vec::new, |owner| attributed(index, &group_attributes, owner)),
                    ),
                ),
                _ => continue,
            };

            if mapped.is_empty() {
                continue;
            }

            let outer = owner
                .as_deref()
                .map_or_else(|| Some(Vec::new()), |owner| grouped(index, &groups, owner));
            let path = outer
                .zip(inner)
                .and_then(|(outer, inner)| joined(outer.into_iter().chain(inner).chain([&string.value])));

            ends.extend(mapped.iter().map(|mapped| End {
                place: index.place(&file.path, within, string.line),
                kind: EndKind::Route {
                    method: mapped.method.clone(),
                    path: path.clone(),
                },
            }));
        }
    }

    ends
}

/// Each item once, in the order first given: a source or a mapping two rules both name is one.
fn distinct<'a, T: PartialEq>(items: impl IntoIterator<Item = &'a T>) -> Vec<&'a T> {
    let mut once: Vec<&T> = Vec::new();

    for item in items {
        if !once.contains(&item) {
            once.push(item);
        }
    }

    once
}

/// The types that supply a prefix: each type that implements or extends a group type rule's type, with
/// the value of its member the rule names, outermost first.
fn groups<'a>(index: &Index<'a>, group_types: &[&'a GroupType]) -> Vec<Group<'a>> {
    let mut groups = Vec::new();

    for &group_type in group_types {
        for file in index.files() {
            for relation in &file.relations {
                let is_type = index
                    .declaration(&relation.from)
                    .is_some_and(|declaration| declaration.kind == SymbolKind::Type);

                if is_type && names(&group_type.implements, &relation.to) {
                    groups.push(Group {
                        name: relation.from.clone(),
                        joins: &group_type.joins,
                        prefix: prefix(index, &relation.from, &group_type.member),
                    });
                }
            }
        }
    }

    groups.sort_by(|one, other| (one.name.len(), &one.name).cmp(&(other.name.len(), &other.name)));
    // A partial type whose parts each list the group type is one group: its prefix joins once.
    groups.dedup_by(|one, other| one.name == other.name && std::ptr::eq(one.joins, other.joins));
    groups
}

/// The constant value of a group type's member that holds its prefix.
fn prefix<'a>(index: &Index<'a>, group: &str, member: &str) -> Option<&'a Value> {
    let symbol = format!("{group}.{member}");

    index
        .files()
        .iter()
        .flat_map(|file| &file.strings)
        .find(|string| {
            string.within.as_deref() == Some(symbol.as_str())
                && matches!(&string.site, Site::Declared(name) if name == member)
        })
        .map(|string| &string.value)
        .filter(|value| matches!(value, Value::Constant(_)))
}

/// The prefixes of the group types whose routes include those mapped in a type: those of its namespace,
/// and those it is nested in; nothing when one of them cannot be read.
fn grouped<'a>(index: &Index<'_>, groups: &[Group<'a>], owner: &str) -> Option<Vec<&'a Value>> {
    let namespace = index.namespace_of(owner);

    groups
        .iter()
        .filter(|group| match group.joins {
            Joins::Namespace => index.namespace_of(&group.name) == namespace,
            Joins::Nested => owner
                .strip_prefix(group.name.as_str())
                .is_some_and(|rest| rest.starts_with('.')),
        })
        .map(|group| group.prefix)
        .collect()
}

/// The prefixes the group calls along a receiver chain supply, outermost first; nothing when one of
/// them does not give the argument the rule names.
fn called<'a>(group_calls: &[&rules::Argument], receiver: Option<&'a Receiver>) -> Option<Vec<&'a Value>> {
    let mut prefixes = Vec::new();
    let mut step = receiver;

    while let Some(receiver) = step {
        for group_call in group_calls
            .iter()
            .filter(|group_call| names(&group_call.name, &receiver.call))
        {
            let given = receiver
                .strings
                .iter()
                .find(|given| given.position == group_call.argument)?;

            prefixes.push(&given.value);
        }

        step = receiver.outer.as_deref();
    }

    prefixes.reverse();
    Some(prefixes)
}

/// The prefixes the attributes on a type supply to the routes of its methods.
fn attributed<'a>(index: &Index<'a>, group_attributes: &[&rules::Argument], owner: &str) -> Vec<&'a Value> {
    index
        .files()
        .iter()
        .flat_map(|file| &file.strings)
        .filter(|string| {
            string.within.as_deref() == Some(owner)
                && matches!(&string.site, Site::Attribute { name, position } if group_attributes
                    .iter()
                    .any(|attribute| names(&attribute.name, name) && attribute.argument == *position))
        })
        .map(|string| &string.value)
        .collect()
}

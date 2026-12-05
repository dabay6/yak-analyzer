//! The call ends an HTTP call rule makes: the string values of an export's object, of a type's members
//! and of the constants in some files, and the strings passed to some calls, each a request path with
//! the HTTP method the rule gives it, or any (yak-graph spec RULE-3).
//!
//! A path passed to a call that is not a constant, or a template that could be any path, gives a call
//! end with no path: a call made at run time, which matches nothing. A value an export, a type or a file
//! holds that is not a constant gives no end. An export's values are those of the export and of every
//! member of it, at any depth (yak-graph spec RULE-3a).

#[cfg(test)]
mod tests;

use super::names::{declares, names_call};
use super::paths::form;
use super::{End, EndKind, Index};
use crate::facts::{Declaration, Site, SymbolKind};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Method};

/// The call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Call) -> Vec<End> {
    // A rule's globs were checked when the hand-off file was read (yak-graph spec HO-3).
    let globs: Vec<(Glob, &Method)> = rule
        .files
        .iter()
        .filter_map(|files| Glob::new(&files.glob).ok().map(|glob| (glob, &files.method)))
        .collect();
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            let method = match &string.site {
                Site::Argument(argument) => rule
                    .calls
                    .iter()
                    .find(|mapped| {
                        names_call(&mapped.name, &argument.call, argument.receiver.as_deref())
                            && mapped.argument == argument.position
                    })
                    .map(|mapped| &mapped.method),
                Site::Declared(_) if form(&string.value).is_some() => {
                    held(index, rule, &globs, &file.path, string.within.as_deref())
                }
                Site::Attribute { .. } | Site::Assigned(_) | Site::Declared(_) => None,
            };

            if let Some(method) = method {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::Call {
                        method: method.clone(),
                        path: form(&string.value),
                    },
                });
            }
        }
    }

    ends
}

/// The method of a value the rule says is a path: one an export's object holds, at any depth, a type's
/// member's, or a constant's in a file a glob matches.
fn held<'r>(
    index: &Index<'_>,
    rule: &'r Call,
    globs: &[(Glob, &'r Method)],
    path: &str,
    within: Option<&str>,
) -> Option<&'r Method> {
    let holders = holders(index, within);
    // An exported object's member is held by an object, not a type.
    let owner = within
        .and_then(|symbol| index.type_of(symbol))
        .and_then(|owner| index.declaration(&owner))
        .filter(|owner| owner.kind == SymbolKind::Type);

    rule.exports
        .iter()
        .find(|export| holders.iter().any(|holder| declares(&export.name, holder)))
        .or_else(|| {
            rule.types
                .iter()
                .find(|valued| owner.is_some_and(|owner| declares(&valued.name, owner)))
        })
        .map(|valued| &valued.method)
        .or_else(|| {
            globs
                .iter()
                .find(|(glob, _)| glob.matches(path))
                .map(|(_, method)| *method)
        })
}

/// The symbol a value is held by, and, where that is a member of an exported object, each object that
/// holds it in turn, out to the export (yak-graph spec FACT-9, RULE-3a). The walk takes no more steps
/// than the project declares symbols, so facts that nest a symbol in itself end it.
fn holders<'a>(index: &Index<'a>, within: Option<&str>) -> Vec<&'a Declaration> {
    let mut holders: Vec<&Declaration> = within
        .and_then(|symbol| index.declaration(symbol))
        .into_iter()
        .collect();

    while let Some(inner) = holders.last().filter(|inner| inner.kind == SymbolKind::Member)
        && holders.len() <= index.declared.len()
        && let Some(outer) = inner
            .within
            .as_deref()
            .and_then(|symbol| index.declaration(symbol))
            .filter(|outer| matches!(outer.kind, SymbolKind::Member | SymbolKind::Export))
    {
        holders.push(outer);
    }

    holders
}

//! The call ends an HTTP call rule makes: the string values of an export's object, of a type's members
//! and of the constants in some files, and the strings passed to some calls, each a request path with
//! the HTTP method the rule gives it, or any (yak-graph spec RULE-3).
//!
//! A path passed to a call that is not a constant, or a template that could be any path, gives a call
//! end with no path: a call made at run time, which matches nothing. A value an export, a type or a file
//! holds that is not a constant gives no end. An export's values are those of the export and of every
//! member of it, at any depth (yak-graph spec RULE-3a).
//!
//! A helper call the rule names as a format, passed at a position a call of the rule names, gives that
//! call its path: the helper's argument at the format's position is the call end, with the call's method,
//! and the helper call's result makes none, so each such call makes one end. Where the helper's argument
//! at that position is not a string the reader reported, the result stays a call end of no value
//! (yak-graph spec RULE-17).
//!
//! A call of the rule that names a method argument sends the method the same call gives there, any when
//! it is not a constant (yak-graph Python spec CALL-2). A call with no host, of a rule that sets same
//! origin, goes to the server the page came from, so it is matched in its own project first (yak-graph
//! Python spec CALL-3, LNK-2).

#[cfg(test)]
mod tests;

use super::names::{declares, names_call};
use super::paths::{form, hostless};
use super::routes::methods;
use super::{End, EndKind, Index};
use crate::facts::{Argument, Declaration, Site, StringUse, SymbolKind};
use crate::glob::Glob;
use crate::hand_off::rules::{Call, Mapped, Method};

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
            let sent: Vec<Method> = match &string.site {
                Site::Argument(argument) => called(rule, string, argument)
                    .map_or_else(Vec::new, |(mapped, call)| methods(file, string, call, mapped)),
                Site::Declared(_) if form(&string.value).is_some() => {
                    held(index, rule, &globs, &file.path, string.within.as_deref())
                        .into_iter()
                        .cloned()
                        .collect()
                }
                Site::Attribute { .. } | Site::Assigned(_) | Site::Declared(_) => Vec::new(),
            };
            let same_origin = rule.same_origin && hostless(&string.value);

            for method in sent {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::Call {
                        method,
                        path: form(&string.value),
                        same_origin,
                    },
                });
            }
        }
    }

    ends
}

/// The call of the rule a call's argument is the path of, and the call it names: an argument at the
/// position a call of the rule names, unless it is the result of a helper call the rule names as a format
/// whose argument at the format's position is a string; or that argument, when the helper call is passed at
/// such a position, with the call it is passed to (yak-graph spec RULE-3, RULE-17).
fn called<'r, 'a>(rule: &'r Call, string: &'a StringUse, argument: &'a Argument) -> Option<(&'r Mapped, &'a Argument)> {
    let mapped = |call: &'a Argument| {
        rule.calls
            .iter()
            .find(|mapped| {
                names_call(&mapped.name, &call.call, call.receiver.as_deref()) && mapped.argument == call.position
            })
            .map(|mapped| (mapped, call))
    };
    // The helper call's result, when the helper is a format given a string at the format's position.
    let result_of_format = string.helper.as_ref().is_some_and(|helper| {
        rule.formats.iter().any(|each| {
            names_call(&each.name, &helper.call, helper.receiver.as_deref()) && helper.strings.contains(&each.argument)
        })
    });
    // The string a format is given at the format's position.
    let given_to_format = rule.formats.iter().any(|each| {
        names_call(&each.name, &argument.call, argument.receiver.as_deref()) && each.argument == argument.position
    });
    let own = if result_of_format { None } else { mapped(argument) };

    own.or_else(|| string.passed.as_ref().filter(|_| given_to_format).and_then(mapped))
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

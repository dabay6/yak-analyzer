//! The procedure-call ends a procedure rule makes, and the procedures the SQL reader declares, which
//! need no rule (yak-graph spec RULE-5, LINK-3).
//!
//! A rule names a procedure by the argument of some calls, by the value assigned to a member in a
//! method that references a marker, or by any constant in such a method. In each form only a constant
//! shaped like a schema object's name counts, so a method's messages, its parameters' names and a
//! query's text are not taken for procedures; and only the calls' form gives an unknown procedure call,
//! for an argument that is not a constant.

#[cfg(test)]
mod tests;

use super::names::{names, names_call};
use super::{End, EndKind, Index};
use crate::facts::{File, Site, SymbolKind, Value};
use crate::hand_off::rules::{Name, Procedure};

/// The schema SQL Server puts an object in when a script names none.
const DEFAULT_SCHEMA: &str = "dbo";

/// A schema object's name as SQL Server compares it by default: its schema and its name, without
/// brackets and without regard to letter case (yak-graph spec SQL-2).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObjectName {
    /// The schema, in lower case.
    pub schema: String,
    /// The name, in lower case.
    pub name: String,
}

impl ObjectName {
    /// A name in the form it is compared in.
    fn new(schema: &str, name: &str) -> Self {
        Self {
            schema: schema.to_lowercase(),
            name: name.to_lowercase(),
        }
    }

    /// Reads a procedure's name as code writes it: one or two SQL identifiers joined by a dot, bracketed
    /// or not, with no spaces; a name with no schema is in `dbo` (yak-graph spec RULE-5, LINK-3).
    pub fn parse(text: &str) -> Option<Self> {
        let (first, after) = identifier(text)?;

        match after.strip_prefix('.') {
            Some(rest) => {
                let (second, after) = identifier(rest)?;

                after.is_empty().then(|| Self::new(first, second))
            }
            None => after.is_empty().then(|| Self::new(DEFAULT_SCHEMA, first)),
        }
    }
}

/// The procedure-call ends the rule makes of the project's facts.
pub fn ends(index: &Index<'_>, rule: &Procedure) -> Vec<End> {
    let mut ends = Vec::new();

    for file in index.files() {
        for string in &file.strings {
            let called = match &string.site {
                Site::Argument(argument) => rule.calls.iter().any(|call| {
                    names_call(&call.name, &argument.call, argument.receiver.as_deref())
                        && call.argument == argument.position
                }),
                _ => false,
            };
            let name = if called {
                match &string.value {
                    Value::Constant(text) => ObjectName::parse(text).map(Some),
                    // An argument a rule names that is not a constant is a procedure call made at run time.
                    Value::Template(_) | Value::Unknown => Some(None),
                }
            } else if marked(file, string.within.as_deref(), &string.site, rule) {
                if let Value::Constant(text) = &string.value {
                    ObjectName::parse(text).map(Some)
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(name) = name {
                ends.push(End {
                    place: index.place(&file.path, string.within.as_deref(), string.line),
                    kind: EndKind::ProcedureCall { name },
                });
            }
        }
    }

    ends
}

/// The procedures the project's scripts create or alter.
pub fn declared(index: &Index<'_>) -> Vec<End> {
    index
        .files()
        .iter()
        .flat_map(|file| {
            file.declarations
                .iter()
                .filter(|declaration| declaration.kind == SymbolKind::Procedure)
                .map(move |declaration| End {
                    place: index.place(&file.path, Some(&declaration.full_name()), declaration.line),
                    kind: EndKind::Procedure {
                        name: ObjectName::new(
                            declaration.namespace.as_deref().unwrap_or(DEFAULT_SCHEMA),
                            &declaration.name,
                        ),
                    },
                })
        })
        .collect()
}

/// Whether a string is assigned to a member the rule names, or is any constant, in a method whose
/// references include the marker the rule gives with it.
fn marked(file: &File, within: Option<&str>, site: &Site, rule: &Procedure) -> bool {
    let Some(within) = within else {
        return false;
    };
    let refers = |marker: &Name| {
        file.references
            .iter()
            .any(|reference| reference.within.as_deref() == Some(within) && names(marker, &reference.to))
    };

    rule.members
        .iter()
        .any(|member| matches!(site, Site::Assigned(assigned) if *assigned == member.member) && refers(&member.marker))
        || rule.constants.iter().any(&refers)
}

/// A SQL identifier at the start of text, bracketed or not, with no spaces, and the text after it. One
/// that is not bracketed begins with a letter or `_`, so a variable such as `@id` is not one.
fn identifier(text: &str) -> Option<(&str, &str)> {
    if let Some(inner) = text.strip_prefix('[') {
        let (name, after) = inner.split_once(']')?;

        (!name.is_empty() && !name.chars().any(char::is_whitespace)).then_some((name, after))
    } else {
        let (name, after) = text.split_at(text.find('.').unwrap_or(text.len()));
        let mut characters = name.chars();
        let regular = characters
            .next()
            .is_some_and(|first| first.is_alphabetic() || first == '_')
            && characters.all(|character| character.is_alphanumeric() || matches!(character, '_' | '@' | '#' | '$'));

        regular.then_some((name, after))
    }
}

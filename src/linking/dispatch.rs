//! The links a mediator makes: a type that implements a dispatch rule's generic handler type handles
//! the message type at the rule's position among its type arguments, and every place that references
//! the message type, through one of the rule's calls when it names any, reaches the handler type and
//! its handling members, those with the names the rule gives (yak-graph spec RULE-4).
//!
//! The handling members are found by name, since the handler type is often a package's, which a
//! source-only reader leaves unresolved, so no interface member can be seen. A message with several
//! handlers reaches each of them, each link exact.

#[cfg(test)]
mod tests;

use super::names::names;
use super::{Index, Link, LinkKind, State};
use crate::facts::{SymbolKind, Target};
use crate::hand_off::rules::Dispatch;

/// The dispatch links the rule makes in the project.
pub fn links(index: &Index<'_>, rule: &Dispatch) -> Vec<Link> {
    let Ok(position) = usize::try_from(rule.message) else {
        return Vec::new();
    };
    let mut links = Vec::new();

    for file in index.files() {
        for relation in &file.relations {
            let Some(message) = relation.arguments.get(position) else {
                continue;
            };
            let Some((path, handler)) = index
                .find(&relation.from)
                .filter(|(_, declaration)| declaration.kind == SymbolKind::Type)
            else {
                continue;
            };

            if !names(&rule.handler, &relation.to) {
                continue;
            }

            let mut handling = vec![index.place(path, Some(&relation.from), handler.line)];

            for method in &rule.handles {
                let member = format!("{}.{method}", relation.from);

                if let Some((path, declaration)) = index.find(&member) {
                    handling.push(index.place(path, Some(&member), declaration.line));
                }
            }

            for sender in index.files() {
                for reference in &sender.references {
                    let sent = rule.sends.is_empty()
                        || reference
                            .call
                            .as_ref()
                            .is_some_and(|argument| rule.sends.iter().any(|send| names(send, &argument.call)));

                    if sent && same(&reference.to, message) {
                        let from = index.place(&sender.path, reference.within.as_deref(), reference.line);

                        links.extend(handling.iter().map(|to| Link {
                            from: from.clone(),
                            to: to.clone(),
                            kind: LinkKind::Dispatch,
                            state: State::Exact,
                        }));
                    }
                }
            }
        }
    }

    links
}

/// Whether two uses may name one symbol: when a full name one may have is one the other may have too
/// (yak-graph spec RULE-1, CS-3).
fn same(one: &Target, other: &Target) -> bool {
    let theirs = full_names(other);

    full_names(one).iter().any(|name| theirs.contains(name))
}

/// The full names a use may have: its full name when the reader resolved it, and otherwise its name
/// under each namespace its file brings in, or as written.
fn full_names(target: &Target) -> Vec<String> {
    match &target.full {
        Some(full) => vec![full.clone()],
        None => target
            .namespaces
            .iter()
            .map(|namespace| format!("{namespace}.{}", target.name))
            .chain([target.name.clone()])
            .collect(),
    }
}

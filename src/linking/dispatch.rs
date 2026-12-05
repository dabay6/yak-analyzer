//! The links a mediator makes: a type that implements a dispatch rule's generic handler type handles
//! the message type at the rule's position among its type arguments, and every place that references
//! the message type, through one of the rule's calls when it names any, reaches the handler type and
//! its handling members, those with the names the rule gives (yak-graph spec RULE-4).
//!
//! The handling members are found by name, since the handler type is often a package's, which a
//! source-only reader leaves unresolved, so no interface member can be seen. A message with several
//! handlers reaches each of them, each link exact; a sender whose message may be several message
//! types, as an unresolved name its file brings in under two namespaces, reaches the handlers of each,
//! each link ambiguous when those message types have different handlers. A handler type listed more
//! than once is reached once.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::names::{names, names_call};
use super::{Index, Link, LinkKind, Place, State};
use crate::facts::{SymbolKind, Target};
use crate::hand_off::rules::Dispatch;

/// A type that implements the rule's handler type.
struct Handler<'a> {
    /// The message type it handles.
    message: &'a Target,
    /// Its place, then each of its handling members' places.
    handling: Vec<Place>,
}

/// The dispatch links the rule makes in the project.
pub fn links(index: &Index<'_>, rule: &Dispatch) -> Vec<Link> {
    let handlers = handlers(index, rule);
    let mut links = Vec::new();

    for (at, handler) in handlers.iter().enumerate() {
        for sender in index.files() {
            for reference in &sender.references {
                let sent = rule.sends.is_empty()
                    || reference.call.as_ref().is_some_and(|argument| {
                        rule.sends
                            .iter()
                            .any(|send| names_call(send, &argument.call, argument.receiver.as_deref()))
                    });

                if !sent || shared(&reference.to, handler.message).is_none() {
                    continue;
                }

                // A handler type listed more than once, as the parts of a partial type or as a type
                // that handles several of the message types, is reached once.
                if handlers[..at].iter().any(|earlier| {
                    earlier.handling == handler.handling && shared(&reference.to, earlier.message).is_some()
                }) {
                    continue;
                }

                // A message that may be more than one message type reaches the handlers of each,
                // and none is chosen when those message types have different handlers (yak-graph
                // spec LINK-5, CS-3).
                let matched: Vec<&Handler<'_>> = handlers
                    .iter()
                    .filter(|other| shared(&reference.to, other.message).is_some())
                    .collect();
                let mut reached: BTreeMap<String, BTreeSet<&Vec<Place>>> = BTreeMap::new();

                for other in &matched {
                    if let Some(message) = shared(&reference.to, other.message) {
                        reached.entry(message).or_default().insert(&other.handling);
                    }
                }

                let ambiguous = reached.values().any(|targets| Some(targets) != reached.values().next());
                let from = index.place(&sender.path, reference.within.as_deref(), reference.line);

                links.extend(handler.handling.iter().map(|to| Link {
                    from: from.clone(),
                    to: to.clone(),
                    kind: LinkKind::Dispatch,
                    state: if ambiguous {
                        let mut others: Vec<Place> = Vec::new();

                        for other in matched.iter().flat_map(|other| &other.handling) {
                            if other != to && !others.contains(other) {
                                others.push(other.clone());
                            }
                        }

                        State::Ambiguous { others }
                    } else {
                        State::Exact
                    },
                }));
            }
        }
    }

    links
}

/// The types that implement the rule's handler type, each with the message type it handles.
fn handlers<'a>(index: &Index<'a>, rule: &Dispatch) -> Vec<Handler<'a>> {
    let Ok(position) = usize::try_from(rule.message) else {
        return Vec::new();
    };
    let mut handlers = Vec::new();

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

            handlers.push(Handler { message, handling });
        }
    }

    handlers
}

/// A full name both uses may have, when they may name one symbol (yak-graph spec RULE-1, CS-3).
fn shared(one: &Target, other: &Target) -> Option<String> {
    let theirs = full_names(other);

    full_names(one).into_iter().find(|name| theirs.contains(name))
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

//! How a name in a rule matches a symbol: one a file declares, or one a use names, resolved or not
//! (yak-graph spec RULE-1, RULE-10).
//!
//! A name with no namespace matches a symbol's simple name, and one with a qualifier a full name that is
//! the name or ends with a dot and the name, so `CommandType.StoredProcedure` matches
//! `System.Data.CommandType.StoredProcedure` and `Acme.Data.Run` does not match `Acme.DataRun`; a
//! name with an arity matches only a symbol with that many type parameters or arguments. A use the
//! reader could not resolve matches a name with a namespace when it is written as the name, or is the
//! name once one of the namespaces its file brings in is put before it (yak-graph spec CS-3).

#[cfg(test)]
mod tests;

use crate::facts::{Declaration, Target};
use crate::hand_off::rules::Name;

/// Whether the rule's name names a symbol a file declares.
pub fn declares(name: &Name, declaration: &Declaration) -> bool {
    arity_fits(name, declaration.arity)
        && match &name.qualifier {
            None => declaration.name == name.simple,
            Some(_) => ends_with(&declaration.full_name(), &written(name)),
        }
}

/// Whether the rule's name names the symbol a use names.
pub fn names(name: &Name, target: &Target) -> bool {
    if !arity_fits(name, target.arity) {
        return false;
    }

    match (&name.qualifier, &target.full) {
        (None, full) => last_part(full.as_deref().unwrap_or(target.name.as_str())) == name.simple,
        (Some(_), Some(full)) => ends_with(full, &written(name)),
        (Some(_), None) => {
            let wanted = written(name);

            target.name == wanted
                || target
                    .namespaces
                    .iter()
                    .any(|namespace| format!("{namespace}.{}", target.name) == wanted)
        }
    }
}

/// Whether a full name is the name wanted, or ends with a dot and the name wanted.
fn ends_with(full: &str, wanted: &str) -> bool {
    full.strip_suffix(wanted)
        .is_some_and(|before| before.is_empty() || before.ends_with('.'))
}

/// Whether a symbol's arity is the one the rule's name gives, when it gives one.
fn arity_fits(name: &Name, arity: u32) -> bool {
    name.arity.is_none_or(|wanted| wanted == arity)
}

/// The rule's name in full: its qualifier, then its simple name.
fn written(name: &Name) -> String {
    match &name.qualifier {
        Some(qualifier) => format!("{qualifier}.{}", name.simple),
        None => name.simple.clone(),
    }
}

/// The last part of a dotted name.
fn last_part(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

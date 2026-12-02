//! The call sites that may reach a changed or affected place, which a person checks by hand, and the cut
//! that keeps an answer to its limit (yak-graph spec IMP-4, IMP-6).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Affected, Cut, Possible, Symbols, at, order};
use crate::linking::{EndKind, Graph, Place};

/// The most places an answer lists, the affected places and those that may be affected together
/// (yak-graph spec IMP-6).
const LIMIT: usize = 500;

/// The call sites that may reach a changed or affected place, in the order of their places: when a
/// route is changed or affected, every HTTP call made at run time and every one with a constant path that
/// matched nothing; when a procedure is, every procedure run by a name from run time and every call by a
/// name that matched nothing. A call site at a place already changed or affected is left out
/// (yak-graph spec IMP-4).
pub fn places(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    changed: &[Place],
    affected: &[Affected],
) -> Vec<Possible> {
    let touched: BTreeSet<Place> = changed
        .iter()
        .cloned()
        .chain(affected.iter().map(|affected| affected.place.clone()))
        .collect();
    let route = holds(graph, symbols, &touched, |kind| matches!(kind, EndKind::Route { .. }));
    let procedure = holds(graph, symbols, &touched, |kind| {
        matches!(kind, EndKind::Procedure { .. })
    });
    let unknown = graph
        .ends
        .iter()
        .filter(|end| {
            matches!(
                end.kind,
                EndKind::Call { path: None, .. } | EndKind::ProcedureCall { name: None }
            )
        })
        .map(|end| Possible {
            end: end.clone(),
            unknown: Vec::new(),
        });
    let unmatched = graph.unmatched.iter().map(|unmatched| Possible {
        end: unmatched.end.clone(),
        unknown: unmatched.unknown.clone(),
    });
    let mut possible: Vec<Possible> = unknown
        .chain(unmatched)
        .filter(|possible| match possible.end.kind {
            EndKind::Call { .. } => route,
            EndKind::ProcedureCall { .. } => procedure,
            EndKind::Route { .. }
            | EndKind::Procedure { .. }
            | EndKind::Dependency { .. }
            | EndKind::Publication { .. } => false,
        })
        .filter(|possible| !touched.contains(&at(symbols, &possible.end.place)))
        .collect();

    possible.sort_by(|one, other| {
        order(&one.end.place)
            .cmp(&order(&other.end.place))
            .then_with(|| one.end.cmp(&other.end))
    });
    possible
}

/// Whether a changed or affected place holds an end of the kind asked for.
fn holds(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    touched: &BTreeSet<Place>,
    kind: fn(&EndKind) -> bool,
) -> bool {
    graph
        .ends
        .iter()
        .any(|end| kind(&end.kind) && touched.contains(&at(symbols, &end.place)))
}

/// Cuts an answer at its limit: the affected places first, in their order, then the places that may be
/// affected, in the room left. It says how many of each it left out, and nothing when it left none out
/// (yak-graph spec IMP-6).
pub fn cut(affected: &mut Vec<Affected>, possible: &mut Vec<Possible>) -> Option<Cut> {
    let left = affected.len().saturating_sub(LIMIT);

    affected.truncate(LIMIT);

    let room = LIMIT - affected.len();
    let cut = Cut {
        affected: left,
        possible: possible.len().saturating_sub(room),
    };

    possible.truncate(room);

    (cut.affected > 0 || cut.possible > 0).then_some(cut)
}

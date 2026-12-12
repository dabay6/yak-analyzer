//! The call sites that may reach a changed or affected place, which a person checks by hand, and the cut
//! that keeps an answer to its limit (yak-graph spec IMP-4, IMP-6).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Affected, Cut, DIRECT, Possible, Symbols, at, order};
use crate::linking::{EndKind, Graph, Place};

/// The most places an answer lists, the affected places and those that may be affected together
/// (yak-graph spec IMP-6).
const LIMIT: usize = 500;

/// The call sites that may reach a changed or affected place, in the order of their places: when a
/// route is changed or affected, every HTTP call made at run time and every one with a constant path that
/// matched nothing; when a procedure is, every procedure run by a name from run time and every call by a
/// name that matched nothing. A route or procedure counts when it is one of the places reached, and a
/// call site already listed is left out (yak-graph spec IMP-4; impact closeness spec DIRECT-3).
pub fn places(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    reached: &BTreeSet<Place>,
    listed: &BTreeSet<Place>,
) -> Vec<Possible> {
    let route = holds(graph, symbols, reached, |kind| matches!(kind, EndKind::Route { .. }));
    let procedure = holds(graph, symbols, reached, |kind| {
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
        .filter(|possible| !listed.contains(&at(symbols, &possible.end.place)))
        .collect();

    possible.sort_by(|one, other| {
        order(&one.end.place)
            .cmp(&order(&other.end.place))
            .then_with(|| one.end.cmp(&other.end))
    });
    possible
}

/// Whether one of the places reached holds an end of the kind asked for.
fn holds(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    reached: &BTreeSet<Place>,
    kind: fn(&EndKind) -> bool,
) -> bool {
    graph
        .ends
        .iter()
        .any(|end| kind(&end.kind) && reached.contains(&at(symbols, &end.place)))
}

/// Cuts an answer at its limit. The affected places, each given in their order with the length of the
/// chain it shows and the length of its shortest chain of any kind, are kept first, by rank: every
/// certain place before every uncertain one, and within each a shorter chain shown first, places of one
/// rank in their order; those kept are listed in their order. The places that may be affected take the
/// room left, in their order. It says how many of each it left out, and how many direct uses among them,
/// a place either of whose chains is a direct use's, and nothing when it left none out. Asked for the
/// direct uses, it cuts no affected place, and the places that may be affected have the limit to
/// themselves (yak-graph spec IMP-6; impact closeness spec NEAR-1 to NEAR-3, TOTAL-2, DIRECT-1,
/// DIRECT-3).
pub fn cut(
    affected: Vec<(usize, usize, Affected)>,
    possible: &mut Vec<Possible>,
    direct: bool,
) -> (Vec<Affected>, Option<Cut>) {
    let mut ranked = affected;

    // The sort is stable, so places of one rank keep their order.
    ranked.sort_by_key(|(length, _, affected)| (affected.ambiguous, *length));

    let keep = if direct { ranked.len() } else { LIMIT.min(ranked.len()) };
    let dropped = ranked.split_off(keep);
    let mut kept: Vec<Affected> = ranked.into_iter().map(|(_, _, affected)| affected).collect();

    kept.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    let room = if direct { LIMIT } else { LIMIT - kept.len() };
    let cut = Cut {
        affected: dropped.len(),
        possible: possible.len().saturating_sub(room),
        direct: dropped
            .iter()
            .filter(|(shown, nearest, _)| *shown <= DIRECT || *nearest <= DIRECT)
            .count(),
    };

    possible.truncate(room);

    (kept, (cut.affected > 0 || cut.possible > 0).then_some(cut))
}

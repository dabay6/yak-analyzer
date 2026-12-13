//! An answer as one JSON document, which yak reads (yak-graph spec CMD-1, VERS-1).
//!
//! The document holds the store's name, the question, the places it changes, each affected place with
//! its chain and whether only an ambiguous link reaches it, the call sites that may reach a changed
//! place, the cut, each project as it was read, and how many call ends matched nothing; asked for the
//! direct uses, the question says so, and the document what those leave out. An object's keys are
//! sorted, so the same answer always prints the same bytes (yak-graph spec CMD-4; impact closeness spec
//! TOTAL-2, DIRECT-4, LATER-2).

#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use super::Report;
use crate::impact::{Affected, How, Possible, Step};
use crate::linking::json;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

/// The answer's document.
pub fn printed(report: &Report<'_>) -> Value {
    let answer = report.answer;
    let mut document = json!({
        "store": report.store,
        "question": {
            "project": report.question.project,
            "path": report.question.path,
            "symbol": report.question.symbol,
        },
        "changed": answer.changed.iter().map(json::place).collect::<Vec<_>>(),
        "affected": answer.affected.iter().map(affected).collect::<Vec<_>>(),
        "possible": answer.possible.iter().map(possible).collect::<Vec<_>>(),
        "cut": answer.cut.as_ref().map(|cut| json!({
            "affected": cut.affected,
            "possible": cut.possible,
            "direct": cut.direct,
        })),
        "projects": report.seen.iter().map(seen).collect::<Vec<_>>(),
        "unmatched": unmatched(&report.unmatched),
    });

    // Only an answer asked for with `--direct` has these keys, so any other keeps its shape; it lists every
    // re-export statement too, so it names nothing it leaves out (impact closeness spec DIRECT-4, LATER-2;
    // re-export spec OUT-1).
    if report.question.direct {
        document["question"]["direct"] = json!(true);
        document["notListed"] = json!([]);
    }

    document
}

/// An affected place, with its chain and whether only an ambiguous link reaches it.
fn affected(affected: &Affected) -> Value {
    json!({
        "place": json::place(&affected.place),
        "chain": affected.chain.iter().map(step).collect::<Vec<_>>(),
        "ambiguous": affected.ambiguous,
    })
}

/// One step of a chain: its place, and how it was reached from the step before.
fn step(step: &Step) -> Value {
    json!({
        "place": json::place(&step.place),
        "how": how(&step.how),
    })
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `candidate` with the other candidates' places, a `link` of a kind and state, or `published`
/// as the package the step before is part of.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
        How::Reference => json!({ "kind": "reference" }),
        How::Implements => json!({ "kind": "implements" }),
        How::Through { member, ambiguous } => json!({
            "kind": "through",
            "member": member,
            "ambiguous": ambiguous,
        }),
        How::Candidate { others } => json!({
            "kind": "candidate",
            "others": others.iter().map(json::place).collect::<Vec<_>>(),
        }),
        How::Link { kind, state } => json!({
            "kind": "link",
            "link": json::link_kind(kind),
            "state": json::state(state),
        }),
        How::Published => json!({ "kind": "published" }),
    }
}

/// A call site that may reach a changed place, with the projects that could hold its match but were not
/// read whole.
fn possible(possible: &Possible) -> Value {
    json!({
        "end": json::end(&possible.end),
        "unknown": possible.unknown,
    })
}

/// A project as it was read: its folder, commit and changes not committed (`null` when git could not
/// tell), its files not read, the files that did not parse, what a reader did not follow, and how many
/// names were not resolved.
fn seen(seen: &Seen<'_>) -> Value {
    let state = seen.checkout.state.as_ref();

    json!({
        "id": seen.id,
        "folder": seen.checkout.folder.display().to_string(),
        "commit": state.and_then(|state| state.commit.as_deref()),
        "changed": state.map(|state| state.changed),
        "skips": seen.skips.iter().map(skip).collect::<Vec<_>>(),
        "unparsed": seen
            .unparsed
            .iter()
            .map(|file| json!({ "path": file.path, "reason": file.reason }))
            .collect::<Vec<_>>(),
        "notes": seen
            .notes
            .iter()
            .map(|note| json!({ "path": note.path, "text": note.text }))
            .collect::<Vec<_>>(),
        "unresolved": seen.unresolved,
    })
}

/// Files of a project not read: the reader whose files they are, or `null` for all of them, and why with
/// the fix.
fn skip(skip: &Skip) -> Value {
    match skip {
        Skip::Whole(line) => json!({ "reader": null, "line": line }),
        Skip::Part { reader, line } => json!({ "reader": reader, "line": line }),
    }
}

/// How many call ends matched nothing, of each kind.
fn unmatched(unmatched: &Unmatched) -> Value {
    json!({
        "httpCalls": unmatched.http_calls,
        "procedureCalls": unmatched.procedure_calls,
        "dependencies": unmatched.dependencies,
    })
}

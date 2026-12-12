//! An answer as text, for a person at a terminal (yak-graph spec CMD-1, IMP-3 to IMP-6).
//!
//! The places are grouped by project, then by file, in the answer's order; each affected place shows the
//! chain that reaches it, a step a line, and each call site that may reach a changed place says what
//! kind of call it is. Then each project as it was read, how many call ends matched nothing, and the cut,
//! pointing to `--direct` when it left a direct use out. The heading of the affected places counts them all,
//! or the direct uses. An answer with nothing affected says that nothing else depends on the place only
//! when nothing was missed (yak-graph spec IMP-5; impact closeness spec TOTAL-1, TOTAL-2, DIRECT-4,
//! LATER-2).

#[cfg(test)]
mod tests;

use super::Report;
use crate::impact::{Affected, How, Possible};
use crate::linking::json::{method_text, name_text, path_text};
use crate::linking::{EndKind, LinkKind, Place, State};
use crate::readers::run::Skip;
use crate::store_reading::Seen;

/// The answer's text, its lines joined by line breaks.
pub fn printed(report: &Report<'_>) -> String {
    let answer = report.answer;
    let question = report.question;
    let mut lines = vec![format!(
        "Impact of {} {}{}, in the store {}",
        question.project,
        question.path,
        question.symbol.map_or_default(|symbol| format!(" {symbol}")),
        report.store
    )];

    lines.push(String::new());
    lines.push(format!("Changed: {}", answer.changed.len()));
    grouped(&mut lines, answer.changed.iter().map(|place| (place, Vec::new())));

    lines.push(String::new());
    lines.push(heading(report));

    // The direct uses leave out re-export statements, which an edit may need too (impact closeness spec
    // LATER-2).
    if question.direct {
        lines.push(
            "  Re-export statements (`export ... from`, `export * from`, an import exported again) are not listed; \
             an edit such as a rename may need them too."
                .to_owned(),
        );
    }

    if answer.affected.is_empty() {
        lines.push(if report.short() {
            "  Nothing else was found to depend on it in what was read; what was not seen is below.".to_owned()
        } else {
            "  Nothing else depends on it.".to_owned()
        });
    }

    grouped(
        &mut lines,
        answer
            .affected
            .iter()
            .map(|affected| (&affected.place, chain(affected))),
    );

    lines.push(String::new());
    lines.push(format!("May be affected, to check by hand: {}", answer.possible.len()));
    grouped(
        &mut lines,
        answer
            .possible
            .iter()
            .map(|possible| (&possible.end.place, vec![call(possible)])),
    );

    lines.push(String::new());
    lines.push("Read".to_owned());

    for seen in &report.seen {
        read(&mut lines, seen);
    }

    let unmatched = &report.unmatched;

    lines.push(String::new());
    lines.push(format!(
        "Call ends that matched nothing: {} HTTP calls, {} procedure calls, {} dependencies",
        unmatched.http_calls, unmatched.procedure_calls, unmatched.dependencies
    ));

    if let Some(cut) = &answer.cut {
        lines.push(format!(
            "The answer is cut: {} affected places and {} places that may be affected are left out.",
            cut.affected, cut.possible
        ));

        // Only an answer asked for without `--direct` that left a direct use out points to it (impact
        // closeness spec TOTAL-2).
        if cut.direct > 0 && !question.direct {
            lines.push(format!(
                "{} of the affected places left out are direct uses: `--direct` lists every direct use of the \
                 change, uncut.",
                cut.direct
            ));
        }
    }

    lines.join("\n")
}

/// The affected places' heading: how many there are in all, with how many are shown when the answer is
/// cut; or, asked for the direct uses, how many of those (impact closeness spec TOTAL-1, DIRECT-4).
fn heading(report: &Report<'_>) -> String {
    let answer = report.answer;
    let shown = answer.affected.len();
    let left = answer.cut.as_ref().map_or(0, |cut| cut.affected);

    if report.question.direct {
        format!("Direct uses: {shown}")
    } else if left > 0 {
        format!("Affected: {} (the nearest {shown} shown)", shown + left)
    } else {
        format!("Affected: {shown}")
    }
}

/// Lists places grouped by project, then by file, as they come: a heading when the project or the file
/// changes, then the place's line and symbol (or the whole file, or a line outside every symbol), and the
/// lines given under it.
fn grouped<'p>(lines: &mut Vec<String>, places: impl Iterator<Item = (&'p Place, Vec<String>)>) {
    let mut current: Option<(&str, &str)> = None;

    for (place, under) in places {
        if current.map(|(project, _)| project) != Some(place.project.as_str()) {
            lines.push(format!("  {}", place.project));
        }

        if current != Some((place.project.as_str(), place.file.as_str())) {
            lines.push(format!("    {}", place.file));
        }

        current = Some((&place.project, &place.file));
        lines.push(match (&place.symbol, place.line) {
            (Some(symbol), line) => format!("      {line}  {symbol}"),
            (None, 0) => "      the whole file".to_owned(),
            (None, line) => format!("      {line}  outside every symbol"),
        });
        lines.extend(under.into_iter().map(|line| format!("        {line}")));
    }
}

/// An affected place's chain, a step a line, from the changed place; first whether only an ambiguous
/// link reaches it.
fn chain(affected: &Affected) -> Vec<String> {
    let mut lines = Vec::new();

    if affected.ambiguous {
        lines.push("only an ambiguous link reaches it".to_owned());
    }

    for (number, step) in affected.chain.iter().enumerate() {
        lines.push(format!("{}. {}: {}", number + 1, shown(&step.place), how(&step.how)));
    }

    lines
}

/// A place in one line: its project, its file, and its line and symbol where it has them.
fn shown(place: &Place) -> String {
    match &place.symbol {
        Some(symbol) => format!("{} {}:{} {symbol}", place.project, place.file, place.line),
        None if place.line > 0 => format!("{} {}:{}", place.project, place.file, place.line),
        None => format!("{} {}", place.project, place.file),
    }
}

/// How a step's place was reached from the step before.
fn how(how: &How) -> String {
    match how {
        How::Changed => "changed".to_owned(),
        How::Reference => "references the step before".to_owned(),
        How::Implements => "implements, extends or overrides the step before".to_owned(),
        How::Through { member, ambiguous } => format!(
            "uses {member}, which the step before implements or overrides{}",
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Candidate { others } if others.is_empty() => {
            "may reference the step before, the one candidate the reader could not confirm".to_owned()
        }
        How::Candidate { others } => format!(
            "may reference the step before, one of several candidates with {}",
            others.iter().map(shown).collect::<Vec<_>>().join(", ")
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before is part of".to_owned(),
    }
}

/// What made a link, in words.
fn link(kind: &LinkKind) -> String {
    match kind {
        LinkKind::Http => "an HTTP link".to_owned(),
        LinkKind::Dispatch => "a dispatch link".to_owned(),
        LinkKind::Procedure => "a procedure link".to_owned(),
        LinkKind::Package { range, version } => format!(
            "a package link (asks for {}, publishes {})",
            range.as_deref().unwrap_or("any version"),
            version.as_deref().unwrap_or("no version")
        ),
    }
}

/// A link's state, in words.
fn linked(state: &State) -> String {
    match state {
        State::Exact => "exact".to_owned(),
        State::Ambiguous { others } => format!(
            "ambiguous with {}",
            others.iter().map(shown).collect::<Vec<_>>().join(", ")
        ),
    }
}

/// What a call site that may reach a changed place is, and where its match may be.
fn call(possible: &Possible) -> String {
    let what = match &possible.end.kind {
        EndKind::Call { path: None, .. } => "an HTTP call made at run time".to_owned(),
        EndKind::Call {
            method,
            path: Some(path),
            ..
        } => format!(
            "an HTTP call to {}{} that matched no route",
            method_text(method).map_or_default(|method| format!("{method} ")),
            path_text(path)
        ),
        EndKind::ProcedureCall { name: None } => "a procedure call made at run time".to_owned(),
        EndKind::ProcedureCall { name: Some(name) } => {
            format!("a call of the procedure {} that matched none", name_text(name))
        }
        EndKind::Route { .. }
        | EndKind::Procedure { .. }
        | EndKind::Dependency { .. }
        | EndKind::Publication { .. } => "a link end".to_owned(),
    };

    if possible.unknown.is_empty() {
        what
    } else {
        format!(
            "{what}; its match may be in {}, not read whole",
            possible.unknown.join(", ")
        )
    }
}

/// A project as it was read: its folder, its commit and changes, and what its reading missed.
fn read(lines: &mut Vec<String>, seen: &Seen<'_>) {
    lines.push(format!("  {}: {}", seen.id, seen.checkout.folder.display()));
    lines.push(match &seen.checkout.state {
        Some(state) => format!(
            "    {}{}",
            state
                .commit
                .as_deref()
                .map_or_else(|| "no commit yet".to_owned(), |commit| format!("at {commit}")),
            if state.changed {
                ", with changes not committed"
            } else {
                ""
            }
        ),
        None => "    git could not tell its commit".to_owned(),
    });

    for skip in seen.skips {
        lines.push(match skip {
            Skip::Whole(line) => format!("    not read: {line}"),
            Skip::Part { reader, line } => format!("    not read, the files of {reader}: {line}"),
        });
    }

    for file in seen.unparsed {
        lines.push(format!("    did not parse: {}: {}", file.path, file.reason));
    }

    for note in seen.notes {
        lines.push(format!("    not followed: {}: {}", note.path, note.text));
    }

    if seen.unresolved > 0 {
        lines.push(format!("    names not resolved: {}", seen.unresolved));
    }
}

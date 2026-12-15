//! The places a question changes, or the line that refuses it (yak-graph spec IMP-1, IMP-2).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use super::{Question, Symbols, at, order};
use crate::facts::Declaration;
use crate::linking::{Place, Project};
use crate::stop::Stop;

/// The places the question changes, in the order of their places: for a file, the file as a whole and
/// each symbol it declares; for a symbol, that symbol; and with each symbol, every symbol declared within
/// it. The question is refused when the graph holds no such project, file or symbol, or when the
/// symbol's name matches more than one symbol the file declares.
pub fn changed(
    projects: &[Project<'_>],
    symbols: &BTreeMap<&str, Symbols<'_>>,
    question: &Question<'_>,
) -> Result<Vec<Place>, Stop> {
    let Some(project) = projects.iter().find(|project| project.id == question.project) else {
        return Err(Stop::new(format!(
            "no project {} in the hand-off file; give the id of a project it lists",
            question.project
        )));
    };
    let Some(file) = project.facts.files.iter().find(|file| file.path == question.path) else {
        return Err(Stop::new(format!(
            "no file {} in the project {}; give its path from the project's root, as git lists it",
            question.path, project.id
        )));
    };
    let declared: BTreeSet<String> = file.declarations.iter().map(Declaration::full_name).collect();
    let starts: Vec<&String> = match question.symbol {
        None => declared.iter().collect(),
        Some(symbol) => {
            // A symbol is written as its full name, or the end of it after a `.`; a full name written whole
            // picks its symbol, even where it is the end of another's.
            let suffix = format!(".{symbol}");
            let matched: Vec<&String> = match declared.get(symbol) {
                Some(name) => vec![name],
                None => declared.iter().filter(|name| name.ends_with(&suffix)).collect(),
            };

            match matched.len() {
                1 => matched,
                0 => {
                    return Err(Stop::new(format!(
                        "no symbol {symbol} in {} of the project {}; it declares {}",
                        file.path,
                        project.id,
                        listed(&declared)
                    )));
                }
                _ => {
                    return Err(Stop::new(format!(
                        "the symbol {symbol} names more than one in {} of the project {}: {}; give the namespace \
                         before it",
                        file.path,
                        project.id,
                        listed(matched)
                    )));
                }
            }
        }
    };
    let own = &symbols[project.id];
    let place = |symbol: Option<&String>| Place {
        project: project.id.to_owned(),
        file: file.path.clone(),
        symbol: symbol.cloned(),
        line: 0,
    };
    let mut changed: Vec<Place> = Vec::new();

    if question.symbol.is_none() {
        changed.push(place(None));
    }

    for start in starts {
        for symbol in iter::once(start.clone()).chain(own.members(start)) {
            changed.push(at(symbols, &place(Some(&symbol))));
        }
    }

    changed.sort_by(|one, other| order(one).cmp(&order(other)));
    changed.dedup();

    Ok(changed)
}

/// The names given, joined by commas, or words saying there are none.
fn listed<'n>(names: impl IntoIterator<Item = &'n String>) -> String {
    let names: Vec<&str> = names.into_iter().map(String::as_str).collect();

    if names.is_empty() {
        "no symbol".to_owned()
    } else {
        names.join(", ")
    }
}

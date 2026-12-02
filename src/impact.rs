//! What a change affects: every place in the store's projects that depends on a changed place, directly
//! or through other places, to any depth (yak-graph spec IMP-1 to IMP-6).
//!
//! A question names a project, a file in it and optionally a symbol that file declares. It changes the
//! file as a whole and every symbol it declares, or the symbol; and with each symbol, every symbol
//! declared within it (yak-graph spec IMP-1, IMP-2). A symbol is one place in its project, at its
//! declaration in the first file that declares it, as the links find it; code outside every symbol is one
//! place, its whole file, at line 0.

mod question;

use std::collections::{BTreeMap, BTreeSet};

use crate::facts::{Declaration, Facts};
use crate::linking::Place;

/// What is asked: a project, a file in it, and optionally a symbol that file declares (yak-graph spec
/// IMP-2).
pub struct Question<'a> {
    /// The project's id.
    pub project: &'a str,
    /// The file's path from the project's root, with `/` between folders, as git lists it.
    pub path: &'a str,
    /// The symbol, as its language names it: its full name, or the end of it after a `.`, when that
    /// matches one symbol the file declares.
    pub symbol: Option<&'a str>,
}

/// One project's symbols, each by its full name at the first file that declares it.
struct Symbols<'a> {
    /// Each full name, with the first file that declares it and its declaration there.
    declared: BTreeMap<String, (&'a str, &'a Declaration)>,
}

impl<'a> Symbols<'a> {
    /// Finds each symbol the project's files declare.
    fn new(facts: &'a Facts) -> Self {
        let mut declared = BTreeMap::new();

        for file in &facts.files {
            for declaration in &file.declarations {
                declared
                    .entry(declaration.full_name())
                    .or_insert((file.path.as_str(), declaration));
            }
        }

        Self { declared }
    }

    /// Every symbol declared within the one given, at any depth. Each is found once, and never the one
    /// given, so facts that nest a symbol in itself end the search.
    fn members(&self, symbol: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut outer = vec![symbol.to_owned()];

        while let Some(current) = outer.pop() {
            for (name, (_, declaration)) in &self.declared {
                if declaration.within.as_deref() == Some(current.as_str())
                    && name != symbol
                    && found.insert(name.clone())
                {
                    outer.push(name.clone());
                }
            }
        }

        found
    }
}

/// A place as an answer holds it: a symbol its project declares at its declaration, another symbol where
/// it is used, and code outside every symbol as its whole file, at line 0.
fn at(symbols: &BTreeMap<&str, Symbols<'_>>, place: &Place) -> Place {
    let declared = place
        .symbol
        .as_deref()
        .and_then(|symbol| symbols.get(place.project.as_str())?.declared.get(symbol));

    match (declared, &place.symbol) {
        (Some((file, declaration)), _) => Place {
            file: (*file).to_owned(),
            line: declaration.line,
            ..place.clone()
        },
        (None, Some(_)) => place.clone(),
        (None, None) => Place {
            line: 0,
            ..place.clone()
        },
    }
}

/// A place's key in an answer's order: its project's id, its file's path, its line, then its symbol's
/// name, each compared by its UTF-8 bytes (yak-graph spec IMP-3).
fn order(place: &Place) -> (&str, &str, u32, Option<&str>) {
    (&place.project, &place.file, place.line, place.symbol.as_deref())
}

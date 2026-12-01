//! The graph's links: the rules a project's packs state make link ends of its facts, and the ends are
//! matched into links, inside one project or across projects (yak-graph spec RULE-1 to RULE-7, LINK-1
//! to LINK-6).
//!
//! A reference a reader reports is a link of its own, inside its project, and stays in the facts
//! (yak-graph spec LINK-1); the links made here are the matches between ends, the dispatch a mediator
//! makes, and the packages one project depends on and another publishes. A match is exact when every
//! end it reaches is in one target, and ambiguous when they lie in more than one, each candidate then
//! naming the others, none chosen (yak-graph spec LINK-5). An end whose path or name is not a constant
//! is unknown and matches nothing; an end with one that matches nothing is listed apart, and is unknown
//! too when a project that could hold its match was not read whole (yak-graph spec LINK-6).

mod names;
mod paths;
#[cfg(test)]
mod sample;

use std::collections::BTreeMap;

use crate::facts::{Declaration, Facts, File, SymbolKind};
use crate::hand_off::rules::Rule;
use crate::hand_off::store::Supply;

/// One project as the graph links it.
pub struct Project<'a> {
    /// The project's id.
    pub id: &'a str,
    /// The rules the packs it installs state, which apply to its facts and no others' (yak-graph spec
    /// RULE-7).
    pub rules: &'a [Rule],
    /// What its readers reported.
    pub facts: &'a Facts,
    /// The kinds of link end that files of it no reader read would have supplied (yak-graph spec
    /// LINK-6).
    pub unread: &'a [Supply],
}

/// A place: a project, a file in it, the symbol in that file where there is one, and a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Place {
    /// The project's id.
    pub project: String,
    /// The file's path from the project's root.
    pub file: String,
    /// The symbol's full name.
    pub symbol: Option<String>,
    /// The line.
    pub line: u32,
}

/// One project's facts, with each symbol it declares found by its full name.
struct Index<'a> {
    /// The project.
    project: &'a Project<'a>,
    /// Each full name, with the first file that declares it and its declaration there.
    declared: BTreeMap<String, (&'a str, &'a Declaration)>,
}

impl<'a> Index<'a> {
    /// Finds each symbol the project's files declare.
    fn new(project: &'a Project<'a>) -> Self {
        let mut declared = BTreeMap::new();

        for file in &project.facts.files {
            for declaration in &file.declarations {
                declared
                    .entry(declaration.full_name())
                    .or_insert((file.path.as_str(), declaration));
            }
        }

        Self { project, declared }
    }

    /// The project's files.
    fn files(&self) -> &'a [File] {
        &self.project.facts.files
    }

    /// The first file that declares a symbol, and its declaration there.
    fn find(&self, symbol: &str) -> Option<(&'a str, &'a Declaration)> {
        self.declared.get(symbol).copied()
    }

    /// The declaration of a symbol.
    fn declaration(&self, symbol: &str) -> Option<&'a Declaration> {
        self.find(symbol).map(|(_, declaration)| declaration)
    }

    /// The full name of the type a symbol is, or is declared in.
    fn type_of(&self, symbol: &str) -> Option<String> {
        let declaration = self.declaration(symbol)?;

        if declaration.kind == SymbolKind::Type {
            Some(symbol.to_owned())
        } else {
            declaration.within.clone()
        }
    }

    /// The namespace a symbol is in: its own, or that of the symbol it is declared in. The walk takes
    /// no more steps than the project declares symbols, so facts that nest a symbol in itself end it.
    fn namespace_of(&self, symbol: &str) -> Option<&'a str> {
        let mut declaration = self.declaration(symbol)?;

        for _ in 0..self.declared.len() {
            if let Some(namespace) = &declaration.namespace {
                return Some(namespace);
            }

            declaration = self.declaration(declaration.within.as_deref()?)?;
        }

        None
    }

    /// A place in the project.
    fn place(&self, file: &str, symbol: Option<&str>, line: u32) -> Place {
        Place {
            project: self.project.id.to_owned(),
            file: file.to_owned(),
            symbol: symbol.map(str::to_owned),
            line,
        }
    }
}

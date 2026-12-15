//! What a change affects: every place in the store's projects that depends on a changed place, directly
//! or through other places, to any depth (yak-graph spec IMP-1 to IMP-6).
//!
//! A question names a project, a file in it and optionally a symbol that file declares. It changes the
//! file as a whole and every symbol it declares, or the symbol; and with each symbol, every symbol
//! declared within it (yak-graph spec IMP-1, IMP-2). A type or member is one place in its project, at its
//! declaration in the first file that declares it, as the links find it, so a partial type is one place;
//! any other symbol is at its declaration in the place's own file when that file declares it, since an
//! export's full name is only its name, and a use of it from a file that does not declare it depends on
//! each file that does; code outside every symbol is one place, its whole file, at line 0.
//!
//! The answer follows uses backwards: a place depends on what it references; on what it implements,
//! extends or overrides; on each member that implements an interface or base member it uses; and
//! on the place a link from it reaches. Each place is listed once, at the shortest chain that reaches it,
//! and a place only an ambiguous link, or a use with several candidates, reaches is marked so (yak-graph
//! spec IMP-1, IMP-3, IMP-4; yak-graph Python spec LNK-3). The call
//! sites that may reach a changed or affected route or procedure are listed apart, and the answer is cut
//! at its limit (yak-graph spec IMP-4, IMP-6).

mod possible;
mod question;
#[cfg(test)]
mod tests;
mod walk;

use std::collections::{BTreeMap, BTreeSet};

use walk::Dependents;

use crate::facts::{Declaration, Facts, SymbolKind};
use crate::linking::{End, Graph, LinkKind, Place, Project, State};
use crate::stop::Stop;

/// The longest chain a direct use has: a direct use is reached by a chain of length 0 or 1 (impact
/// closeness spec, Terms).
const DIRECT: usize = 1;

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
    /// Whether only the direct uses are asked for, every one, uncut (impact closeness spec DIRECT-1).
    pub direct: bool,
}

/// What a change affects.
#[derive(Debug, PartialEq)]
pub struct Answer {
    /// The places the question changes, in the order of their places.
    pub changed: Vec<Place>,
    /// Every other place that depends on them, directly or through other places, each once, in the order
    /// of their places.
    pub affected: Vec<Affected>,
    /// The call sites that may reach a changed or affected place, which a person checks by hand, in the
    /// order of their places.
    pub possible: Vec<Possible>,
    /// How many places the cut left out, when it left any out.
    pub cut: Option<Cut>,
}

/// A call site that may reach a changed or affected place: a call made at run time, or one with a
/// constant path or name that matched nothing (yak-graph spec IMP-4).
#[derive(Debug, PartialEq)]
pub struct Possible {
    /// The call's end.
    pub end: End,
    /// The projects that could hold its match, whose files that supply it were not read (yak-graph spec
    /// LINK-6).
    pub unknown: Vec<String>,
}

/// How many places the cut left out (yak-graph spec IMP-6).
#[derive(Debug, PartialEq)]
pub struct Cut {
    /// The affected places left out.
    pub affected: usize,
    /// The places that may be affected left out.
    pub possible: usize,
    /// The direct uses among the affected places left out (impact closeness spec TOTAL-2).
    pub direct: usize,
}

/// A place a change affects.
#[derive(Debug, PartialEq)]
pub struct Affected {
    /// The place.
    pub place: Place,
    /// The chain that reaches it, from a changed place to this one.
    pub chain: Vec<Step>,
    /// Whether only a chain through an ambiguous link reaches it.
    pub ambiguous: bool,
}

/// One step of a chain: a place, and how it was reached from the step before.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The place.
    pub place: Place,
    /// How it was reached.
    pub how: How,
}

/// How a step's place was reached from the place before it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    /// It is a place the question changes: a chain's first step.
    Changed,
    /// It references the place before.
    Reference,
    /// It implements, extends or overrides the place before.
    Implements,
    /// It uses an interface or base member, which the place before implements or overrides.
    Through {
        /// The interface or base member's full name.
        member: String,
        /// Whether its use of that member is one of several matches of an ambiguous link (yak-graph
        /// spec IMP-4).
        ambiguous: bool,
    },
    /// It may reference the place before: one of the symbols the reader could not choose between
    /// (yak-graph Python spec PYF-7, LNK-3).
    Candidate {
        /// The other candidates' places.
        others: Vec<Place>,
    },
    /// A link joins it to the place before.
    Link {
        /// What made the link.
        kind: LinkKind,
        /// Whether it is the one match, or one of several.
        state: State,
    },
    /// It is the place of the package that the one package the place before is part of publishes
    /// (yak-graph spec IMP-7).
    Published,
}

/// What changing the question's place affects in the projects as the graph links them: every place that
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it; the
/// call sites that may reach it; and how many places the cut left out, which keeps the places nearest
/// the change (impact closeness spec NEAR-1). The question is refused, with the
/// line that says why, when the graph holds no such project, file or symbol, or when the symbol's name
/// matches more than one (yak-graph spec IMP-2).
pub fn answer(projects: &[Project<'_>], graph: &Graph, question: &Question<'_>) -> Result<Answer, Stop> {
    let symbols: BTreeMap<&str, Symbols<'_>> = projects
        .iter()
        .map(|project| (project.id, Symbols::new(project.facts)))
        .collect();
    let changed = question::changed(projects, &symbols, question)?;
    let dependents = Dependents::new(projects, &symbols, graph);
    // A place an exact chain reaches is shown at the shortest such chain, and one that only a chain
    // through an ambiguous link reaches is marked so (yak-graph spec IMP-4).
    let exact = dependents.reach(&changed, true);
    let direct = question.direct;
    // Each affected place with the length of the chain it shows, which ranks it for the cut, and the
    // length of its shortest chain of any kind, which says whether it is a direct use (impact closeness
    // spec NEAR-1, TOTAL-2). Asked for the direct uses, only those: one a certain chain of a direct use's
    // length reaches is certain, and any other is marked, at its uncertain chain (impact closeness spec
    // DIRECT-2).
    let mut affected: Vec<(usize, usize, Affected)> = dependents
        .reach(&changed, false)
        .into_iter()
        .filter(|(place, _)| !changed.contains(place))
        .filter_map(|(place, reach)| match exact.get(&place) {
            Some(shown) if !direct || shown.length <= DIRECT => Some((
                shown.length,
                reach.length,
                Affected {
                    place,
                    chain: shown.chain.clone(),
                    ambiguous: false,
                },
            )),
            _ if direct && reach.length > DIRECT => None,
            _ => Some((
                reach.length,
                reach.length,
                Affected {
                    place,
                    chain: reach.chain,
                    ambiguous: true,
                },
            )),
        })
        .collect();

    affected.sort_by(|(_, _, one), (_, _, other)| order(&one.place).cmp(&order(&other.place)));

    let listed: BTreeSet<Place> = changed
        .iter()
        .cloned()
        .chain(affected.iter().map(|(_, _, affected)| affected.place.clone()))
        .collect();
    // Asked for the direct uses, a call site may be affected when it may reach a changed place itself
    // (impact closeness spec DIRECT-3).
    let reached: BTreeSet<Place> = if direct {
        changed.iter().cloned().collect()
    } else {
        listed.clone()
    };
    let mut by_hand = possible::places(graph, &symbols, &reached, &listed);
    let (affected, cut) = possible::cut(affected, &mut by_hand, direct);

    Ok(Answer {
        changed,
        affected,
        possible: by_hand,
        cut,
    })
}

/// One project's symbols, each by its full name at the first file that declares it.
struct Symbols<'a> {
    /// Each full name, with the first file that declares it and its declaration there.
    declared: BTreeMap<String, (&'a str, &'a Declaration)>,
    /// Each file's path, with each full name it declares and its first declaration there.
    in_files: BTreeMap<&'a str, BTreeMap<String, &'a Declaration>>,
    /// Each full name, with every file that declares it.
    declaring: BTreeMap<String, BTreeSet<&'a str>>,
}

impl<'a> Symbols<'a> {
    /// Finds each symbol the project's files declare.
    fn new(facts: &'a Facts) -> Self {
        let mut declared = BTreeMap::new();
        let mut in_files: BTreeMap<&str, BTreeMap<String, &Declaration>> = BTreeMap::new();
        let mut declaring: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();

        for file in &facts.files {
            for declaration in &file.declarations {
                declared
                    .entry(declaration.full_name())
                    .or_insert((file.path.as_str(), declaration));
                in_files
                    .entry(file.path.as_str())
                    .or_default()
                    .entry(declaration.full_name())
                    .or_insert(declaration);
                declaring
                    .entry(declaration.full_name())
                    .or_default()
                    .insert(file.path.as_str());
            }
        }

        Self {
            declared,
            in_files,
            declaring,
        }
    }

    /// Where a symbol named in a file is declared: a type or member, which can be partial, in the first
    /// file that declares it; any other symbol in the file given when it declares it, as two files'
    /// exports of one name are two symbols, or else in the first file that declares it.
    fn find(&self, file: &str, symbol: &str) -> Option<(&'a str, &'a Declaration)> {
        let own = self
            .in_files
            .get_key_value(file)
            .and_then(|(file, declared)| Some((*file, *declared.get(symbol)?)));

        match own {
            Some((_, declaration)) if !matches!(declaration.kind, SymbolKind::Type | SymbolKind::Member) => own,
            _ => self.declared.get(symbol).copied(),
        }
    }

    /// The files whose declaration of a symbol a use of it in the file given depends on: each file that
    /// declares it, when it is neither a type nor a member, several files declare it and the file given
    /// is not one of them, since a use does not say which file's export it is; or else the file given,
    /// where `find` places it.
    fn used<'s>(&'s self, file: &'s str, symbol: &str) -> Vec<&'s str> {
        match self.declaring.get(symbol) {
            Some(files)
                if files.len() > 1
                    && !files.contains(file)
                    && !matches!(self.kind(symbol), Some(SymbolKind::Type | SymbolKind::Member)) =>
            {
                files.iter().copied().collect()
            }
            _ => vec![file],
        }
    }

    /// The kind of a symbol the project declares.
    fn kind(&self, symbol: &str) -> Option<SymbolKind> {
        self.declared.get(symbol).map(|(_, declaration)| declaration.kind)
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

/// A place as an answer holds it: a symbol its project declares at its declaration, as `Symbols::find`
/// finds it, another symbol where it is used, and code outside every symbol as its whole file, at line 0.
fn at(symbols: &BTreeMap<&str, Symbols<'_>>, place: &Place) -> Place {
    let declared = place
        .symbol
        .as_deref()
        .and_then(|symbol| symbols.get(place.project.as_str())?.find(&place.file, symbol));

    match (declared, &place.symbol) {
        (Some((file, declaration)), _) => Place {
            file: file.to_owned(),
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

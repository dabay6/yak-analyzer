//! The graph's links: the rules a project's packs state make link ends of its facts, and the ends are
//! matched into links, inside one project or across projects (yak-graph spec RULE-1 to RULE-10, LINK-1
//! to LINK-6).
//!
//! A reference a reader reports is a link of its own, inside its project, and stays in the facts
//! (yak-graph spec LINK-1); the links made here are the matches between ends, the dispatch a mediator
//! makes, and the packages one project depends on and another publishes. A match is exact when every
//! end it reaches is in one target, and ambiguous when they lie in more than one, each candidate then
//! naming the others, none chosen (yak-graph spec LINK-5). An end whose path or name is not a constant
//! is unknown and matches nothing; an end with one that matches nothing is listed apart, and is unknown
//! too when a project that could hold its match was not read whole (yak-graph spec LINK-6).

mod calls;
mod dispatch;
pub mod json;
mod names;
mod packages;
mod paths;
mod procedures;
mod routes;
#[cfg(test)]
pub mod sample;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use paths::{Path, reaches};
use procedures::ObjectName;

use crate::facts::{Declaration, Ecosystem, Facts, File, SymbolKind};
use crate::hand_off::rules::{Kind, Method, Route, Rule};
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

/// A link end: a fact a rule gave a link meaning, at its place.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct End {
    /// Where it is.
    pub place: Place,
    /// What it means.
    pub kind: EndKind,
}

impl End {
    /// Whether it is a call made at run time: an HTTP call with no constant path, or a procedure call
    /// with no constant name. Such a call has nothing to match, so it matches nothing.
    pub const fn made_at_run_time(&self) -> bool {
        matches!(
            self.kind,
            EndKind::Call { path: None, .. } | EndKind::ProcedureCall { name: None }
        )
    }
}

/// What a link end means.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EndKind {
    /// An HTTP route (yak-graph spec RULE-2).
    Route {
        /// The method it answers, or any.
        method: Method,
        /// Its path, with every prefix it is mapped under, or nothing when a part of it is not a
        /// constant.
        path: Option<Path>,
    },
    /// An HTTP call (yak-graph spec RULE-3).
    Call {
        /// The method it sends, or any.
        method: Method,
        /// Its path, or nothing when it is not a constant: a call made at run time.
        path: Option<Path>,
        /// Whether it goes to the server the page came from: a call with no host, of a rule that sets
        /// same origin (yak-graph Python spec CALL-3, LNK-2).
        same_origin: bool,
    },
    /// A procedure call (yak-graph spec RULE-5).
    ProcedureCall {
        /// The procedure's name, or nothing when it is not a constant: a call made at run time.
        name: Option<ObjectName>,
    },
    /// A procedure a script creates or alters, which needs no rule (yak-graph spec RULE-5).
    Procedure {
        /// The procedure's name.
        name: ObjectName,
    },
    /// A package the project depends on, which needs no rule (yak-graph spec RULE-6).
    Dependency {
        /// The package's ecosystem.
        ecosystem: Ecosystem,
        /// The package's name.
        name: String,
        /// The range of versions the project asks for.
        range: Option<String>,
    },
    /// A package the project publishes, which needs no rule (yak-graph spec RULE-6).
    Publication {
        /// The package's ecosystem.
        ecosystem: Ecosystem,
        /// The package's name.
        name: String,
        /// The version the project's source states.
        version: Option<String>,
    },
}

/// A link the core made: from the place that depends to the place it depends on.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    /// The place that depends.
    pub from: Place,
    /// The place it depends on.
    pub to: Place,
    /// What made the link.
    pub kind: LinkKind,
    /// Whether it is the one match, or one of several.
    pub state: State,
}

/// What made a link.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LinkKind {
    /// An HTTP call matched to a route (yak-graph spec LINK-2).
    Http,
    /// A place that sends a message, linked to the message's handler (yak-graph spec RULE-4).
    Dispatch,
    /// A procedure call matched to the procedure (yak-graph spec LINK-3).
    Procedure,
    /// A dependency, or a reference into a package, linked to the project that publishes the package
    /// (yak-graph spec LINK-4).
    Package {
        /// The range of versions the depending project asks for.
        range: Option<String>,
        /// The version the publishing project's source states.
        version: Option<String>,
    },
}

/// Whether a link is the one match, or one of several (yak-graph spec LINK-5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Every match is in one target.
    Exact,
    /// The matches lie in more than one target, and none is chosen.
    Ambiguous {
        /// The other candidates.
        others: Vec<Place>,
    },
}

/// An end with a constant path or name that matched nothing (yak-graph spec LINK-5, LINK-6).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unmatched {
    /// The end.
    pub end: End,
    /// The projects that could hold its match, whose files that supply it were not read; with none, it
    /// matches nothing.
    pub unknown: Vec<String>,
}

/// What the rules made of every project's facts, and what was matched.
#[derive(Debug, PartialEq)]
pub struct Graph {
    /// Every link end, in the order of their places.
    pub ends: Vec<End>,
    /// Every link the core made, in the order of their places.
    pub links: Vec<Link>,
    /// The ends with a constant path or name that matched nothing.
    pub unmatched: Vec<Unmatched>,
}

/// Makes the link ends of each project's facts by the rules listed under it, and matches the ends into
/// links.
pub fn link(projects: &[Project<'_>]) -> Graph {
    let mut ordered: Vec<&Project<'_>> = projects.iter().collect();

    // Projects are taken in the order of their ids, so the same projects always give the same links
    // (yak-graph spec CMD-4).
    ordered.sort_by_key(|project| project.id);

    let indexes: Vec<Index<'_>> = ordered.iter().map(|project| Index::new(project)).collect();
    let mut ends = Vec::new();
    let mut links = Vec::new();

    for index in &indexes {
        // A rule applies to the facts of the projects it is listed under, and to no others (yak-graph
        // spec RULE-7); a route takes the prefixes of every route rule of its project (yak-graph spec
        // RULE-9).
        let route_rules: Vec<&Route> = index
            .project
            .rules
            .iter()
            .filter_map(|rule| match &rule.kind {
                Kind::Route(route) => Some(route),
                _ => None,
            })
            .collect();

        ends.extend(routes::ends(index, &route_rules));

        for rule in index.project.rules {
            match &rule.kind {
                // Made above, of every route rule at once.
                Kind::Route(_) => {}
                Kind::Call(call) => ends.extend(calls::ends(index, call)),
                Kind::Procedure(procedure) => ends.extend(procedures::ends(index, procedure)),
                Kind::Dispatch(dispatch) => links.extend(dispatch::links(index, dispatch)),
            }
        }

        // A procedure's ends on the declaring side, and a project's packages, need no rule (yak-graph
        // spec RULE-5, RULE-6).
        ends.extend(procedures::declared(index));
        ends.extend(packages::ends(index));
    }

    ends.sort();
    ends.dedup();

    let (http, mut unmatched) = http_calls(&ends);
    let (procedure, missed) = procedure_calls(&ends);
    let (package, unpublished) = packages::links(&indexes);

    unmatched.extend(missed);
    unmatched.extend(unpublished);
    links.extend(http);
    links.extend(procedure);
    links.extend(package);
    links.sort();
    links.dedup();

    let mut unmatched: Vec<Unmatched> = unmatched.into_iter().map(|end| judged(end, &ordered)).collect();

    unmatched.sort();
    unmatched.dedup();

    Graph { ends, links, unmatched }
}

/// Matches each call end with a path to every route end of the same path whose method agrees, and
/// gives the call ends that matched none (yak-graph spec LINK-2, LINK-5). A call that goes to the server
/// the page came from matches its own project's routes alone, when it declares any it matches
/// (yak-graph Python spec LNK-2).
fn http_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let routes: Vec<(&Place, &Method, &Path)> = ends
        .iter()
        .filter_map(|end| {
            if let EndKind::Route {
                method,
                path: Some(path),
            } = &end.kind
            {
                Some((&end.place, method, path))
            } else {
                None
            }
        })
        .collect();
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for end in ends {
        let EndKind::Call {
            method,
            path: Some(path),
            same_origin,
        } = &end.kind
        else {
            continue;
        };
        let mut matched: Vec<&(&Place, &Method, &Path)> = routes
            .iter()
            .filter(|(_, route, at)| agree(method, route) && reaches(path, at))
            .collect();

        if *same_origin && matched.iter().any(|(place, _, _)| place.project == end.place.project) {
            matched.retain(|(place, _, _)| place.project == end.place.project);
        }

        if matched.is_empty() {
            unmatched.push(end.clone());
            continue;
        }

        // Two routes of one project of one path whose methods agree are one method and path declared twice.
        let twice = matched.iter().enumerate().any(|(position, (place, route, at))| {
            matched[position + 1..]
                .iter()
                .any(|(other, again, there)| other.project == place.project && at == there && agree(route, again))
        });
        let targets: Vec<(Place, LinkKind)> = matched
            .iter()
            .map(|(place, _, _)| ((*place).clone(), LinkKind::Http))
            .collect();
        let ambiguous = twice || projects(targets.iter().map(|(place, _)| place)) > 1;

        links.extend(linked(&end.place, targets, ambiguous));
    }

    (links, unmatched)
}

/// Matches each procedure call with a name to every declaration of that procedure, and gives the calls
/// that matched none (yak-graph spec LINK-3, LINK-5).
fn procedure_calls(ends: &[End]) -> (Vec<Link>, Vec<End>) {
    let declared: Vec<(&Place, &ObjectName)> = ends
        .iter()
        .filter_map(|end| {
            if let EndKind::Procedure { name } = &end.kind {
                Some((&end.place, name))
            } else {
                None
            }
        })
        .collect();
    let mut links = Vec::new();
    let mut unmatched = Vec::new();

    for end in ends {
        let EndKind::ProcedureCall { name: Some(name) } = &end.kind else {
            continue;
        };
        let targets: Vec<(Place, LinkKind)> = declared
            .iter()
            .filter(|(_, declared)| *declared == name)
            .map(|(place, _)| ((*place).clone(), LinkKind::Procedure))
            .collect();

        if targets.is_empty() {
            unmatched.push(end.clone());
            continue;
        }

        // A script that creates the procedure and others that alter it are one object.
        let ambiguous = projects(targets.iter().map(|(place, _)| place)) > 1;

        links.extend(linked(&end.place, targets, ambiguous));
    }

    (links, unmatched)
}

/// Whether two methods agree: they are the same, or either is any.
fn agree(one: &Method, other: &Method) -> bool {
    matches!(one, Method::Any) || matches!(other, Method::Any) || one == other
}

/// A link from a place to each target, each naming the others when the match is ambiguous.
fn linked(from: &Place, targets: Vec<(Place, LinkKind)>, ambiguous: bool) -> Vec<Link> {
    let places: Vec<Place> = targets.iter().map(|(place, _)| place.clone()).collect();

    targets
        .into_iter()
        .map(|(to, kind)| {
            let state = if ambiguous {
                State::Ambiguous {
                    others: places.iter().filter(|other| **other != to).cloned().collect(),
                }
            } else {
                State::Exact
            };

            Link {
                from: from.clone(),
                to,
                kind,
                state,
            }
        })
        .collect()
}

/// How many projects the places lie in.
fn projects<'p>(places: impl IntoIterator<Item = &'p Place>) -> usize {
    places
        .into_iter()
        .map(|place| place.project.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

/// An end that matched nothing, with the projects that could hold its match but whose files that supply
/// its kind of match were not read (yak-graph spec LINK-6).
fn judged(end: End, projects: &[&Project<'_>]) -> Unmatched {
    let supply = match &end.kind {
        EndKind::Call { .. } => Some(Supply::Route),
        EndKind::ProcedureCall { .. } => Some(Supply::Procedure),
        EndKind::Dependency { .. } => Some(Supply::Package),
        EndKind::Route { .. } | EndKind::Procedure { .. } | EndKind::Publication { .. } => None,
    };
    // A dependency is matched only in other projects, so its own project never holds its match.
    let own = matches!(end.kind, EndKind::Dependency { .. }).then_some(end.place.project.as_str());
    let unknown = projects
        .iter()
        .filter(|project| Some(project.id) != own)
        .filter(|project| supply.is_some_and(|supply| project.unread.contains(&supply)))
        .map(|project| project.id.to_owned())
        .collect();

    Unmatched { end, unknown }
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

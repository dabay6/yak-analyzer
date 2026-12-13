//! Who depends on each place, and the chains that reach every place from the changed ones (yak-graph
//! spec IMP-1, IMP-3; impact closeness spec, Terms).
//!
//! Each reference, implementation and link is read the other way round, from the place depended on to
//! the place that depends on it. A chain's length counts its steps after the changed place, but not a
//! step that only moves onto what holds or stands for the place before: the package it is part of, an
//! object that holds it as a member, or a member that implements or overrides it. The walk goes from the
//! changed places in the order of the length, then the number of steps, of the chains it reaches places
//! by, so the chain a place keeps is one of the shortest; of those, it keeps the one whose places sort
//! first, step by step.

use std::collections::{BTreeMap, BTreeSet};

use super::{How, Step, Symbols, at, order};
use crate::facts::{Ecosystem, SymbolKind};
use crate::linking::{EndKind, Graph, Place, Project, State};

/// Each place, with the places that depend on it directly and how.
pub struct Dependents {
    /// The places that depend on each place, and how.
    on: BTreeMap<Place, Vec<Dependent>>,
    /// The places of the packages each project publishes, by the project's id, then by the file that
    /// publishes them.
    published: BTreeMap<String, BTreeMap<String, Vec<Place>>>,
    /// The package files each project's facts show, publishing or not, each with its ecosystem, by the
    /// project's id: a file that publishes or depends on a package.
    manifests: BTreeMap<String, BTreeSet<(Ecosystem, String)>>,
}

/// A place that depends on another directly: how, and whether the step to it counts toward a chain's
/// length.
#[derive(Clone)]
struct Dependent {
    /// The place.
    place: Place,
    /// How it depends on the place before.
    how: How,
    /// Whether the step to it counts: not when it only moves onto what holds or stands for the place
    /// before (impact closeness spec, Terms).
    counted: bool,
}

/// The chain that reaches a place from a changed place, with its length.
pub struct Reach {
    /// The chain's steps after the changed place that count (impact closeness spec, Terms).
    pub length: usize,
    /// The chain, from the changed place.
    pub chain: Vec<Step>,
}

impl Reach {
    /// The chain's length, then its number of steps: what a shorter chain has less of.
    fn cost(&self) -> (usize, usize) {
        (self.length, self.chain.len())
    }

    /// Whether this chain comes before another: it is shorter, or as short and its places sort first,
    /// step by step.
    fn before(&self, other: &Self) -> bool {
        self.cost()
            .cmp(&other.cost())
            .then_with(|| keys(&self.chain).cmp(keys(&other.chain)))
            .is_lt()
    }
}

impl Dependents {
    /// Reads who depends on what from each project's references and relations, and from the graph's links
    /// and publications (yak-graph spec IMP-1).
    pub fn new(projects: &[Project<'_>], symbols: &BTreeMap<&str, Symbols<'_>>, graph: &Graph) -> Self {
        let mut dependents = Self {
            on: BTreeMap::new(),
            published: BTreeMap::new(),
            manifests: BTreeMap::new(),
        };
        // Each member that implements or overrides an interface or base member, with that member's place
        // and full name.
        let mut implementations: Vec<(Place, Place, &str)> = Vec::new();

        for project in projects {
            let own = &symbols[project.id];
            let place = |file: &str, symbol: Option<&str>, line: u32| {
                at(
                    symbols,
                    &Place {
                        project: project.id.to_owned(),
                        file: file.to_owned(),
                        symbol: symbol.map(str::to_owned),
                        line,
                    },
                )
            };
            for file in &project.facts.files {
                for reference in &file.references {
                    // A use the reader could not pin down to one symbol may depend on each candidate
                    // (yak-graph Python spec LNK-3).
                    if !reference.candidates.is_empty() {
                        let from = place(&file.path, reference.within.as_deref(), reference.line);
                        let candidates = candidates(own, &file.path, &reference.candidates, place);

                        for candidate in &candidates {
                            let others = candidates.iter().filter(|other| *other != candidate).cloned().collect();

                            dependents.add(candidate.clone(), from.clone(), How::Candidate { others }, true);
                        }

                        continue;
                    }

                    // Only a use the reader resolved to a symbol of the project names one; a use of a
                    // package's symbol reaches its publisher by a package link (yak-graph spec LINK-4).
                    let Some(full) = reference
                        .to
                        .full
                        .as_deref()
                        .filter(|full| reference.to.package.is_none() && own.kind(full).is_some())
                    else {
                        continue;
                    };
                    let from = place(&file.path, reference.within.as_deref(), reference.line);

                    for declaring in own.used(&file.path, full) {
                        let used = place(declaring, Some(full), 0);
                        // The step onto an object that holds the member used does not count (yak-graph spec
                        // IMP-8; impact closeness spec, Terms).
                        let counted = !holds_member(&from, &used);

                        dependents.add(used, from.clone(), How::Reference, counted);
                    }
                }
            }

            for file in &project.facts.files {
                for relation in &file.relations {
                    let Some(full) = relation.to.full.as_deref().filter(|full| own.kind(full).is_some()) else {
                        continue;
                    };
                    let from = place(&file.path, Some(relation.from.as_str()), 0);

                    let base = place(&file.path, Some(full), 0);
                    let member = own.kind(&relation.from) == Some(SymbolKind::Member);

                    if member {
                        implementations.push((from.clone(), base.clone(), full));
                    }

                    // A type or member depends on what it implements, extends or overrides. A member that
                    // implements or overrides another is that member under another name, so the step onto
                    // it does not count (impact closeness spec, Terms).
                    dependents.add(base, from, How::Implements, !member);
                }
            }
        }

        // The place holding a link's end that calls, sends, runs or depends depends on the place it
        // reaches.
        for link in &graph.links {
            dependents.add(
                at(symbols, &link.to),
                at(symbols, &link.from),
                How::Link {
                    kind: link.kind.clone(),
                    state: link.state.clone(),
                },
                true,
            );
        }

        // A place that uses an interface or base member, in its own project or through a link from
        // another, depends on each member that implements or overrides it; read once every use and link
        // is in. A use through an ambiguous link, or one of several candidates, stays ambiguous (yak-graph
        // spec IMP-4; yak-graph Python spec LNK-3).
        for (member, base, full) in implementations {
            let users: Vec<(Place, bool)> = dependents
                .on
                .get(&base)
                .into_iter()
                .flatten()
                .filter_map(|user| match &user.how {
                    How::Reference => Some((user.place.clone(), false)),
                    How::Link { state, .. } => Some((user.place.clone(), matches!(state, State::Ambiguous { .. }))),
                    How::Candidate { .. } => Some((user.place.clone(), true)),
                    _ => None,
                })
                .collect();

            for (user, ambiguous) in users {
                dependents.add(
                    member.clone(),
                    user,
                    How::Through {
                        member: full.to_owned(),
                        ambiguous,
                    },
                    true,
                );
            }
        }

        dependents.packages(projects, symbols, graph);
        dependents
    }

    /// Reads each project's package files, publishing or not, from its facts, and the places of the
    /// packages each publishes, from the graph's publications.
    fn packages(&mut self, projects: &[Project<'_>], symbols: &BTreeMap<&str, Symbols<'_>>, graph: &Graph) {
        for project in projects {
            let facts = project.facts;

            self.manifests.entry(project.id.to_owned()).or_default().extend(
                facts
                    .published
                    .iter()
                    .map(|published| (published.ecosystem, published.file.clone()))
                    .chain(
                        facts
                            .dependencies
                            .iter()
                            .map(|dependency| (dependency.ecosystem, dependency.file.clone())),
                    ),
            );
        }

        for end in &graph.ends {
            if let EndKind::Publication { ecosystem, .. } = end.kind {
                self.published
                    .entry(end.place.project.clone())
                    .or_default()
                    .entry(end.place.file.clone())
                    .or_default()
                    .push(at(symbols, &end.place));
                self.manifests
                    .entry(end.place.project.clone())
                    .or_default()
                    .insert((ecosystem, end.place.file.clone()));
            }
        }
    }

    /// The chain that reaches each place from the changed places: the shortest by its length, then by its
    /// number of steps, and of those the one whose places sort first, step by step; through exact links
    /// only, when `exact` is asked for (yak-graph spec IMP-3, IMP-4; impact closeness spec, Terms). A
    /// place is walked from once, so places that depend on each other in a circle end the walk.
    pub fn reach(&self, changed: &[Place], exact: bool) -> BTreeMap<Place, Reach> {
        let mut best: BTreeMap<Place, Reach> = changed
            .iter()
            .map(|place| {
                let chain = vec![Step {
                    place: place.clone(),
                    how: How::Changed,
                }];

                (place.clone(), Reach { length: 0, chain })
            })
            .collect();
        // The places still to walk from, by the length and the number of steps of the chain that reached
        // them. Each step adds a step, so a place's chain is final once every shorter one is walked from.
        let mut waiting: BTreeMap<(usize, usize), Vec<Place>> = BTreeMap::from([((0, 1), changed.to_vec())]);
        let mut walked: BTreeSet<Place> = BTreeSet::new();

        while let Some((cost, places)) = waiting.pop_first() {
            for parent in places {
                // A place reached again by a shorter chain waits under that chain's cost too.
                if best[&parent].cost() != cost || !walked.insert(parent.clone()) {
                    continue;
                }

                for dependent in self.of(&parent) {
                    if (exact && ambiguous(&dependent.how)) || walked.contains(&dependent.place) {
                        continue;
                    }

                    let from = &best[&parent];
                    let mut chain = from.chain.clone();

                    chain.push(Step {
                        place: dependent.place.clone(),
                        how: dependent.how,
                    });

                    let found = Reach {
                        length: from.length + usize::from(dependent.counted),
                        chain,
                    };

                    if best.get(&dependent.place).is_none_or(|known| found.before(known)) {
                        waiting.entry(found.cost()).or_default().push(dependent.place.clone());
                        best.insert(dependent.place, found);
                    }
                }
            }
        }

        best
    }

    /// The places that depend on a place directly, with how, in the order of their places, then of how:
    /// through its references, implementations and links, and the packages that the one package it is
    /// part of publishes, a step that does not count (yak-graph spec IMP-7; impact closeness spec,
    /// Terms).
    fn of(&self, place: &Place) -> Vec<Dependent> {
        let packages = self
            .packages_of(place)
            .into_iter()
            .filter(|package| *package != place)
            .map(|package| Dependent {
                place: package.clone(),
                how: How::Published,
                counted: false,
            });
        let mut found: Vec<Dependent> = self
            .on
            .get(place)
            .into_iter()
            .flatten()
            .cloned()
            .chain(packages)
            .collect();

        found.sort_by(|one, other| (order(&one.place), &one.how).cmp(&(order(&other.place), &other.how)));
        found
    }

    /// The places of the packages that the one package a place is part of publishes: the package file
    /// of its file's ecosystem whose folder is the deepest that holds the file, as `package.json` for npm
    /// (the reading spec's PACK-1), a `.csproj` for C# (yak-graph spec CS-2) and a `pyproject.toml` for
    /// Python (yak-graph Python spec PKG-1); none when that package publishes nothing, and never another package of the project (yak-graph spec IMP-7).
    fn packages_of(&self, place: &Place) -> Vec<&Place> {
        let ecosystem = ecosystem_of(&place.file);
        let holding: Vec<&str> = self
            .manifests
            .get(&place.project)
            .into_iter()
            .flatten()
            .filter(|(of, file)| *of == ecosystem && is_package_file(*of, file) && holds(folder(file), &place.file))
            .map(|(_, file)| file.as_str())
            .collect();
        let deepest = holding.iter().map(|file| folder(file).len()).max();
        let published = self.published.get(&place.project);

        holding
            .into_iter()
            .filter(|file| Some(folder(file).len()) == deepest)
            .filter_map(|file| published?.get(file))
            .flatten()
            .collect()
    }

    /// Records that a place depends on another, how, and whether the step counts; never on itself.
    fn add(&mut self, to: Place, from: Place, how: How, counted: bool) {
        if to != from {
            self.on.entry(to).or_default().push(Dependent {
                place: from,
                how,
                counted,
            });
        }
    }
}

/// The places of the candidates of a use in the file given that the project declares, each at its
/// declaration (yak-graph Python spec LNK-3).
fn candidates(
    own: &Symbols<'_>,
    file: &str,
    names: &[String],
    place: impl Fn(&str, Option<&str>, u32) -> Place,
) -> Vec<Place> {
    names
        .iter()
        .filter(|full| own.kind(full).is_some())
        .flat_map(|full| {
            own.used(file, full)
                .into_iter()
                .map(|declaring| place(declaring, Some(full), 0))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Whether a place is an object that holds the other as a member, at any depth: a symbol of the same file
/// whose full name is the member's with one or more of its last parts taken off (yak-graph spec IMP-8).
fn holds_member(holder: &Place, member: &Place) -> bool {
    holder.project == member.project
        && holder.file == member.file
        && match (&holder.symbol, &member.symbol) {
            (Some(holder), Some(member)) => member
                .strip_prefix(holder.as_str())
                .is_some_and(|rest| rest.starts_with('.')),
            _ => false,
        }
}

/// Whether a step is uncertain: through an ambiguous link, a use of an interface or base member through
/// one, or a use with several candidates (yak-graph spec IMP-4; yak-graph Python spec LNK-3).
fn ambiguous(how: &How) -> bool {
    matches!(
        how,
        How::Link {
            state: State::Ambiguous { .. },
            ..
        } | How::Through { ambiguous: true, .. }
            | How::Candidate { .. }
    )
}

/// A chain's steps as keys that compare step by step: each place in an answer's order, then how it was
/// reached.
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
    chain.iter().map(|step| (order(&step.place), &step.how))
}

/// The ecosystem whose package a file is part of: `NuGet`'s for C#'s files, Python's for Python's files, a
/// `pyproject.toml` and a `requirements*.txt` (yak-graph Python spec PKG-1, PKG-2), npm's for every other.
fn ecosystem_of(file: &str) -> Ecosystem {
    let name = file.rsplit_once('/').map_or(file, |(_, name)| name);
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("cs" | "csproj" | "props") => Ecosystem::NuGet,
        Some("py") => Ecosystem::Python,
        _ if name == "pyproject.toml" => Ecosystem::Python,
        Some("txt") if name.starts_with("requirements") => Ecosystem::Python,
        _ => Ecosystem::Npm,
    }
}

/// Whether a package file of the ecosystem given is one a package is: for Python only a `pyproject.toml`,
/// since a `requirements*.txt` lists dependencies and publishes nothing (yak-graph Python spec PKG-1,
/// PKG-2); every package file of the other ecosystems.
fn is_package_file(ecosystem: Ecosystem, file: &str) -> bool {
    ecosystem != Ecosystem::Python || file.rsplit_once('/').map_or(file, |(_, name)| name) == "pyproject.toml"
}

/// The folder a file is in, from the project's root: the empty path for the root itself.
fn folder(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Whether a folder holds a file, at any depth.
fn holds(folder: &str, file: &str) -> bool {
    folder.is_empty() || file.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'))
}

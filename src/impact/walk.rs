//! Who depends on each place, and the chains that reach every place from the changed ones (yak-graph
//! spec IMP-1, IMP-3).
//!
//! Each reference, implementation and link is read the other way round, from the place depended on to
//! the place that depends on it, and the walk goes breadth first from the changed places, so the first
//! chain to reach a place is one of the shortest; each step takes its places in the order of the chains
//! that reach them, so of those it is the one whose places sort first.

use std::collections::BTreeMap;

use super::{How, Step, Symbols, at, order};
use crate::facts::SymbolKind;
use crate::linking::{EndKind, Graph, Place, Project, State};

/// Each place, with the places that depend on it directly and how.
pub struct Dependents {
    /// The places that depend on each place, and how.
    on: BTreeMap<Place, Vec<(Place, How)>>,
    /// The places of the packages each project publishes, by the project's id.
    published: BTreeMap<String, Vec<Place>>,
}

impl Dependents {
    /// Reads who depends on what from each project's references and relations, and from the graph's links
    /// and publications (yak-graph spec IMP-1).
    pub fn new(projects: &[Project<'_>], symbols: &BTreeMap<&str, Symbols<'_>>, graph: &Graph) -> Self {
        let mut dependents = Self {
            on: BTreeMap::new(),
            published: BTreeMap::new(),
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
                        dependents.add(place(declaring, Some(full), 0), from.clone(), How::Reference);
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

                    if own.kind(&relation.from) == Some(SymbolKind::Member) {
                        implementations.push((from.clone(), base.clone(), full));
                    }

                    // A type or member depends on what it implements, extends or overrides.
                    dependents.add(base, from, How::Implements);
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
            );
        }

        // A place that uses an interface or base member, in its own project or through a link from
        // another, depends on each member that implements or overrides it; read once every use and link
        // is in. A use through an ambiguous link stays ambiguous (yak-graph spec IMP-4).
        for (member, base, full) in implementations {
            let users: Vec<(Place, bool)> = dependents
                .on
                .get(&base)
                .into_iter()
                .flatten()
                .filter_map(|(user, how)| match how {
                    How::Reference => Some((user.clone(), false)),
                    How::Link { state, .. } => Some((user.clone(), matches!(state, State::Ambiguous { .. }))),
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
                );
            }
        }

        for end in &graph.ends {
            if matches!(end.kind, EndKind::Publication { .. }) {
                dependents
                    .published
                    .entry(end.place.project.clone())
                    .or_default()
                    .push(at(symbols, &end.place));
            }
        }

        dependents
    }

    /// The chain that reaches each place from the changed places: the shortest, and of those the one
    /// whose places sort first, step by step; through exact links only, when `exact` is asked for
    /// (yak-graph spec IMP-3, IMP-4). A place already reached is not reached again, so places that
    /// depend on each other in a circle end the walk.
    pub fn reach(&self, changed: &[Place], exact: bool) -> BTreeMap<Place, Vec<Step>> {
        let mut chains: BTreeMap<Place, Vec<Step>> = changed
            .iter()
            .map(|place| {
                (
                    place.clone(),
                    vec![Step {
                        place: place.clone(),
                        how: How::Changed,
                    }],
                )
            })
            .collect();
        let mut frontier: Vec<Place> = changed.to_vec();

        while !frontier.is_empty() {
            frontier.sort_by(|one, other| keys(&chains[one]).cmp(keys(&chains[other])));

            let mut next = Vec::new();

            for parent in &frontier {
                for (place, how) in self.of(parent) {
                    let ambiguous = matches!(
                        how,
                        How::Link {
                            state: State::Ambiguous { .. },
                            ..
                        } | How::Through { ambiguous: true, .. }
                    );

                    if (exact && ambiguous) || chains.contains_key(&place) {
                        continue;
                    }

                    let mut chain = chains[parent].clone();

                    chain.push(Step {
                        place: place.clone(),
                        how,
                    });
                    chains.insert(place.clone(), chain);
                    next.push(place);
                }
            }

            frontier = next;
        }

        chains
    }

    /// The places that depend on a place directly, with how, in the order of their places, then of how:
    /// through its references, implementations and links, and the packages its project publishes, of
    /// which every place of the project is a part.
    fn of(&self, place: &Place) -> Vec<(Place, How)> {
        let packages = self
            .published
            .get(&place.project)
            .into_iter()
            .flatten()
            .filter(|package| *package != place)
            .map(|package| (package.clone(), How::Published));
        let mut found: Vec<(Place, How)> = self
            .on
            .get(place)
            .into_iter()
            .flatten()
            .cloned()
            .chain(packages)
            .collect();

        found.sort_by(|one, other| (order(&one.0), &one.1).cmp(&(order(&other.0), &other.1)));
        found
    }

    /// Records that a place depends on another, and how; never on itself.
    fn add(&mut self, to: Place, from: Place, how: How) {
        if to != from {
            self.on.entry(to).or_default().push((from, how));
        }
    }
}

/// A chain's steps as keys that compare step by step: each place in an answer's order, then how it was
/// reached.
fn keys(chain: &[Step]) -> impl Iterator<Item = ((&str, &str, u32, Option<&str>), &How)> {
    chain.iter().map(|step| (order(&step.place), &step.how))
}

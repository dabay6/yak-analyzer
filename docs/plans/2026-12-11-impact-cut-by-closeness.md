# Cut an impact answer by closeness, and list every direct use on request: implementation plan

**Goal:** cut an `impact` answer at 500 places by keeping the places nearest the change, count every
affected place in the text heading, and add `--direct`, which lists every direct use of the change
uncut, for an agent about to edit.

**Architecture:** the walk in `src/impact/walk.rs` measures each chain by the steps that count (a step
onto a package, onto an object that holds the member, and between implementing members are free) and
keeps, per place, the chain shortest by that length, ties in IMP-3's order. `impact::answer` carries
each affected place's length to `possible::cut`, which ranks certain before uncertain, then shorter
first, keeps 500, and lists them in IMP-3's order; with `Question::direct` it keeps only places at
length 0 or 1 and cuts none of them. The text and JSON printers count every place, name `--direct` when
the cut dropped a direct use, and, for a `--direct` answer, say what it does not list.

**Spec:** docs/specs/2026-12-11-impact-cut-by-closeness-design.md

**Implements:** NEAR-1 to NEAR-3, TOTAL-1, TOTAL-2, DIRECT-1 to DIRECT-4, PROOF-1 to PROOF-3, PROOF-3a, PROOF-5 to PROOF-7, LATER-2

## Global constraints

- An answer holds at most 500 places, affected and possibly affected together (IMP-6); with `--direct`,
  the direct uses are never cut, and the places that may be affected have the 500 to themselves
  (DIRECT-1, DIRECT-3).
- A direct use is an affected place reached by a chain of length 0 or 1 (`const DIRECT: usize = 1`).
- A certain place always ranks before an uncertain one, whatever their lengths (NEAR-1, owner).
- Kept places are listed in IMP-3's order, (project, file, line, symbol), as today (NEAR-3).
- The JSON document only gains keys: `cut.direct` always, `question.direct` and `notListed`
  (`["reExports"]`) only with `--direct` (VERS-1, DIRECT-4, LATER-2).
- Gates run on Rust 1.100.0: `cargo fmt --check`, `cargo clippy --release --all-targets --locked -- -D
  warnings`, `cargo test --release --locked` (CONTRIBUTING.md).

## The decisions this plan makes

1. **Three tasks,** each a commit: the walk's length and the closeness cut (1), `--direct` (2), and the
   text and JSON (3).
2. **The walk becomes a shortest-path walk by cost,** (length, steps): a place is walked once, at the
   least cost, and a chain of equal cost is replaced only by one earlier in IMP-3's order of its places.
   `Reach { length, chain }` replaces the bare chain `reach` returned.
3. **Each dependent records whether its step counts** (`Dependent::counted`), set where the step is
   added: a reference onto an object that holds the member (same project and file, the holder's name a
   prefix of the member's before a `.`), a `Published` step, and an `Implements` step between members
   do not count.
4. **`possible::cut` takes the places with their lengths and returns the kept ones,** since it now
   reorders them; `possible::places` takes the set of places a route or procedure must be on
   (`reached`: the changed places with `--direct`, else every listed place) apart from the set it
   leaves out (`listed`).
5. **The text heading** is `Affected: <n>` when nothing affected was cut, `Affected: <total> (the nearest
   <kept> shown)` when some was, and `Direct uses: <n>` with `--direct`. The `--direct` pointer is its own
   line after the cut line: ``<n> of the affected places left out are direct uses: `--direct` lists every
   direct use of the change, uncut.``
6. **LATER-2's line** reads ``Re-export statements (`export ... from`, `export * from`, an import
   exported again) are not listed; an edit such as a rename may need them too.``, indented two spaces,
   directly under the
   heading. A `--direct` answer is always short (`Report::short`).
7. **`--direct` is parsed like `--json`:** at most once, anywhere among the options.

## Review focus

- **A tie between chains of one cost:** `Reach::before` compares the chains' places in IMP-3's order, so
  the chain shown does not depend on the order the walk meets them; the existing IMP-3 chain tests pin
  it, with Task 1's holder test.
- **An uncertain place nearer than a certain one** is dropped first by the cut (PROOF-2, Task 1) and, with
  `--direct`, shown at its uncertain chain only when no certain chain of length 1 or less reaches it
  (Task 2's first impact test).
- **A place reached by a free step only** (the object holding the member) is a direct use (Task 2's
  holder test), and so is another project's use of a package as a whole (Task 2's package test).
- **The heading never counts the possibly affected places;** Task 3's test with only possible places cut
  pins `Affected: 1` and no `--direct` line.

### Task 1: Measure chains by the steps that count, and cut at the places nearest the change

**Implements:** NEAR-1, NEAR-2, NEAR-3, PROOF-1, PROOF-2, PROOF-3a

**Test:** `cargo test --release --locked --bins -- impact::`

**Files:**
- Modify: `src/impact/walk.rs` (whole file), `src/impact.rs`, `src/impact/possible.rs`,
  `src/impact_command/sample.rs`
- Test: `src/impact/possible/tests.rs`, `src/impact/tests.rs`

**Interfaces:**
- Consumes: the store's facts and the graph, as `impact::answer` reads them today.
- Produces: `walk::Reach { length, chain }` from `Dependents::reach`; `Cut::direct`; `possible::places(graph, symbols, touched)`; `possible::cut(affected_with_lengths, possible) -> (kept, Option<Cut>)`; `impact::DIRECT`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/impact/possible/tests.rs
<<<<<<< find
//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places (yak-graph spec IMP-4, IMP-6).

=======
//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places, the nearest the change (yak-graph spec IMP-4, IMP-6; impact closeness spec NEAR-1 to
//! NEAR-3, PROOF-1, PROOF-2, PROOF-3a).

>>>>>>> replace
<<<<<<< find
                affected: 0,
                possible: 2
            })
=======
                affected: 0,
                possible: 2,
                direct: 0
            })
>>>>>>> replace
<<<<<<< find
                affected: 1,
                possible: 3
            })
=======
                affected: 1,
                possible: 3,
                direct: 1
            })
>>>>>>> replace
<<<<<<< find
        (497, 3, &None)
    );
}

=======
        (497, 3, &None)
    );
}

/// What changing the route `Map` affects in a front end whose `src/z.ts` declares `near` exports, each of
/// which calls it by an exact link; whose `src/y.ts`'s `maybe` calls it by an ambiguous link, when `maybe`
/// is set; and whose `src/a.ts` declares `far` exports, each of which uses `src/z.ts`'s first export. The
/// places nearest the change sort last.
fn nearest(near: u32, maybe: bool, far: u32) -> Answer {
    let api = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Routes", 1),
                declared(SymbolKind::Member, "Acme.Api.Routes", "Map", 2),
            ],
            ..file("Routes.cs")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: (1..=far).map(|line| export(&format!("far{line}"), line)).collect(),
                references: (1..=far)
                    .map(|line| Reference {
                        within: Some(format!("far{line}")),
                        to: resolved("near1", "near1"),
                        call: None,
                        line,
                        candidates: Vec::new(),
                    })
                    .collect(),
                ..file("src/a.ts")
            },
            File {
                declarations: (1..=near).map(|line| export(&format!("near{line}"), line)).collect(),
                ..file("src/z.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Map"), 2);
    let exact = (1..=near).map(|line| Link {
        from: place("acme/web", "src/z.ts", Some(format!("near{line}").as_str()), line),
        to: map.clone(),
        kind: LinkKind::Http,
        state: State::Exact,
    });
    let ambiguous = maybe.then(|| Link {
        from: place("acme/web", "src/y.ts", Some("maybe"), 1),
        to: map.clone(),
        kind: LinkKind::Http,
        state: State::Ambiguous {
            others: vec![place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Other"), 3)],
        },
    });
    let graph = Graph {
        ends: Vec::new(),
        links: exact.chain(ambiguous).collect(),
        unmatched: Vec::new(),
    };

    answer(
        &projects,
        &graph,
        &Question {
            project: "acme/api",
            path: "Routes.cs",
            symbol: Some("Routes.Map"),
        },
    )
    .expect("the question is answered")
}

/// The symbols of an answer's affected places, in its order.
fn symbols(answer: &Answer) -> Vec<&str> {
    answer
        .affected
        .iter()
        .filter_map(|affected| affected.place.symbol.as_deref())
        .collect()
}

#[test]
fn a_cut_keeps_the_places_nearest_the_change_and_lists_them_in_their_order() {
    let answer = nearest(1, false, 500);
    let kept = symbols(&answer);

    // Of the places two steps away, the last in order is the one left out.
    assert_eq!(
        answer.cut,
        Some(Cut {
            affected: 1,
            possible: 0,
            direct: 0
        })
    );
    assert_eq!(kept.len(), 500);
    assert_eq!((kept[0], kept[498], kept[499]), ("far1", "far499", "near1"));
}

#[test]
fn a_cut_drops_an_uncertain_place_near_the_change_before_a_certain_one_farther_away() {
    let answer = nearest(499, true, 1);
    let kept = symbols(&answer);

    assert_eq!(
        answer.cut,
        Some(Cut {
            affected: 1,
            possible: 0,
            direct: 1
        })
    );
    assert!(kept.contains(&"far1"), "{kept:?}");
    assert!(!kept.contains(&"maybe"), "{kept:?}");
}

>>>>>>> replace
```

```rust edit path=src/impact/tests.rs
<<<<<<< find
            reached(&[(&at_a, How::Changed), (&at_e, How::Reference)], false),
        ]
=======
            reached(&[(&at_a, How::Changed), (&at_e, How::Reference)], false),
        ]
    );
}

#[test]
fn a_place_shows_its_chain_shortest_by_the_steps_that_count() {
    // `Uri` holds `Uri.billing`. `pay` uses `Uri`, and `a`, which uses `Uri.billing`: both of `pay`'s
    // chains have three steps, but in the one through `Uri` the step onto the object does not count.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("a", 1)],
                references: vec![reference(Some("a"), resolved("Uri.billing", "Uri.billing"), 2)],
                ..file("src/a.ts")
            },
            File {
                declarations: vec![export("pay", 1)],
                references: vec![
                    reference(Some("pay"), resolved("a", "a"), 2),
                    reference(Some("pay"), resolved("Uri", "Uri"), 3),
                ],
                ..file("src/pay.ts")
            },
            File {
                declarations: vec![export("Uri", 1), declared(SymbolKind::Member, "Uri", "billing", 2)],
                references: vec![reference(Some("Uri"), resolved("Uri.billing", "Uri.billing"), 2)],
                ..file("src/uri.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let billing = place("acme/web", "src/uri.ts", Some("Uri.billing"), 2);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let a = place("acme/web", "src/a.ts", Some("a"), 1);
    let pay = place("acme/web", "src/pay.ts", Some("pay"), 1);
    let to_uri = [(&billing, How::Changed), (&uri, How::Reference)];

    assert_eq!(
        ask(
            &projects,
            &graph(Vec::new()),
            "acme/web",
            "src/uri.ts",
            Some("Uri.billing")
        )
        .affected,
        vec![
            reached(&[(&billing, How::Changed), (&a, How::Reference)], false),
            reached(&then(&to_uri, &pay, How::Reference), false),
            reached(&to_uri, false),
        ]
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```
cargo test --release --locked --bins -- impact::
```

Expected: the build fails: `Cut` has no field `direct`.

- [ ] **Step 3: Write the code**

```rust edit path=src/impact.rs
<<<<<<< find
use crate::stop::Stop;

=======
use crate::stop::Stop;

/// The longest chain a direct use has: a direct use is reached by a chain of length 0 or 1 (impact
/// closeness spec, Terms).
const DIRECT: usize = 1;

>>>>>>> replace
<<<<<<< find
    pub possible: usize,
}
=======
    pub possible: usize,
    /// The direct uses among the affected places left out (impact closeness spec TOTAL-2).
    pub direct: usize,
}
>>>>>>> replace
<<<<<<< find
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it; the
/// call sites that may reach it; and how many places the cut left out. The question is refused, with the
/// line that says why, when the graph holds no such project, file or symbol, or when the symbol's name
=======
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it; the
/// call sites that may reach it; and how many places the cut left out, which keeps the places nearest
/// the change (impact closeness spec NEAR-1). The question is refused, with the
/// line that says why, when the graph holds no such project, file or symbol, or when the symbol's name
>>>>>>> replace
<<<<<<< find
    let exact = dependents.reach(&changed, true);
    let mut affected: Vec<Affected> = dependents
        .reach(&changed, false)
=======
    let exact = dependents.reach(&changed, true);
    // Each affected place with the length of the chain it shows, which ranks it for the cut (impact
    // closeness spec NEAR-1).
    let mut affected: Vec<(usize, Affected)> = dependents
        .reach(&changed, false)
>>>>>>> replace
<<<<<<< find
        .filter(|(place, _)| !changed.contains(place))
        .map(|(place, chain)| match exact.get(&place) {
            Some(shown) => Affected {
                place,
                chain: shown.clone(),
                ambiguous: false,
            },
            None => Affected {
                place,
                chain,
                ambiguous: true,
            },
        })
=======
        .filter(|(place, _)| !changed.contains(place))
        .map(|(place, reach)| match exact.get(&place) {
            Some(shown) => (
                shown.length,
                Affected {
                    place,
                    chain: shown.chain.clone(),
                    ambiguous: false,
                },
            ),
            None => (
                reach.length,
                Affected {
                    place,
                    chain: reach.chain,
                    ambiguous: true,
                },
            ),
        })
>>>>>>> replace
<<<<<<< find

    affected.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    let mut by_hand = possible::places(graph, &symbols, &changed, &affected);
    let cut = possible::cut(&mut affected, &mut by_hand);

=======

    affected.sort_by(|(_, one), (_, other)| order(&one.place).cmp(&order(&other.place)));

    let touched: BTreeSet<Place> = changed
        .iter()
        .cloned()
        .chain(affected.iter().map(|(_, affected)| affected.place.clone()))
        .collect();
    let mut by_hand = possible::places(graph, &symbols, &touched);
    let (affected, cut) = possible::cut(affected, &mut by_hand);

>>>>>>> replace
```

```rust edit path=src/impact/possible.rs
<<<<<<< find

use super::{Affected, Cut, Possible, Symbols, at, order};
use crate::linking::{EndKind, Graph, Place};
=======

use super::{Affected, Cut, DIRECT, Possible, Symbols, at, order};
use crate::linking::{EndKind, Graph, Place};
>>>>>>> replace
<<<<<<< find
/// matched nothing; when a procedure is, every procedure run by a name from run time and every call by a
/// name that matched nothing. A call site at a place already changed or affected is left out
/// (yak-graph spec IMP-4).
pub fn places(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    changed: &[Place],
    affected: &[Affected],
) -> Vec<Possible> {
    let touched: BTreeSet<Place> = changed
        .iter()
        .cloned()
        .chain(affected.iter().map(|affected| affected.place.clone()))
        .collect();
    let route = holds(graph, symbols, &touched, |kind| matches!(kind, EndKind::Route { .. }));
    let procedure = holds(graph, symbols, &touched, |kind| {
        matches!(kind, EndKind::Procedure { .. })
=======
/// matched nothing; when a procedure is, every procedure run by a name from run time and every call by a
/// name that matched nothing. A call site at a place already changed or affected, one of the places
/// touched, is left out (yak-graph spec IMP-4).
pub fn places(graph: &Graph, symbols: &BTreeMap<&str, Symbols<'_>>, touched: &BTreeSet<Place>) -> Vec<Possible> {
    let route = holds(graph, symbols, touched, |kind| matches!(kind, EndKind::Route { .. }));
    let procedure = holds(graph, symbols, touched, |kind| {
        matches!(kind, EndKind::Procedure { .. })
>>>>>>> replace
<<<<<<< find

/// Cuts an answer at its limit: the affected places first, in their order, then the places that may be
/// affected, in the room left. It says how many of each it left out, and nothing when it left none out
/// (yak-graph spec IMP-6).
pub fn cut(affected: &mut Vec<Affected>, possible: &mut Vec<Possible>) -> Option<Cut> {
    let left = affected.len().saturating_sub(LIMIT);

    affected.truncate(LIMIT);

    let room = LIMIT - affected.len();
    let cut = Cut {
        affected: left,
        possible: possible.len().saturating_sub(room),
    };
=======

/// Cuts an answer at its limit. The affected places, each given in their order with the length of its
/// chain, are kept first, by rank: every certain place before every uncertain one, and within each a
/// shorter chain first, places of one rank in their order; those kept are listed in their order. The
/// places that may be affected take the room left, in their order. It says how many of each it left out,
/// and how many direct uses among them, and nothing when it left none out (yak-graph spec IMP-6; impact
/// closeness spec NEAR-1 to NEAR-3).
pub fn cut(affected: Vec<(usize, Affected)>, possible: &mut Vec<Possible>) -> (Vec<Affected>, Option<Cut>) {
    let mut ranked = affected;

    // The sort is stable, so places of one rank keep their order.
    ranked.sort_by_key(|(length, affected)| (affected.ambiguous, *length));

    let dropped = ranked.split_off(LIMIT.min(ranked.len()));
    let mut kept: Vec<Affected> = ranked.into_iter().map(|(_, affected)| affected).collect();

    kept.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    let room = LIMIT - kept.len();
    let cut = Cut {
        affected: dropped.len(),
        possible: possible.len().saturating_sub(room),
        direct: dropped.iter().filter(|(length, _)| *length <= DIRECT).count(),
    };
>>>>>>> replace
<<<<<<< find

    (cut.affected > 0 || cut.possible > 0).then_some(cut)
}
=======

    (kept, (cut.affected > 0 || cut.possible > 0).then_some(cut))
}
>>>>>>> replace
```

```rust path=src/impact/walk.rs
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
```

```rust edit path=src/impact_command/sample.rs
<<<<<<< find
            possible: 0,
        }),
=======
            possible: 0,
            direct: 2,
        }),
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```
cargo test --release --locked --bins -- impact::
```

Expected: every `impact::` test passes.

- [ ] **Step 5: Commit**

```
git add -A
git commit -m "Cut an impact answer at the places nearest the change"
```

Expected: one commit on `feat/impact-cut-by-closeness`.

### Task 2: List every direct use with `--direct`

**Implements:** DIRECT-1, DIRECT-2, DIRECT-3, PROOF-5, PROOF-6

**Test:** `cargo test --release --locked --bins -- impact::`

**Files:**
- Modify: `src/impact.rs`, `src/impact/possible.rs`, `src/cli.rs`, `src/main.rs`,
  `src/impact_command/sample.rs`, `CONTRIBUTING.md`
- Test: `src/impact/possible/tests.rs`, `src/impact/question/tests.rs`, `src/impact/tests.rs`,
  `tests/cli.test.rs`

**Interfaces:**
- Consumes: Task 1's `Reach`, `possible::cut` and `DIRECT`.
- Produces: `Question::direct`; `Command::Impact { direct, .. }`; `possible::places(graph, symbols, reached, listed)`; `possible::cut(affected, possible, direct)`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/impact/possible/tests.rs
<<<<<<< find
//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places, the nearest the change (yak-graph spec IMP-4, IMP-6; impact closeness spec NEAR-1 to
//! NEAR-3, PROOF-1, PROOF-2, PROOF-3a).

=======
//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places, the nearest the change, and the direct uses no cut leaves out (yak-graph spec IMP-4,
//! IMP-6; impact closeness spec NEAR-1 to NEAR-3, DIRECT-1, DIRECT-3, PROOF-1, PROOF-2, PROOF-3a,
//! PROOF-5, PROOF-6).

>>>>>>> replace
<<<<<<< find
            symbol,
        },
=======
            symbol,
            direct: false,
        },
>>>>>>> replace
<<<<<<< find
/// many calls of the front end are made at run time.
fn cut_at(affected: u32, unknown: u32) -> Answer {
    let api = Facts {
=======
/// many calls of the front end are made at run time.
fn cut_at(affected: u32, unknown: u32, direct: bool) -> Answer {
    let api = Facts {
>>>>>>> replace
<<<<<<< find
            symbol: None,
        },
=======
            symbol: None,
            direct,
        },
>>>>>>> replace
<<<<<<< find

    let answer = cut_at(498, 4);

=======

    let answer = cut_at(498, 4, false);

>>>>>>> replace
<<<<<<< find

    let answer = cut_at(501, 3);

=======

    let answer = cut_at(501, 3, false);

>>>>>>> replace
<<<<<<< find

    let answer = cut_at(497, 3);

=======

    let answer = cut_at(497, 3, false);

>>>>>>> replace
<<<<<<< find
/// is set; and whose `src/a.ts` declares `far` exports, each of which uses `src/z.ts`'s first export. The
/// places nearest the change sort last.
fn nearest(near: u32, maybe: bool, far: u32) -> Answer {
    let api = Facts {
=======
/// is set; and whose `src/a.ts` declares `far` exports, each of which uses `src/z.ts`'s first export. The
/// places nearest the change sort last. Only the direct uses are asked for when `direct` is set.
fn nearest(near: u32, maybe: bool, far: u32, direct: bool) -> Answer {
    let api = Facts {
>>>>>>> replace
<<<<<<< find
            symbol: Some("Routes.Map"),
        },
=======
            symbol: Some("Routes.Map"),
            direct,
        },
>>>>>>> replace
<<<<<<< find
fn a_cut_keeps_the_places_nearest_the_change_and_lists_them_in_their_order() {
    let answer = nearest(1, false, 500);
    let kept = symbols(&answer);
=======
fn a_cut_keeps_the_places_nearest_the_change_and_lists_them_in_their_order() {
    let answer = nearest(1, false, 500, false);
    let kept = symbols(&answer);
>>>>>>> replace
<<<<<<< find
fn a_cut_drops_an_uncertain_place_near_the_change_before_a_certain_one_farther_away() {
    let answer = nearest(499, true, 1);
    let kept = symbols(&answer);
=======
fn a_cut_drops_an_uncertain_place_near_the_change_before_a_certain_one_farther_away() {
    let answer = nearest(499, true, 1, false);
    let kept = symbols(&answer);
>>>>>>> replace
<<<<<<< find
    assert!(!kept.contains(&"maybe"), "{kept:?}");
}

=======
    assert!(!kept.contains(&"maybe"), "{kept:?}");
}

#[test]
fn every_direct_use_is_listed_uncut_and_nothing_farther() {
    let answer = nearest(600, false, 3, true);
    let kept = symbols(&answer);

    assert_eq!(answer.cut, None);
    assert_eq!(kept.len(), 600);
    assert!(kept.iter().all(|symbol| symbol.starts_with("near")), "{kept:?}");
}

#[test]
fn asked_for_the_direct_uses_the_places_that_may_be_affected_have_the_limit_to_themselves() {
    let answer = cut_at(600, 501, true);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            600,
            500,
            &Some(Cut {
                affected: 0,
                possible: 1,
                direct: 0
            })
        )
    );
}

>>>>>>> replace
```

```rust edit path=src/impact/question/tests.rs
<<<<<<< find
            symbol,
        },
=======
            symbol,
            direct: false,
        },
>>>>>>> replace
<<<<<<< find
                symbol: Some(symbol),
            },
=======
                symbol: Some(symbol),
                direct: false,
            },
>>>>>>> replace
<<<<<<< find
                symbol: Some("dbo.get_item"),
            }
=======
                symbol: Some("dbo.get_item"),
                direct: false,
            }
>>>>>>> replace
<<<<<<< find
                symbol: Some("Uri"),
            }
=======
                symbol: Some("Uri"),
                direct: false,
            }
>>>>>>> replace
<<<<<<< find
                symbol,
            },
=======
                symbol,
                direct: false,
            },
>>>>>>> replace
<<<<<<< find
                symbol: None,
            }
=======
                symbol: None,
                direct: false,
            }
>>>>>>> replace
```

```rust edit path=src/impact/tests.rs
<<<<<<< find
//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, what only an ambiguous link reaches, and the one package a place is part of (yak-graph
//! spec IMP-1, IMP-3, IMP-4, IMP-7, TEST-7).

=======
//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, what only an ambiguous link reaches, the one package a place is part of, and the
//! direct uses alone (yak-graph spec IMP-1, IMP-3, IMP-4, IMP-7, TEST-7; impact closeness spec DIRECT-2,
//! PROOF-6).

>>>>>>> replace
<<<<<<< find
fn ask(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: Option<&str>) -> Answer {
    answer(projects, graph, &Question { project, path, symbol }).expect("the question is answered")
}
=======
fn ask(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: Option<&str>) -> Answer {
    let direct = false;

    answer(
        projects,
        graph,
        &Question {
            project,
            path,
            symbol,
            direct,
        },
    )
    .expect("the question is answered")
}

/// The direct uses of a change to a project's symbol, its places affected.
fn direct_uses(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: &str) -> Vec<Affected> {
    let (symbol, direct) = (Some(symbol), true);

    answer(
        projects,
        graph,
        &Question {
            project,
            path,
            symbol,
            direct,
        },
    )
    .expect("the question is answered")
    .affected
}
>>>>>>> replace
<<<<<<< find
        );
    }
}

=======
        );
    }
}

#[test]
fn the_direct_uses_hold_an_uncertain_one_marked_at_its_uncertain_chain_and_nothing_farther() {
    let api = Facts {
        files: vec![File {
            declarations: vec![
                top_type("Acme.Api", "Items", 2),
                declared(SymbolKind::Member, "Acme.Api.Items", "Map", 4),
            ],
            ..file("Items.cs")
        }],
        ..Facts::default()
    };
    // `x` calls the route by an ambiguous link and uses `Orders`, which calls it by an exact one; `z` uses
    // `x`.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Orders", 1)],
                ..file("src/orders.ts")
            },
            File {
                declarations: vec![export("x", 1)],
                references: vec![reference(Some("x"), resolved("Orders", "Orders"), 2)],
                ..file("src/x.ts")
            },
            File {
                declarations: vec![export("z", 1)],
                references: vec![reference(Some("z"), resolved("x", "x"), 2)],
                ..file("src/z.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Items.cs", Some("Acme.Api.Items.Map"), 4);
    let orders = place("acme/web", "src/orders.ts", Some("Orders"), 1);
    let x = place("acme/web", "src/x.ts", Some("x"), 1);
    let maybe = State::Ambiguous {
        others: vec![place("acme/other", "Items.cs", Some("Acme.Other.Items.Map"), 4)],
    };
    let links = graph(vec![
        link(orders.clone(), map.clone(), LinkKind::Http),
        Link {
            state: maybe.clone(),
            ..link(x.clone(), map.clone(), LinkKind::Http)
        },
    ]);
    let to_orders = [(&map, How::Changed), (&orders, by(LinkKind::Http))];

    // Asked for everything, `x` is certain, two steps away.
    assert!(
        ask(&projects, &links, "acme/api", "Items.cs", Some("Items.Map"))
            .affected
            .contains(&reached(&then(&to_orders, &x, How::Reference), false))
    );
    assert_eq!(
        direct_uses(&projects, &links, "acme/api", "Items.cs", "Items.Map"),
        vec![
            reached(&to_orders, false),
            reached(
                &[
                    (&map, How::Changed),
                    (
                        &x,
                        How::Link {
                            kind: LinkKind::Http,
                            state: maybe
                        }
                    )
                ],
                true
            ),
        ]
    );
}

#[test]
fn a_reader_of_an_object_that_holds_the_member_changed_is_a_direct_use() {
    // `pick` destructures `Uri`, which holds `Uri.billing`, which holds `Uri.billing.run`; `deep` uses
    // `pick`.
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("deep", 1)],
                references: vec![reference(Some("deep"), resolved("pick", "pick"), 2)],
                ..file("src/deep.ts")
            },
            File {
                declarations: vec![export("pick", 1)],
                references: vec![reference(Some("pick"), resolved("Uri", "Uri"), 2)],
                ..file("src/pick.ts")
            },
            File {
                declarations: vec![
                    export("Uri", 1),
                    declared(SymbolKind::Member, "Uri", "billing", 2),
                    declared(SymbolKind::Member, "Uri.billing", "run", 2),
                ],
                references: vec![
                    reference(Some("Uri"), resolved("Uri.billing", "Uri.billing"), 2),
                    reference(Some("Uri.billing"), resolved("Uri.billing.run", "Uri.billing.run"), 2),
                ],
                ..file("src/uri.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let run = place("acme/web", "src/uri.ts", Some("Uri.billing.run"), 2);
    let billing = place("acme/web", "src/uri.ts", Some("Uri.billing"), 2);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let pick = place("acme/web", "src/pick.ts", Some("pick"), 1);
    let to_uri = [(&run, How::Changed), (&billing, How::Reference), (&uri, How::Reference)];

    assert_eq!(
        direct_uses(
            &projects,
            &graph(Vec::new()),
            "acme/web",
            "src/uri.ts",
            "Uri.billing.run"
        ),
        vec![
            reached(&then(&to_uri, &pick, How::Reference), false),
            reached(&to_uri, false),
            reached(&to_uri[..2], false),
        ]
    );
}

#[test]
fn a_caller_of_a_member_implementing_the_interface_member_changed_is_a_direct_use() {
    let api = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Store", "Caller", 2),
                    declared(SymbolKind::Member, "Acme.Store.Caller", "Run", 4),
                ],
                references: vec![reference(
                    Some("Acme.Store.Caller.Run"),
                    resolved("store.Save", "Acme.Store.Store.Save"),
                    5,
                )],
                ..file("Caller.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "IStore", 3),
                    declared(SymbolKind::Member, "Acme.Store.IStore", "Save", 5),
                ],
                ..file("IStore.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Outer", 2),
                    declared(SymbolKind::Member, "Acme.Store.Outer", "Go", 4),
                ],
                references: vec![reference(
                    Some("Acme.Store.Outer.Go"),
                    resolved("caller.Run", "Acme.Store.Caller.Run"),
                    5,
                )],
                ..file("Outer.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Store", 4),
                    declared(SymbolKind::Member, "Acme.Store.Store", "Save", 8),
                ],
                relations: vec![
                    relation("Acme.Store.Store", resolved("IStore", "Acme.Store.IStore")),
                    relation("Acme.Store.Store.Save", resolved("Save", "Acme.Store.IStore.Save")),
                ],
                ..file("Store.cs")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/api", &[], &api)];
    let save = place("acme/api", "IStore.cs", Some("Acme.Store.IStore.Save"), 5);
    let saved = place("acme/api", "Store.cs", Some("Acme.Store.Store.Save"), 8);
    let run = place("acme/api", "Caller.cs", Some("Acme.Store.Caller.Run"), 4);
    let to_saved = [(&save, How::Changed), (&saved, How::Implements)];

    assert_eq!(
        direct_uses(&projects, &graph(Vec::new()), "acme/api", "IStore.cs", "IStore.Save"),
        vec![
            reached(&then(&to_saved, &run, How::Reference), false),
            reached(&to_saved, false),
        ]
    );
}

#[test]
fn another_projects_use_of_the_package_as_a_whole_is_a_direct_use() {
    let ui = Facts {
        files: vec![File {
            declarations: vec![export("Button", 1)],
            ..file("src/button.ts")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("dark", 3)],
                ..file("src/dark.ts")
            },
            File {
                declarations: vec![export("deeper", 1)],
                references: vec![reference(Some("deeper"), resolved("dark", "dark"), 2)],
                ..file("src/deeper.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/ui", &[], &ui), project("acme/web", &[], &web)];
    let button = place("acme/ui", "src/button.ts", Some("Button"), 1);
    let published = place("acme/ui", "package.json", None, 0);
    let dark = place("acme/web", "src/dark.ts", Some("dark"), 3);
    let kind = LinkKind::Package {
        range: Some("^1.0.0".to_owned()),
        version: Some("1.2.0".to_owned()),
    };
    // `dark`'s import lands on the package as a whole.
    let links = Graph {
        ends: vec![publication("acme/ui", "package.json", Ecosystem::Npm, "@acme/ui")],
        links: vec![link(
            place("acme/web", "src/dark.ts", Some("dark"), 4),
            place("acme/ui", "package.json", None, 2),
            kind.clone(),
        )],
        unmatched: Vec::new(),
    };
    let to_package = [(&button, How::Changed), (&published, How::Published)];

    assert_eq!(
        direct_uses(&projects, &links, "acme/ui", "src/button.ts", "Button"),
        vec![
            reached(&to_package, false),
            reached(&then(&to_package, &dark, by(kind)), false),
        ]
    );
}

>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
/// The end of every refusal: the commands the binary answers, the last of them.
const ACCEPTED: &str = "impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json], and links \
                        --hand-off <file>";

=======
/// The end of every refusal: the commands the binary answers, the last of them.
const ACCEPTED: &str = "impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct], \
                        and links --hand-off <file>";

>>>>>>> replace
<<<<<<< find
    // takes only its hand-off file.
    let cases: [&[&str]; 17] = [
        &["analyze"],
=======
    // takes only its hand-off file.
    let cases: [&[&str]; 18] = [
        &["analyze"],
>>>>>>> replace
<<<<<<< find
        &["impact", "--json", "--json"],
        &["impact", "--symbol", "a", "--symbol", "b"],
=======
        &["impact", "--json", "--json"],
        &["impact", "--direct", "--direct"],
        &["impact", "--symbol", "a", "--symbol", "b"],
>>>>>>> replace
<<<<<<< find
    // Each is needed: a store's file, and the place the question changes (yak-graph spec CMD-1).
    let cases: [&[&str]; 3] = [
        &["impact", "--project", "acme/web", "--path", "src/app.ts"],
=======
    // Each is needed: a store's file, and the place the question changes (yak-graph spec CMD-1).
    let cases: [&[&str]; 4] = [
        &["impact", "--project", "acme/web", "--path", "src/app.ts"],
>>>>>>> replace
<<<<<<< find
        &["impact", "--hand-off", "a.json", "--project", "acme/web", "--json"],
    ];
=======
        &["impact", "--hand-off", "a.json", "--project", "acme/web", "--json"],
        &["impact", "--direct", "--project", "acme/web", "--path", "src/app.ts"],
    ];
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```
cargo test --release --locked --bins -- impact::
```

Expected: the build fails: `Question` has no field `direct`.

- [ ] **Step 3: Write the code**

```markdown edit path=CONTRIBUTING.md
<<<<<<< find
  stage 5.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
=======
  stage 5.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json] [--direct]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
>>>>>>> replace
<<<<<<< find
  files that did not parse, the names not resolved, and the call ends that matched nothing. It
  prints text for a person, or with `--json` one JSON document for yak. A question the store cannot
  answer, such as a path no project holds, stops the run with one line and exit 1; a command line it
=======
  files that did not parse, the names not resolved, and the call ends that matched nothing. It
  prints text for a person, or with `--json` one JSON document for yak. An answer is cut at 500
  places, keeping those nearest the change; with `--direct` it lists every direct use of the change
  instead, the places an edit such as a rename must change, and nothing further away, uncut. A question
  the store cannot
  answer, such as a path no project holds, stops the run with one line and exit 1; a command line it
>>>>>>> replace
```

```rust edit path=src/cli.rs
<<<<<<< find

/// The command that reads a store and prints its link ends and links (yak-graph spec CMD-2).
=======

/// The option of `impact` that asks for every direct use of the change, and nothing further away, uncut
/// (impact closeness spec DIRECT-1).
const DIRECT_OPTION: &str = "--direct";

/// The command that reads a store and prints its link ends and links (yak-graph spec CMD-2).
>>>>>>> replace
<<<<<<< find
                        [--hand-off <file>] [--all], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

=======
                        [--hand-off <file>] [--all], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json] [--direct], and links --hand-off <file>";

>>>>>>> replace
<<<<<<< find
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
    Impact {
=======
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document; with `direct`, only every direct use
    /// (yak-graph spec CMD-1; impact closeness spec DIRECT-1).
    Impact {
>>>>>>> replace
<<<<<<< find
        json: bool,
    },
=======
        json: bool,
        direct: bool,
    },
>>>>>>> replace
<<<<<<< find
/// `impact` and its options, each at most once, in any order: the hand-off file, the project and the
/// path, which it needs, and the symbol and `--json`, which it may have (yak-graph spec CMD-1, IMP-2).
fn impact(args: &[OsString]) -> Result<Command, String> {
=======
/// `impact` and its options, each at most once, in any order: the hand-off file, the project and the
/// path, which it needs, and the symbol, `--json` and `--direct`, which it may have (yak-graph spec
/// CMD-1, IMP-2; impact closeness spec DIRECT-1).
fn impact(args: &[OsString]) -> Result<Command, String> {
>>>>>>> replace
<<<<<<< find
    let mut json = false;
    let mut words = args[1..].iter();
=======
    let mut json = false;
    let mut direct = false;
    let mut words = args[1..].iter();
>>>>>>> replace
<<<<<<< find
            json = true;
            continue;
=======
            json = true;
            continue;
        }

        if option == Some(DIRECT_OPTION) && !direct {
            direct = true;
            continue;
>>>>>>> replace
<<<<<<< find
        json,
    })
=======
        json,
        direct,
    })
>>>>>>> replace
```

```rust edit path=src/impact.rs
<<<<<<< find
    pub symbol: Option<&'a str>,
}
=======
    pub symbol: Option<&'a str>,
    /// Whether only the direct uses are asked for, every one, uncut (impact closeness spec DIRECT-1).
    pub direct: bool,
}
>>>>>>> replace
<<<<<<< find
    let exact = dependents.reach(&changed, true);
    // Each affected place with the length of the chain it shows, which ranks it for the cut (impact
    // closeness spec NEAR-1).
    let mut affected: Vec<(usize, Affected)> = dependents
=======
    let exact = dependents.reach(&changed, true);
    let direct = question.direct;
    // Each affected place with the length of the chain it shows, which ranks it for the cut (impact
    // closeness spec NEAR-1). Asked for the direct uses, only those: one a certain chain of a direct use's
    // length reaches is certain, and any other is marked, at its uncertain chain (impact closeness spec
    // DIRECT-2).
    let mut affected: Vec<(usize, Affected)> = dependents
>>>>>>> replace
<<<<<<< find
        .filter(|(place, _)| !changed.contains(place))
        .map(|(place, reach)| match exact.get(&place) {
            Some(shown) => (
                shown.length,
=======
        .filter(|(place, _)| !changed.contains(place))
        .filter_map(|(place, reach)| match exact.get(&place) {
            Some(shown) if !direct || shown.length <= DIRECT => Some((
                shown.length,
>>>>>>> replace
<<<<<<< find
                },
            ),
            None => (
                reach.length,
=======
                },
            )),
            _ if direct && reach.length > DIRECT => None,
            _ => Some((
                reach.length,
>>>>>>> replace
<<<<<<< find
                },
            ),
        })
=======
                },
            )),
        })
>>>>>>> replace
<<<<<<< find

    let touched: BTreeSet<Place> = changed
        .iter()
=======

    let listed: BTreeSet<Place> = changed
        .iter()
>>>>>>> replace
<<<<<<< find
        .collect();
    let mut by_hand = possible::places(graph, &symbols, &touched);
    let (affected, cut) = possible::cut(affected, &mut by_hand);

=======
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

>>>>>>> replace
```

```rust edit path=src/impact/possible.rs
<<<<<<< find
/// matched nothing; when a procedure is, every procedure run by a name from run time and every call by a
/// name that matched nothing. A call site at a place already changed or affected, one of the places
/// touched, is left out (yak-graph spec IMP-4).
pub fn places(graph: &Graph, symbols: &BTreeMap<&str, Symbols<'_>>, touched: &BTreeSet<Place>) -> Vec<Possible> {
    let route = holds(graph, symbols, touched, |kind| matches!(kind, EndKind::Route { .. }));
    let procedure = holds(graph, symbols, touched, |kind| {
        matches!(kind, EndKind::Procedure { .. })
=======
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
>>>>>>> replace
<<<<<<< find
        })
        .filter(|possible| !touched.contains(&at(symbols, &possible.end.place)))
        .collect();
=======
        })
        .filter(|possible| !listed.contains(&at(symbols, &possible.end.place)))
        .collect();
>>>>>>> replace
<<<<<<< find

/// Whether a changed or affected place holds an end of the kind asked for.
fn holds(
=======

/// Whether one of the places reached holds an end of the kind asked for.
fn holds(
>>>>>>> replace
<<<<<<< find
    symbols: &BTreeMap<&str, Symbols<'_>>,
    touched: &BTreeSet<Place>,
    kind: fn(&EndKind) -> bool,
=======
    symbols: &BTreeMap<&str, Symbols<'_>>,
    reached: &BTreeSet<Place>,
    kind: fn(&EndKind) -> bool,
>>>>>>> replace
<<<<<<< find
        .iter()
        .any(|end| kind(&end.kind) && touched.contains(&at(symbols, &end.place)))
}
=======
        .iter()
        .any(|end| kind(&end.kind) && reached.contains(&at(symbols, &end.place)))
}
>>>>>>> replace
<<<<<<< find
/// places that may be affected take the room left, in their order. It says how many of each it left out,
/// and how many direct uses among them, and nothing when it left none out (yak-graph spec IMP-6; impact
/// closeness spec NEAR-1 to NEAR-3).
pub fn cut(affected: Vec<(usize, Affected)>, possible: &mut Vec<Possible>) -> (Vec<Affected>, Option<Cut>) {
    let mut ranked = affected;
=======
/// places that may be affected take the room left, in their order. It says how many of each it left out,
/// and how many direct uses among them, and nothing when it left none out. Asked for the direct uses, it
/// cuts no affected place, and the places that may be affected have the limit to themselves (yak-graph
/// spec IMP-6; impact closeness spec NEAR-1 to NEAR-3, DIRECT-1, DIRECT-3).
pub fn cut(
    affected: Vec<(usize, Affected)>,
    possible: &mut Vec<Possible>,
    direct: bool,
) -> (Vec<Affected>, Option<Cut>) {
    let mut ranked = affected;
>>>>>>> replace
<<<<<<< find

    let dropped = ranked.split_off(LIMIT.min(ranked.len()));
    let mut kept: Vec<Affected> = ranked.into_iter().map(|(_, affected)| affected).collect();
=======

    let keep = if direct { ranked.len() } else { LIMIT.min(ranked.len()) };
    let dropped = ranked.split_off(keep);
    let mut kept: Vec<Affected> = ranked.into_iter().map(|(_, affected)| affected).collect();
>>>>>>> replace
<<<<<<< find

    let room = LIMIT - kept.len();
    let cut = Cut {
=======

    let room = if direct { LIMIT } else { LIMIT - kept.len() };
    let cut = Cut {
>>>>>>> replace
```

```rust edit path=src/impact_command/sample.rs
<<<<<<< find
    symbol: Some("dbo.GetItem"),
};
=======
    symbol: Some("dbo.GetItem"),
    direct: false,
};
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
            json,
        }) => {
=======
            json,
            direct,
        }) => {
>>>>>>> replace
<<<<<<< find
                symbol: symbol.as_deref(),
            };
=======
                symbol: symbol.as_deref(),
                direct,
            };
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```
cargo test --release --locked --bins -- impact::
```

Expected: every `impact::` test passes; `cargo test --release --locked --test cli` passes too.

- [ ] **Step 5: Commit**

```
git add -A
git commit -m "List every direct use of a change with --direct"
```

Expected: one commit on `feat/impact-cut-by-closeness`.

### Task 3: Count every affected place, point to `--direct`, and say what the direct uses leave out

**Implements:** TOTAL-1, TOTAL-2, DIRECT-4, PROOF-3, PROOF-7, LATER-2

**Test:** `cargo test --release --locked --bins -- impact_command::`

**Files:**
- Modify: `src/impact_command.rs`, `src/impact_command/text.rs`, `src/impact_command/document.rs`
- Test: `src/impact_command/text/tests.rs`, `src/impact_command/document/tests.rs`

**Interfaces:**
- Consumes: Task 2's `Question::direct` and Task 1's `Cut::direct`.
- Produces: the text heading and notices, the JSON keys `cut.direct`, `question.direct` and `notListed`.

- [ ] **Step 1: Write the failing tests**

```rust edit path=src/impact_command/document/tests.rs
<<<<<<< find
//! An answer as one JSON document, for yak (yak-graph spec CMD-1, IMP-5, VERS-1).

=======
//! An answer as one JSON document, for yak (yak-graph spec CMD-1, IMP-5, VERS-1; impact closeness spec
//! TOTAL-2, DIRECT-4, LATER-2, PROOF-3, PROOF-5, PROOF-7).

>>>>>>> replace
<<<<<<< find
use super::{how, printed};
use crate::impact::How;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::linking::sample::place;
=======
use super::{how, printed};
use crate::impact::{How, Question};
use crate::impact_command::Report;
use crate::impact_command::sample::{QUESTION, answer, checkout, report, seen};
use crate::linking::sample::place;
>>>>>>> replace
<<<<<<< find
    assert_eq!(document["cut"], json!(null));
}
=======
    assert_eq!(document["cut"], json!(null));
    assert_eq!(document.get("notListed"), None);
}

#[test]
fn says_the_direct_uses_were_asked_for_and_what_they_leave_out() {
    let answer = answer(true, false);
    let checkout = checkout(Some("abc123"), false);
    let question = Question {
        direct: true,
        ..QUESTION
    };
    let document = printed(&Report {
        question: &question,
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert_eq!(
        document["question"],
        json!({ "project": "acme/db", "path": "GetItem.sql", "symbol": "dbo.GetItem", "direct": true })
    );
    assert_eq!(document["notListed"], json!(["reExports"]));
}
>>>>>>> replace
<<<<<<< find
    );
    assert_eq!(document["cut"], json!({ "affected": 2, "possible": 0 }));
}
=======
    );
    assert_eq!(document["cut"], json!({ "affected": 2, "possible": 0, "direct": 2 }));
}
>>>>>>> replace
```

```rust edit path=src/impact_command/text/tests.rs
<<<<<<< find
//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! and that nothing else depends on a place only when nothing was missed (yak-graph spec CMD-1, IMP-5).

=======
//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! that nothing else depends on a place only when nothing was missed, the count of every affected place
//! and the way to every direct use (yak-graph spec CMD-1, IMP-5; impact closeness spec TOTAL-1, TOTAL-2,
//! DIRECT-4, LATER-2, PROOF-3, PROOF-6, PROOF-7).

>>>>>>> replace
<<<<<<< find
use crate::facts::Note;
use crate::impact::How;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::linking::sample::place;
=======
use crate::facts::Note;
use crate::impact::{Cut, How, Question};
use crate::impact_command::Report;
use crate::impact_command::sample::{QUESTION, answer, checkout, report, seen};
use crate::linking::sample::place;
>>>>>>> replace
<<<<<<< find

Affected: 1
  acme/api
=======

Affected: 3 (the nearest 1 shown)
  acme/api
>>>>>>> replace
<<<<<<< find
Call ends that matched nothing: 1 HTTP calls, 0 procedure calls, 0 dependencies
The answer is cut: 2 affected places and 0 places that may be affected are left out."
    );
}
=======
Call ends that matched nothing: 1 HTTP calls, 0 procedure calls, 0 dependencies
The answer is cut: 2 affected places and 0 places that may be affected are left out.
2 of the affected places left out are direct uses: `--direct` lists every direct use of the change, uncut."
    );
}

#[test]
fn counts_every_affected_place_and_names_direct_only_when_the_cut_left_a_direct_use_out() {
    let checkout = checkout(None, false);
    let printed_with = |cut: Cut| {
        let answer = crate::impact::Answer {
            cut: Some(cut),
            ..answer(true, false)
        };

        printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()))
    };
    let farther = printed_with(Cut {
        affected: 4,
        possible: 0,
        direct: 0,
    });
    let possible = printed_with(Cut {
        affected: 0,
        possible: 3,
        direct: 0,
    });

    assert!(farther.contains("\nAffected: 5 (the nearest 1 shown)\n"), "{farther}");
    assert!(!farther.contains("--direct"), "{farther}");
    assert!(possible.contains("\nAffected: 1\n"), "{possible}");
    assert!(!possible.contains("--direct"), "{possible}");

    // An answer that is not cut counts what it lists.
    let whole = answer(true, false);
    let text = printed(&report(&whole, vec![seen(&checkout)], Unmatched::default()));

    assert!(text.contains("\nAffected: 1\n"), "{text}");
}

#[test]
fn the_direct_uses_are_counted_say_what_they_leave_out_and_never_point_to_direct() {
    let answer = answer(true, true);
    let checkout = checkout(Some("abc123"), false);
    let question = Question {
        direct: true,
        ..QUESTION
    };
    let text = printed(&Report {
        question: &question,
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert!(
        text.contains(
            "\nDirect uses: 1\n  Re-export statements (`export ... from`, `export * from`, an import exported again) \
             are not listed; an edit such as a rename may need them too.\n"
        ),
        "{text}"
    );
    assert!(!text.contains("`--direct` lists"), "{text}");
}

#[test]
fn never_says_nothing_else_depends_on_a_place_for_the_direct_uses() {
    let answer = answer(false, false);
    let checkout = checkout(Some("abc123"), false);
    let question = Question {
        direct: true,
        ..QUESTION
    };
    let text = printed(&Report {
        question: &question,
        ..report(&answer, vec![seen(&checkout)], Unmatched::default())
    });

    assert!(!text.contains("Nothing else depends on it."), "{text}");
}
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```
cargo test --release --locked --bins -- impact_command::
```

Expected: the text tests fail on the heading and the cut notice, and the document tests on `cut`.

- [ ] **Step 3: Write the code**

```rust edit path=src/impact_command.rs
<<<<<<< find
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, or the answer was cut. Such an answer never
    /// says that nothing else is affected (yak-graph spec IMP-5).
    pub fn short(&self) -> bool {
=======
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, the answer was cut, or it lists the direct
    /// uses, which leave out re-export statements. Such an answer never says that nothing else is affected
    /// (yak-graph spec IMP-5; impact closeness spec LATER-2).
    pub fn short(&self) -> bool {
>>>>>>> replace
<<<<<<< find
            || self.answer.cut.is_some()
    }
=======
            || self.answer.cut.is_some()
            || self.question.direct
    }
>>>>>>> replace
```

```rust edit path=src/impact_command/document.rs
<<<<<<< find
//! its chain and whether only an ambiguous link reaches it, the call sites that may reach a changed
//! place, the cut, each project as it was read, and how many call ends matched nothing. An object's keys
//! are sorted, so the same answer always prints the same bytes (yak-graph spec CMD-4).

=======
//! its chain and whether only an ambiguous link reaches it, the call sites that may reach a changed
//! place, the cut, each project as it was read, and how many call ends matched nothing; asked for the
//! direct uses, the question says so, and the document what those leave out. An object's keys are
//! sorted, so the same answer always prints the same bytes (yak-graph spec CMD-4; impact closeness spec
//! TOTAL-2, DIRECT-4, LATER-2).

>>>>>>> replace
<<<<<<< find
    let answer = report.answer;

    json!({
        "store": report.store,
=======
    let answer = report.answer;
    let mut document = json!({
        "store": report.store,
>>>>>>> replace
<<<<<<< find
        "possible": answer.possible.iter().map(possible).collect::<Vec<_>>(),
        "cut": answer.cut.as_ref().map(|cut| json!({ "affected": cut.affected, "possible": cut.possible })),
        "projects": report.seen.iter().map(seen).collect::<Vec<_>>(),
        "unmatched": unmatched(&report.unmatched),
    })
}
=======
        "possible": answer.possible.iter().map(possible).collect::<Vec<_>>(),
        "cut": answer.cut.as_ref().map(|cut| json!({
            "affected": cut.affected,
            "possible": cut.possible,
            "direct": cut.direct,
        })),
        "projects": report.seen.iter().map(seen).collect::<Vec<_>>(),
        "unmatched": unmatched(&report.unmatched),
    });

    // Only an answer asked for with `--direct` has these keys, so any other keeps its shape (impact
    // closeness spec DIRECT-4, LATER-2).
    if report.question.direct {
        document["question"]["direct"] = json!(true);
        document["notListed"] = json!(["reExports"]);
    }

    document
}
>>>>>>> replace
```

```rust edit path=src/impact_command/text.rs
<<<<<<< find
//! chain that reaches it, a step a line, and each call site that may reach a changed place says what
//! kind of call it is. Then each project as it was read, how many call ends matched nothing, and the cut.
//! An answer with nothing affected says that nothing else depends on the place only when nothing was
//! missed (yak-graph spec IMP-5).

=======
//! chain that reaches it, a step a line, and each call site that may reach a changed place says what
//! kind of call it is. Then each project as it was read, how many call ends matched nothing, and the cut,
//! pointing to `--direct` when it left a direct use out. The heading of the affected places counts them all,
//! or the direct uses. An answer with nothing affected says that nothing else depends on the place only
//! when nothing was missed (yak-graph spec IMP-5; impact closeness spec TOTAL-1, TOTAL-2, DIRECT-4,
//! LATER-2).

>>>>>>> replace
<<<<<<< find
    lines.push(String::new());
    lines.push(format!("Affected: {}", answer.affected.len()));

=======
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

>>>>>>> replace
<<<<<<< find
        ));
    }
=======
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
>>>>>>> replace
<<<<<<< find
    lines.join("\n")
}
=======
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
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```
cargo test --release --locked --bins -- impact_command::
```

Expected: every `impact_command::` test passes.

- [ ] **Step 5: Commit**

```
git add -A
git commit -m "Count every affected place and point to --direct"
```

Expected: one commit on `feat/impact-cut-by-closeness`.

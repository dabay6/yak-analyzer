# yak-graph 3: impact over the links: implementation plan

**Goal:** given a project, a file in it and optionally a symbol, the analyzer lists every place in the
store's projects that depends on it, each once at the shortest chain that reaches it, marks what only an
ambiguous link reaches, lists the call sites a person checks by hand, and cuts the answer at 500 places.

**Architecture:** `src/impact.rs` holds the question and the answer as Rust types, and `answer` builds
one from plan 2's `linking::Project`s and their `linking::Graph`. `impact::question` turns the question
into the changed places, or refuses it; `impact::walk` turns every reference, implementation and link
into "who depends on this place", the reverse of a use, and walks it breadth first from the changed
places; `impact::possible` lists the call sites that may be affected and cuts the answer. No command
exists yet, so every test writes its facts and links in the test, and the module is marked as not yet
used outside its tests, as `facts` and `linking` are. This is plan 3 of 7, its own pull request stacked
on plan 2's.

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** IMP-1, IMP-2, IMP-3, IMP-4, IMP-6

## Global constraints

- The answer follows uses backwards: a reference's place depends on what it references; a member that
  implements or overrides an interface or base member depends on it, and a place that references that
  interface or base member depends on every member that implements or overrides it; the place holding an
  HTTP call depends on the route's, a sender on the handler type and its handling members, a procedure
  call on the procedure, and a place that imports or references a package on the publisher's place it
  lands on (IMP-1).
- A change to a file is a change to every symbol it declares, and a change to a type a change to every
  member it declares; a member being affected does not make its type affected (IMP-1).
- The question is a project id, a path relative to the project's root with `/` between folders, and
  optionally a symbol: a C# member as `Type.Member`, a nested type with its enclosing types, the
  namespace before only when the shorter name matches more than one; a SQL object as `schema.name`; an
  export as its name; every overload one symbol. A path or symbol the graph does not hold, or a name that
  matches more than one, is refused with one line, naming the file's symbols when the path was found
  (IMP-2).
- Each affected place is listed once, at the shortest chain that reaches it; among chains of one length,
  the one whose places sort first, step by step. The answer is grouped by project, projects by id, then
  by file, files by path; within a file, by line, then symbol name; paths and names by their UTF-8 bytes
  (IMP-3).
- A place reached only through an ambiguous link is marked ambiguous. Unknown and unmatched procedure
  calls are listed apart when a procedure is changed or affected, unknown and unmatched HTTP calls when a
  route is (IMP-4).
- An answer is cut at 500 places, the affected places and those that may be affected together, the
  affected kept first in their order; it says it was cut and how many of each it left out (IMP-6).
- The same projects and links always give the same answer (CMD-4): every list is sorted, and the walk
  takes places in a fixed order.

## The decisions this plan makes

1. **Impact is its own module, over plan 2's links.** `answer(projects, graph, question)` takes the
   `linking::Project`s and the `linking::Graph` `linking::link` made of them, so the commands plan reads
   the hand-off file, runs the readers, links and asks, in that order. The answer is Rust types here; its
   text and JSON forms and the command line are the last plan's (CMD-1). A refused question is a `Stop`,
   one line, and the last plan says which exit code it takes (CMD-3).
2. **IMP-5 is the last plan's.** What an answer could not see comes from the readers' run (skipped
   projects, files that did not parse, names not resolved, each project's folder and commit) and from
   counting the graph's unmatched ends, which the command prints; this plan gives it the cut (IMP-6).
3. **A symbol is one place in its project, at its declaration in the first file that declares it,** as
   plan 2's `Index` finds it, so a link's place at the end's line and a reference to the symbol meet at
   one place. A symbol a place names that its project does not declare stays where it is used.
4. **Code outside every symbol is one place, its whole file, at line 0.** A top-level `MapGet` and the
   top-level code that sends its message are one place, so a route mapped there is reached by what its
   own file's top-level code reaches; and a question about the file changes it.
5. **A question's symbol matches a symbol the file declares whose full name is it, or ends with `.` and
   it,** compared exactly. That is how a C# member written `Type.Member`, a SQL object `schema.name` and
   an export's name each find their symbol, since a full name is the namespace, then each enclosing
   symbol, then the name (plan 2's decision 3). The overloads of a method share a full name, so they are
   one symbol.
6. **Only a reference the reader resolved to a symbol its project declares is followed.** A use of a
   package's symbol reaches the publishing project by plan 2's package links (LINK-4), and an unresolved
   name names nothing the graph holds.
7. **A type depends on the types it implements or extends,** as a member does on the member it
   implements or overrides; the reverse step, from a reference through an interface to its
   implementations, is a member's only, as IMP-1 says it.
8. **The package as a whole is affected by every place of the project that publishes it.** A reference
   or dependency that landed on a project's package rather than on one of its symbols (LINK-4) reaches
   the publication's place, which every changed or affected place of that project reaches in one step.
   It over-reports a change to a file no published build holds, which the spec's Risks prefer to a
   missing link.
9. **A place an exact chain reaches is shown at the shortest exact chain,** even where a shorter chain
   goes through an ambiguous link, so a place not marked ambiguous never shows one in its chain. A place
   reached only through an ambiguous link is shown at its shortest chain and marked (IMP-4).
10. **The changed places are listed apart, and are never among the affected.** A call site that may be
    affected is left out when its place is already changed or affected.
11. **The changed symbols include every symbol declared within them, at any depth and in any file,** so
    a partial type's members declared in another file change with it.
12. **Unit tests, one file per module,** with plan 2's `linking::sample` made visible to the crate's
    tests. As in plan 2, the plan format's test globs do not match `src/**/tests.rs`, so each task's Test
    line is the plain filtered `cargo test` and the tasks are applied whole.
13. **`linking::State` gains `Clone`,** so a chain's step can carry the state of the link that made it.

## Review focus

- **Places that reach each other in a circle.** A reference from a changed file back to a place it
  affects must not loop; `a_place_is_reached_once_at_its_shortest_chain_and_the_first_of_those_in_order`
  pins a reference from the changed export to the one that uses it.
- **Facts that nest a symbol in itself.** `Symbols::members` finds each symbol once and never the one it
  started from, so a cycle in `within` ends; no test writes one, since a reader that reports it is wrong,
  and the bound is read in review.
- **A whole-file question on a file the readers gave nothing for, as `package.json`.** It is refused as a
  file the graph does not hold, since the readers' files are the graph's; a project's package as a whole
  is reached through its publication (decision 8), not asked about.
- **A large store.** The walk sorts each step's places by their chains; a chain is as long as the
  answer's deepest place, so the cost grows with depth times breadth, which SPEED-1 measures on the
  motivating repositories.

### Task 1: The question, and the places it changes

**Implements:** IMP-2

**Test:** `cargo test --release --locked --bins -- impact::question::`

**Files:**
- Create: `src/impact.rs`, `src/impact/question.rs`, `src/impact/question/tests.rs`
- Modify: `src/main.rs`, `src/linking.rs`

**Interfaces:**
- Consumes: `facts::{Facts, Declaration}` with `Declaration::full_name`; `linking::{Project, Place}`;
  `linking::sample`; `stop::Stop`.
- Produces: `impact::Question`; the private `impact::{Symbols, at, order}`;
  `impact::question::changed(projects, symbols, question) -> Result<Vec<Place>, Stop>`; `linking::sample`,
  now public to the crate's tests.

- [ ] **Step 1: Write the failing tests**

```rust path=src/impact/question/tests.rs
//! What a question changes, and the questions refused (yak-graph spec IMP-1, IMP-2).

use std::collections::BTreeMap;

use super::changed;
use crate::facts::{Facts, File, SymbolKind};
use crate::impact::{Question, Symbols};
use crate::linking::sample::{declared, export, file, place, procedure, project, top_type};
use crate::linking::{Place, Project};

/// An API file that declares a type with an overloaded member and a nested type, and two types of one
/// simple name; a file that declares another member of the first type, as a partial type does; and a
/// file that declares nothing.
fn api() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api", "Items", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items", "Get", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items", "Get", 7),
                    declared(SymbolKind::Type, "Acme.Api.Items", "Route", 9),
                    declared(SymbolKind::Member, "Acme.Api.Items.Route", "Map", 11),
                    top_type("Acme.Api", "Orders", 20),
                    top_type("Acme.Other", "Orders", 30),
                ],
                ..file("Api/Items.cs")
            },
            File {
                declarations: vec![declared(SymbolKind::Member, "Acme.Api.Items", "Put", 4)],
                ..file("Api/Items.Put.cs")
            },
            file("Api/Blank.cs"),
        ],
        ..Facts::default()
    }
}

/// What the question changes in the projects given, or the line that refuses it.
fn ask(projects: &[Project<'_>], question: &Question<'_>) -> Result<Vec<Place>, String> {
    let symbols: BTreeMap<&str, Symbols<'_>> = projects
        .iter()
        .map(|project| (project.id, Symbols::new(project.facts)))
        .collect();

    changed(projects, &symbols, question).map_err(|stop| stop.line())
}

/// What a question about a file of the API changes.
fn in_api(path: &str, symbol: Option<&str>) -> Result<Vec<Place>, String> {
    let facts = api();

    ask(
        &[project("acme/api", &[], &facts)],
        &Question {
            project: "acme/api",
            path,
            symbol,
        },
    )
}

/// A place in the API.
fn api_at(file: &str, symbol: Option<&str>, line: u32) -> Place {
    place("acme/api", file, symbol, line)
}

#[test]
fn a_file_changes_as_a_whole_with_every_symbol_it_declares_and_every_one_within_them() {
    assert_eq!(
        in_api("Api/Items.cs", None),
        Ok(vec![
            api_at("Api/Items.Put.cs", Some("Acme.Api.Items.Put"), 4),
            api_at("Api/Items.cs", None, 0),
            api_at("Api/Items.cs", Some("Acme.Api.Items"), 3),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route"), 9),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11),
            api_at("Api/Items.cs", Some("Acme.Api.Orders"), 20),
            api_at("Api/Items.cs", Some("Acme.Other.Orders"), 30),
        ])
    );
}

#[test]
fn a_type_changes_with_every_symbol_within_it_at_any_depth_and_a_member_alone() {
    assert_eq!(
        in_api("Api/Items.cs", Some("Items")),
        Ok(vec![
            api_at("Api/Items.Put.cs", Some("Acme.Api.Items.Put"), 4),
            api_at("Api/Items.cs", Some("Acme.Api.Items"), 3),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route"), 9),
            api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11),
        ])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Items.Get")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Items.Get"), 5)])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Items.Route.Map")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Items.Route.Map"), 11)])
    );
}

#[test]
fn a_symbol_whose_short_name_matches_several_is_written_with_its_namespace() {
    assert_eq!(
        in_api("Api/Items.cs", Some("Orders")),
        Err(
            "yak-analyzer: the symbol Orders names more than one in Api/Items.cs of the project acme/api: \
             Acme.Api.Orders, Acme.Other.Orders; give the namespace before it"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Other.Orders")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Other.Orders"), 30)])
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("Acme.Api.Orders")),
        Ok(vec![api_at("Api/Items.cs", Some("Acme.Api.Orders"), 20)])
    );
}

#[test]
fn a_file_that_declares_nothing_changes_as_a_whole() {
    assert_eq!(in_api("Api/Blank.cs", None), Ok(vec![api_at("Api/Blank.cs", None, 0)]));
}

#[test]
fn a_sql_object_is_named_by_schema_and_name_and_an_export_by_its_name() {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![File {
            declarations: vec![export("Uri", 3)],
            ..file("src/api/uri.ts")
        }],
        ..Facts::default()
    };
    let projects = [project("acme/db", &[], &database), project("acme/web", &[], &web)];

    assert_eq!(
        ask(
            &projects,
            &Question {
                project: "acme/db",
                path: "dbo/get_item.sql",
                symbol: Some("dbo.get_item"),
            }
        ),
        Ok(vec![place("acme/db", "dbo/get_item.sql", Some("dbo.get_item"), 1)])
    );
    assert_eq!(
        ask(
            &projects,
            &Question {
                project: "acme/web",
                path: "src/api/uri.ts",
                symbol: Some("Uri"),
            }
        ),
        Ok(vec![place("acme/web", "src/api/uri.ts", Some("Uri"), 3)])
    );
}

#[test]
fn refuses_a_project_a_file_or_a_symbol_the_graph_does_not_hold() {
    let facts = api();

    assert_eq!(
        ask(
            &[project("acme/api", &[], &facts)],
            &Question {
                project: "acme/web",
                path: "Api/Items.cs",
                symbol: None,
            }
        ),
        Err("yak-analyzer: no project acme/web in the hand-off file; give the id of a project it lists".to_owned())
    );
    assert_eq!(
        in_api("api/items.cs", None),
        Err(
            "yak-analyzer: no file api/items.cs in the project acme/api; give its path from the project's root, \
             as git lists it"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Items.cs", Some("tems")),
        Err(
            "yak-analyzer: no symbol tems in Api/Items.cs of the project acme/api; it declares Acme.Api.Items, \
             Acme.Api.Items.Get, Acme.Api.Items.Route, Acme.Api.Items.Route.Map, Acme.Api.Orders, Acme.Other.Orders"
                .to_owned()
        )
    );
    assert_eq!(
        in_api("Api/Blank.cs", Some("Items")),
        Err("yak-analyzer: no symbol Items in Api/Blank.cs of the project acme/api; it declares no symbol".to_owned())
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- impact::question::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 12).

- [ ] **Step 3: Write the code**

```rust edit path=src/main.rs
<<<<<<< find
mod hand_off;
mod imports;
=======
mod hand_off;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod impact;
mod imports;
>>>>>>> replace
```

```rust edit path=src/linking.rs
<<<<<<< find
#[cfg(test)]
mod sample;
=======
#[cfg(test)]
pub mod sample;
>>>>>>> replace
```

```rust path=src/impact.rs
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
```

```rust path=src/impact/question.rs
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
            // A symbol is written as its full name, or the end of it after a `.`.
            let suffix = format!(".{symbol}");
            let matched: Vec<&String> = declared
                .iter()
                .filter(|name| name.as_str() == symbol || name.ends_with(&suffix))
                .collect();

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
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- impact::question::
```

Expected: the six tests in `impact::question::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/impact.rs src/impact src/main.rs src/linking.rs
git commit -m "feat(graph): read an impact question into the places it changes"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; `cargo fmt --check` and the tests pass;
the commit is made on `feat/yak-graph-impact`.

### Task 2: Who depends on each place, and the chains that reach them

**Implements:** IMP-1, IMP-3, IMP-4

**Test:** `cargo test --release --locked --bins -- impact::tests::`

**Files:**
- Create: `src/impact/walk.rs`, `src/impact/tests.rs`
- Modify: `src/impact.rs`, `src/linking.rs`

**Interfaces:**
- Consumes: `impact::{Question, Symbols, at, order}` and `impact::question::changed` from task 1;
  `facts::{Reference, Relation, SymbolKind}`; `linking::{Graph, Link, LinkKind, State, End, EndKind,
  Project, Place}`; `stop::Stop`.
- Produces: `impact::{Answer, Affected, Step, How}` and
  `impact::answer(projects, graph, question) -> Result<Answer, Stop>`, whose `Answer` holds `changed` and
  `affected`; the private `impact::walk::Dependents` with `new` and `reach`; `Symbols::kind`;
  `linking::State` with `Clone`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/impact/tests.rs
//! What a change affects, through references, implementations and links, each place once at its
//! shortest chain, and what only an ambiguous link reaches (yak-graph spec IMP-1, IMP-3, IMP-4).

use super::{Affected, Answer, How, Question, Step, answer};
use crate::facts::{Ecosystem, Facts, File, Reference, Relation, SymbolKind, Target};
use crate::linking::sample::{declared, export, file, place, procedure, project, resolved, top_type};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State};

/// A use of a symbol, in the symbol of the full name given or outside every symbol.
fn reference(within: Option<&str>, to: Target, line: u32) -> Reference {
    Reference {
        within: within.map(str::to_owned),
        to,
        call: None,
        line,
    }
}

/// What the type or member of the full name given implements, extends or overrides.
fn relation(from: &str, to: Target) -> Relation {
    Relation {
        from: from.to_owned(),
        to,
        arguments: Vec::new(),
    }
}

/// An exact link of the kind given, from the place that depends to the place it depends on.
fn link(from: Place, to: Place, kind: LinkKind) -> Link {
    Link {
        from,
        to,
        kind,
        state: State::Exact,
    }
}

/// A graph of the links given, with no ends.
fn graph(links: Vec<Link>) -> Graph {
    Graph {
        ends: Vec::new(),
        links,
        unmatched: Vec::new(),
    }
}

/// How an exact link of the kind given reaches a place.
fn by(kind: LinkKind) -> How {
    How::Link {
        kind,
        state: State::Exact,
    }
}

/// What changing a project's file, or a symbol in it, affects.
fn ask(projects: &[Project<'_>], graph: &Graph, project: &str, path: &str, symbol: Option<&str>) -> Answer {
    answer(projects, graph, &Question { project, path, symbol }).expect("the question is answered")
}

/// A chain with one more step: the place given, reached as given from the chain's last place.
fn then<'p>(chain: &[(&'p Place, How)], place: &'p Place, how: How) -> Vec<(&'p Place, How)> {
    let mut longer = chain.to_vec();

    longer.push((place, how));
    longer
}

/// A place reached by the chain given, each place with how it was reached from the one before, the first
/// a changed place.
fn reached(chain: &[(&Place, How)], ambiguous: bool) -> Affected {
    let chain: Vec<Step> = chain
        .iter()
        .map(|(place, how)| Step {
            place: (*place).clone(),
            how: how.clone(),
        })
        .collect();

    Affected {
        place: chain.last().expect("a chain has a step").place.clone(),
        chain,
        ambiguous,
    }
}

/// An API whose endpoint sends a message to a handler, which runs the repository's method through its
/// interface.
fn chain_api() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemEndpoint", 6),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemEndpoint", "Map", 8),
                ],
                ..file("Items/GetItemEndpoint.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "GetItemHandler", 7),
                    declared(SymbolKind::Member, "Acme.Api.Items.GetItemHandler", "Handle", 12),
                ],
                references: vec![reference(
                    Some("Acme.Api.Items.GetItemHandler.Handle"),
                    resolved("repository.GetItem", "Acme.Api.Items.IItemRepository.GetItem"),
                    14,
                )],
                ..file("Items/GetItemHandler.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "IItemRepository", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.IItemRepository", "GetItem", 5),
                ],
                ..file("Items/IItemRepository.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemRepository", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "GetItem", 9),
                ],
                relations: vec![
                    relation(
                        "Acme.Api.Items.ItemRepository",
                        resolved("IItemRepository", "Acme.Api.Items.IItemRepository"),
                    ),
                    relation(
                        "Acme.Api.Items.ItemRepository.GetItem",
                        resolved("GetItem", "Acme.Api.Items.IItemRepository.GetItem"),
                    ),
                ],
                ..file("Items/ItemRepository.cs")
            },
        ],
        ..Facts::default()
    }
}

/// A front end whose route constant one file's export uses, and another file's top-level code.
fn chain_web() -> Facts {
    Facts {
        files: vec![
            File {
                declarations: vec![export("Uri", 1)],
                ..file("src/api/uri.ts")
            },
            File {
                declarations: vec![export("loadItem", 3)],
                references: vec![reference(Some("loadItem"), resolved("Uri", "Uri"), 5)],
                ..file("src/items/load.ts")
            },
            File {
                references: vec![reference(None, resolved("Uri", "Uri"), 2)],
                ..file("src/items/view.tsx")
            },
        ],
        ..Facts::default()
    }
}

#[test]
fn a_procedure_reaches_the_front_end_through_the_api_each_step_named() {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let (api, web) = (chain_api(), chain_web());
    let projects = [
        project("acme/db", &[], &database),
        project("acme/api", &[], &api),
        project("acme/web", &[], &web),
    ];
    let get_item = place("acme/db", "dbo/get_item.sql", Some("dbo.get_item"), 1);
    let repository = place(
        "acme/api",
        "Items/ItemRepository.cs",
        Some("Acme.Api.Items.ItemRepository.GetItem"),
        9,
    );
    let handler = place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler"),
        7,
    );
    let handle = place(
        "acme/api",
        "Items/GetItemHandler.cs",
        Some("Acme.Api.Items.GetItemHandler.Handle"),
        12,
    );
    let map = place(
        "acme/api",
        "Items/GetItemEndpoint.cs",
        Some("Acme.Api.Items.GetItemEndpoint.Map"),
        8,
    );
    let uri = place("acme/web", "src/api/uri.ts", Some("Uri"), 1);
    let load = place("acme/web", "src/items/load.ts", Some("loadItem"), 3);
    let view = place("acme/web", "src/items/view.tsx", None, 0);
    // A link's places are where its ends are; the answer holds each symbol at its declaration.
    let links = graph(vec![
        link(
            Place {
                line: 10,
                ..repository.clone()
            },
            get_item.clone(),
            LinkKind::Procedure,
        ),
        link(Place { line: 9, ..map.clone() }, handler, LinkKind::Dispatch),
        link(Place { line: 9, ..map.clone() }, handle.clone(), LinkKind::Dispatch),
        link(
            Place { line: 2, ..uri.clone() },
            Place { line: 9, ..map.clone() },
            LinkKind::Http,
        ),
    ]);
    let answer = ask(&projects, &links, "acme/db", "dbo/get_item.sql", None);
    let through = How::Through("Acme.Api.Items.IItemRepository.GetItem".to_owned());
    let to_map = [
        (&get_item, How::Changed),
        (&repository, by(LinkKind::Procedure)),
        (&handle, through.clone()),
        (&map, by(LinkKind::Dispatch)),
    ];
    let to_uri = then(&to_map, &uri, by(LinkKind::Http));

    assert_eq!(
        answer.changed,
        vec![place("acme/db", "dbo/get_item.sql", None, 0), get_item.clone()]
    );
    assert_eq!(
        answer.affected,
        vec![
            reached(&to_map, false),
            reached(&to_map[..3], false),
            reached(&to_map[..2], false),
            reached(&to_uri, false),
            reached(&then(&to_uri, &load, How::Reference), false),
            reached(&then(&to_uri, &view, How::Reference), false),
        ]
    );
}

#[test]
fn an_interface_reaches_its_implementations_and_an_implementation_what_uses_the_interface() {
    let api = Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Store", "IStore", 3),
                    declared(SymbolKind::Member, "Acme.Store.IStore", "Save", 5),
                ],
                ..file("IStore.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Store", "Saver", 2),
                    declared(SymbolKind::Member, "Acme.Store.Saver", "Run", 6),
                ],
                references: vec![reference(
                    Some("Acme.Store.Saver.Run"),
                    resolved("store.Save", "Acme.Store.IStore.Save"),
                    8,
                )],
                ..file("Saver.cs")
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
    let none = graph(Vec::new());
    let interface = place("acme/api", "IStore.cs", Some("Acme.Store.IStore"), 3);
    let save = place("acme/api", "IStore.cs", Some("Acme.Store.IStore.Save"), 5);
    let run = place("acme/api", "Saver.cs", Some("Acme.Store.Saver.Run"), 6);
    let store = place("acme/api", "Store.cs", Some("Acme.Store.Store"), 4);
    let saved = place("acme/api", "Store.cs", Some("Acme.Store.Store.Save"), 8);

    // The type that uses the interface is not reached through its member.
    assert_eq!(
        ask(&projects, &none, "acme/api", "IStore.cs", Some("IStore")).affected,
        vec![
            reached(&[(&save, How::Changed), (&run, How::Reference)], false),
            reached(&[(&interface, How::Changed), (&store, How::Implements)], false),
            reached(&[(&save, How::Changed), (&saved, How::Implements)], false),
        ]
    );
    // The implementing member reaches what uses the interface's member, and neither the interface nor its
    // own type.
    assert_eq!(
        ask(&projects, &none, "acme/api", "Store.cs", Some("Store.Save")).affected,
        vec![reached(
            &[
                (&saved, How::Changed),
                (&run, How::Through("Acme.Store.IStore.Save".to_owned()))
            ],
            false
        )]
    );
}

#[test]
fn a_place_is_reached_once_at_its_shortest_chain_and_the_first_of_those_in_order() {
    let uses = |name: &str, line: u32, used: &[&str]| File {
        declarations: vec![export(name, line)],
        references: used
            .iter()
            .zip(2..)
            .map(|(used, line)| reference(Some(name), resolved(used, used), line))
            .collect(),
        ..file(&format!("src/{name}.ts"))
    };
    // `a` uses `e`, which uses `a`, so the walk comes back to a changed place.
    let web = Facts {
        files: vec![
            uses("a", 1, &["e"]),
            uses("b", 1, &["a"]),
            uses("c", 1, &["a"]),
            uses("d", 1, &["c", "b"]),
            uses("e", 1, &["d", "a"]),
        ],
        ..Facts::default()
    };
    let projects = [project("acme/web", &[], &web)];
    let at = |name: &str| place("acme/web", &format!("src/{name}.ts"), Some(name), 1);
    let (at_a, at_b, at_c, at_d, at_e) = (at("a"), at("b"), at("c"), at("d"), at("e"));

    assert_eq!(
        ask(&projects, &graph(Vec::new()), "acme/web", "src/a.ts", None).affected,
        vec![
            reached(&[(&at_a, How::Changed), (&at_b, How::Reference)], false),
            reached(&[(&at_a, How::Changed), (&at_c, How::Reference)], false),
            reached(
                &[(&at_a, How::Changed), (&at_b, How::Reference), (&at_d, How::Reference)],
                false
            ),
            reached(&[(&at_a, How::Changed), (&at_e, How::Reference)], false),
        ]
    );
}

#[test]
fn a_place_reached_only_through_an_ambiguous_link_is_marked_and_one_an_exact_chain_reaches_is_not() {
    let api = |namespace: &str| Facts {
        files: vec![File {
            declarations: vec![
                top_type(namespace, "Items", 2),
                declared(SymbolKind::Member, &format!("{namespace}.Items"), "Map", 4),
            ],
            ..file("Items.cs")
        }],
        ..Facts::default()
    };
    let (ours, theirs) = (api("Acme.Api"), api("Acme.Other"));
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("Orders", 1)],
                ..file("src/orders.ts")
            },
            File {
                declarations: vec![export("Uri", 1)],
                ..file("src/uri.ts")
            },
            File {
                declarations: vec![export("x", 1)],
                references: vec![
                    reference(Some("x"), resolved("Uri", "Uri"), 2),
                    reference(Some("x"), resolved("y", "y"), 3),
                ],
                ..file("src/x.ts")
            },
            File {
                declarations: vec![export("y", 1)],
                references: vec![reference(Some("y"), resolved("Orders", "Orders"), 2)],
                ..file("src/y.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [
        project("acme/api", &[], &ours),
        project("acme/other", &[], &theirs),
        project("acme/web", &[], &web),
    ];
    let map = place("acme/api", "Items.cs", Some("Acme.Api.Items.Map"), 4);
    let other = place("acme/other", "Items.cs", Some("Acme.Other.Items.Map"), 4);
    let orders = place("acme/web", "src/orders.ts", Some("Orders"), 1);
    let uri = place("acme/web", "src/uri.ts", Some("Uri"), 1);
    let x = place("acme/web", "src/x.ts", Some("x"), 1);
    let y = place("acme/web", "src/y.ts", Some("y"), 1);
    let ambiguous = |others: &Place| State::Ambiguous {
        others: vec![others.clone()],
    };
    let links = graph(vec![
        Link {
            state: ambiguous(&other),
            ..link(uri.clone(), map.clone(), LinkKind::Http)
        },
        Link {
            state: ambiguous(&map),
            ..link(uri.clone(), other.clone(), LinkKind::Http)
        },
        link(orders.clone(), map.clone(), LinkKind::Http),
    ]);
    let through_orders = [
        (&map, How::Changed),
        (&orders, by(LinkKind::Http)),
        (&y, How::Reference),
    ];

    assert_eq!(
        ask(&projects, &links, "acme/api", "Items.cs", Some("Items.Map")).affected,
        vec![
            reached(&through_orders[..2], false),
            reached(
                &[
                    (&map, How::Changed),
                    (
                        &uri,
                        How::Link {
                            kind: LinkKind::Http,
                            state: ambiguous(&other)
                        }
                    )
                ],
                true
            ),
            reached(&then(&through_orders, &x, How::Reference), false),
            reached(&through_orders, false),
        ]
    );
}

#[test]
fn a_package_is_affected_by_every_place_of_the_project_that_publishes_it() {
    let ui = Facts {
        files: vec![
            File {
                declarations: vec![export("Button", 1)],
                ..file("src/button.ts")
            },
            File {
                declarations: vec![export("theme", 1)],
                ..file("src/theme.ts")
            },
        ],
        ..Facts::default()
    };
    let web = Facts {
        files: vec![
            File {
                declarations: vec![export("dark", 3)],
                ..file("src/dark.ts")
            },
            File {
                declarations: vec![export("View", 2)],
                ..file("src/view.ts")
            },
        ],
        ..Facts::default()
    };
    let projects = [project("acme/ui", &[], &ui), project("acme/web", &[], &web)];
    let button = place("acme/ui", "src/button.ts", Some("Button"), 1);
    let changed = place("acme/ui", "src/button.ts", None, 0);
    let published = place("acme/ui", "package.json", None, 0);
    let depends = place("acme/web", "package.json", None, 0);
    let dark = place("acme/web", "src/dark.ts", Some("dark"), 3);
    let view = place("acme/web", "src/view.ts", Some("View"), 2);
    let package = || {
        by(LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: Some("1.2.0".to_owned()),
        })
    };
    let package_link = |from: Place, to: Place| Link {
        from,
        to,
        kind: LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: Some("1.2.0".to_owned()),
        },
        state: State::Exact,
    };
    // The dependency and the reference that lands on the package as a whole link to the publication's
    // place; the reference that lands on `Button` links to it.
    let links = Graph {
        ends: vec![End {
            place: place("acme/ui", "package.json", None, 2),
            kind: EndKind::Publication {
                ecosystem: Ecosystem::Npm,
                name: "@acme/ui".to_owned(),
                version: Some("1.2.0".to_owned()),
            },
        }],
        links: vec![
            package_link(
                place("acme/web", "package.json", None, 12),
                place("acme/ui", "package.json", None, 2),
            ),
            package_link(
                place("acme/web", "src/dark.ts", Some("dark"), 4),
                place("acme/ui", "package.json", None, 2),
            ),
            package_link(
                place("acme/web", "src/view.ts", Some("View"), 4),
                place("acme/ui", "src/button.ts", Some("Button"), 1),
            ),
        ],
        unmatched: Vec::new(),
    };
    let to_package = [(&changed, How::Changed), (&published, How::Published)];

    assert_eq!(
        ask(&projects, &links, "acme/ui", "src/button.ts", None).affected,
        vec![
            reached(&to_package, false),
            reached(&then(&to_package, &depends, package()), false),
            reached(&then(&to_package, &dark, package()), false),
            reached(&[(&button, How::Changed), (&view, package())], false),
        ]
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- impact::tests::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 12).

- [ ] **Step 3: Write the code**

```rust edit path=src/linking.rs
<<<<<<< find
/// Whether a link is the one match, or one of several (yak-graph spec LINK-5).
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
=======
/// Whether a link is the one match, or one of several (yak-graph spec LINK-5).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
>>>>>>> replace
```

```rust edit path=src/impact.rs
<<<<<<< find
//! place, its whole file, at line 0.

mod question;

use std::collections::{BTreeMap, BTreeSet};

use crate::facts::{Declaration, Facts};
use crate::linking::Place;
=======
//! place, its whole file, at line 0.
//!
//! The answer follows uses backwards: a place depends on what it references; on what it implements,
//! extends or overrides; on each member that implements an interface or base member it references; and
//! on the place a link from it reaches. Each place is listed once, at the shortest chain that reaches it,
//! and a place only an ambiguous link reaches is marked so (yak-graph spec IMP-1, IMP-3, IMP-4).

mod question;
#[cfg(test)]
mod tests;
mod walk;

use std::collections::{BTreeMap, BTreeSet};

use walk::Dependents;

use crate::facts::{Declaration, Facts, SymbolKind};
use crate::linking::{Graph, LinkKind, Place, Project, State};
use crate::stop::Stop;
>>>>>>> replace
<<<<<<< find
    /// The symbol, as its language names it: its full name, or the end of it after a `.`, when that
    /// matches one symbol the file declares.
    pub symbol: Option<&'a str>,
}
=======
    /// The symbol, as its language names it: its full name, or the end of it after a `.`, when that
    /// matches one symbol the file declares.
    pub symbol: Option<&'a str>,
}

/// What a change affects.
#[derive(Debug, PartialEq)]
pub struct Answer {
    /// The places the question changes, in the order of their places.
    pub changed: Vec<Place>,
    /// Every other place that depends on them, directly or through other places, each once, in the order
    /// of their places.
    pub affected: Vec<Affected>,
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
    /// It references the interface or base member of this full name, which the place before implements
    /// or overrides.
    Through(String),
    /// A link joins it to the place before.
    Link {
        /// What made the link.
        kind: LinkKind,
        /// Whether it is the one match, or one of several.
        state: State,
    },
    /// It is the place of the package that the project of the place before publishes.
    Published,
}

/// What changing the question's place affects in the projects as the graph links them: every place that
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it. The
/// question is refused, with the line that says why, when the graph holds no such project, file or
/// symbol, or when the symbol's name matches more than one (yak-graph spec IMP-2).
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
    let mut affected: Vec<Affected> = dependents
        .reach(&changed, false)
        .into_iter()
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
        .collect();

    affected.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    Ok(Answer { changed, affected })
}
>>>>>>> replace
<<<<<<< find
    /// Every symbol declared within the one given, at any depth. Each is found once, and never the one
=======
    /// The kind of a symbol the project declares.
    fn kind(&self, symbol: &str) -> Option<SymbolKind> {
        self.declared.get(symbol).map(|(_, declaration)| declaration.kind)
    }

    /// Every symbol declared within the one given, at any depth. Each is found once, and never the one
>>>>>>> replace
```

```rust path=src/impact/walk.rs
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
            // The places that reference each symbol the project declares.
            let mut referrers: BTreeMap<&str, Vec<Place>> = BTreeMap::new();

            for file in &project.facts.files {
                for reference in &file.references {
                    // Only a use the reader resolved to a symbol of the project names one; a use of a
                    // package's symbol reaches its publisher by a package link (yak-graph spec LINK-4).
                    let Some(full) = reference.to.full.as_deref().filter(|full| own.kind(full).is_some()) else {
                        continue;
                    };
                    let from = place(&file.path, reference.within.as_deref(), reference.line);

                    dependents.add(place(&file.path, Some(full), 0), from.clone(), How::Reference);
                    referrers.entry(full).or_default().push(from);
                }
            }

            for file in &project.facts.files {
                for relation in &file.relations {
                    let Some(full) = relation.to.full.as_deref().filter(|full| own.kind(full).is_some()) else {
                        continue;
                    };
                    let from = place(&file.path, Some(relation.from.as_str()), 0);

                    // A type or member depends on what it implements, extends or overrides.
                    dependents.add(place(&file.path, Some(full), 0), from.clone(), How::Implements);

                    // A place that references an interface or base member depends on each member that
                    // implements or overrides it.
                    if own.kind(&relation.from) == Some(SymbolKind::Member) {
                        for referrer in referrers.get(full).into_iter().flatten() {
                            dependents.add(from.clone(), referrer.clone(), How::Through(full.to_owned()));
                        }
                    }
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
                        }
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
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- impact::
```

Expected: the five tests in `impact::tests` and the six in `impact::question::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo test --release --locked
git add src/impact.rs src/impact src/linking.rs
git commit -m "feat(graph): walk what a change affects at the shortest chain"
```

Expected: `yak stack format` changes nothing or only formatting, which is committed with the work;
`yak stack check` reports no problem in the files committed; `cargo fmt --check` and the tests pass.

### Task 3: The places that may be affected, and the cut

**Implements:** IMP-4, IMP-6

**Test:** `cargo test --release --locked --bins -- impact::possible::`

**Files:**
- Create: `src/impact/possible.rs`, `src/impact/possible/tests.rs`
- Modify: `src/impact.rs`

**Interfaces:**
- Consumes: `impact::{answer, Affected, Symbols, at, order}` from tasks 1 and 2; `linking::{link, End,
  EndKind, Graph, Unmatched}`; `hand_off::rules::Method`; `hand_off::store::Supply`.
- Produces: `impact::{Possible, Cut}`; `Answer` gains `possible` and `cut`; the private
  `impact::possible::{places, cut}`.

- [ ] **Step 1: Write the failing tests**

```rust path=src/impact/possible/tests.rs
//! The call sites that may be affected, which a person checks by hand, and the cut that keeps an answer
//! to 500 places (yak-graph spec IMP-4, IMP-6).

use std::iter;

use serde_json::json;

use crate::facts::{Facts, File, Reference, SymbolKind, Value};
use crate::hand_off::rules::Method;
use crate::hand_off::store::Supply;
use crate::impact::{Answer, Cut, Question, answer};
use crate::linking::sample::{
    argument, constant, declared, export, file, place, procedure, project, resolved, rule, string, top_type, unresolved,
};
use crate::linking::{End, EndKind, Graph, Link, LinkKind, Place, Project, State, link};

/// An API that runs the database's procedure by name in a repository method, which a route's method
/// uses, and in the same method runs one by a name from run time; that runs another by a name from run
/// time; and that runs one by a name no project declares.
fn store_api() -> Facts {
    let runs = |within: &str, value: Value, line: u32| {
        string(within, value, argument(unresolved("ExecuteProcedure", &[]), 0), line)
    };
    Facts {
        files: vec![
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "Endpoints", 3),
                    declared(SymbolKind::Member, "Acme.Api.Items.Endpoints", "Map", 5),
                ],
                references: vec![Reference {
                    within: Some("Acme.Api.Items.Endpoints.Map".to_owned()),
                    to: resolved("repository.GetItem", "Acme.Api.Items.ItemRepository.GetItem"),
                    call: None,
                    line: 7,
                }],
                strings: vec![string(
                    "Acme.Api.Items.Endpoints.Map",
                    constant("items/{id}"),
                    argument(unresolved("MapGet", &[]), 0),
                    6,
                )],
                ..file("Items/Endpoints.cs")
            },
            File {
                declarations: vec![
                    top_type("Acme.Api.Items", "ItemRepository", 5),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "GetItem", 9),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "Run", 15),
                    declared(SymbolKind::Member, "Acme.Api.Items.ItemRepository", "Find", 20),
                ],
                strings: vec![
                    runs("Acme.Api.Items.ItemRepository.GetItem", constant("dbo.get_item"), 10),
                    runs("Acme.Api.Items.ItemRepository.GetItem", Value::Unknown, 11),
                    runs("Acme.Api.Items.ItemRepository.Run", Value::Unknown, 16),
                    runs("Acme.Api.Items.ItemRepository.Find", constant("dbo.find_item"), 21),
                ],
                ..file("Items/ItemRepository.cs")
            },
        ],
        ..Facts::default()
    }
}

/// The call sites that may be affected when the question is asked of a store of four projects, each by
/// its place, what kind of call it is, and the projects that could hold its match.
///
/// A database declares a procedure. An API runs it by name in one method, which a route's method uses,
/// and in the same method runs one by a name from run time; it runs another by a name from run time, and
/// one by a name no project declares. A front end calls the route from one export, which also makes a
/// call at run time, and from another makes a call at run time and calls a path no project maps. A last
/// project's routes were not read.
fn possible(project_id: &str, path: &str, symbol: Option<&str>) -> Vec<(Place, &'static str, Vec<String>)> {
    let database = Facts {
        files: vec![File {
            declarations: vec![procedure("dbo", "get_item")],
            ..file("dbo/get_item.sql")
        }],
        ..Facts::default()
    };
    let api = store_api();
    let sends =
        |within: &str, value: Value, line: u32| string(within, value, argument(unresolved("get", &[]), 0), line);
    let web = Facts {
        files: vec![File {
            declarations: vec![export("load", 2), export("save", 8)],
            strings: vec![
                sends("load", constant("items/{id}"), 3),
                sends("load", Value::Unknown, 4),
                sends("save", Value::Unknown, 9),
                sends("save", constant("orders"), 10),
            ],
            ..file("src/client.ts")
        }],
        ..Facts::default()
    };
    let legacy = Facts::default();
    let api_rules = vec![
        rule(&json!({ "kind": "procedure", "calls": [{ "name": "ExecuteProcedure", "argument": 0 }] })),
        rule(&json!({ "kind": "httpRoute", "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }] })),
    ];
    let web_rules = vec![rule(
        &json!({ "kind": "httpCall", "calls": [{ "name": "get", "method": "GET", "argument": 0 }] }),
    )];
    let projects = [
        project("acme/api", &api_rules, &api),
        project("acme/db", &[], &database),
        Project {
            id: "acme/legacy",
            rules: &[],
            facts: &legacy,
            unread: &[Supply::Route],
        },
        project("acme/web", &web_rules, &web),
    ];
    let graph = link(&projects);

    answer(
        &projects,
        &graph,
        &Question {
            project: project_id,
            path,
            symbol,
        },
    )
    .expect("the question is answered")
    .possible
    .into_iter()
    .map(|possible| {
        let kind = match possible.end.kind {
            EndKind::Call { path: None, .. } => "a call made at run time",
            EndKind::Call { .. } => "a call that matched nothing",
            EndKind::ProcedureCall { name: None } => "a procedure run by a name from run time",
            EndKind::ProcedureCall { .. } => "a procedure call that matched nothing",
            EndKind::Route { .. }
            | EndKind::Procedure { .. }
            | EndKind::Dependency { .. }
            | EndKind::Publication { .. } => "another end",
        };

        (possible.end.place, kind, possible.unknown)
    })
    .collect()
}

/// The answer when the API's one route is changed, and so many places of a front end call it, and so
/// many calls of the front end are made at run time.
fn cut_at(affected: u32, unknown: u32) -> Answer {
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
    let web = Facts::default();
    let projects = [project("acme/api", &[], &api), project("acme/web", &[], &web)];
    let map = place("acme/api", "Routes.cs", Some("Acme.Api.Routes.Map"), 2);
    let graph = Graph {
        ends: iter::once(End {
            place: map.clone(),
            kind: EndKind::Route {
                method: Method::Any,
                path: None,
            },
        })
        .chain((1..=unknown).map(|line| End {
            place: place("acme/web", "src/unknown.ts", Some("send"), line),
            kind: EndKind::Call {
                method: Method::Any,
                path: None,
            },
        }))
        .collect(),
        links: (1..=affected)
            .map(|line| Link {
                from: place("acme/web", "src/calls.ts", Some(format!("call{line}").as_str()), line),
                to: map.clone(),
                kind: LinkKind::Http,
                state: State::Exact,
            })
            .collect(),
        unmatched: Vec::new(),
    };

    answer(
        &projects,
        &graph,
        &Question {
            project: "acme/api",
            path: "Routes.cs",
            symbol: None,
        },
    )
    .expect("the question is answered")
}

#[test]
fn a_changed_procedure_lists_the_procedure_and_http_calls_not_yet_reached_that_may_reach_it() {
    let repository = |member: &str, line: u32| {
        place(
            "acme/api",
            "Items/ItemRepository.cs",
            Some(format!("Acme.Api.Items.ItemRepository.{member}").as_str()),
            line,
        )
    };
    let save = |line: u32| place("acme/web", "src/client.ts", Some("save"), line);

    // The calls in `GetItem` and `load`, which the change reaches, are left out.
    assert_eq!(
        possible("acme/db", "dbo/get_item.sql", None),
        vec![
            (
                repository("Run", 16),
                "a procedure run by a name from run time",
                Vec::new()
            ),
            (
                repository("Find", 21),
                "a procedure call that matched nothing",
                Vec::new()
            ),
            (save(9), "a call made at run time", Vec::new()),
            (save(10), "a call that matched nothing", vec!["acme/legacy".to_owned()]),
        ]
    );
}

#[test]
fn a_changed_route_lists_only_the_http_calls_and_a_change_to_neither_lists_none() {
    let save = |line: u32| place("acme/web", "src/client.ts", Some("save"), line);

    assert_eq!(
        possible("acme/api", "Items/Endpoints.cs", Some("Endpoints.Map")),
        vec![
            (save(9), "a call made at run time", Vec::new()),
            (save(10), "a call that matched nothing", vec!["acme/legacy".to_owned()]),
        ]
    );
    assert_eq!(
        possible("acme/api", "Items/ItemRepository.cs", Some("ItemRepository.Run")),
        Vec::new()
    );
}

#[test]
fn an_answer_is_cut_at_500_places_keeping_the_affected_ones_first() {
    let lines = |answer: &Answer| {
        (
            answer.affected.last().map(|affected| affected.place.line),
            answer
                .possible
                .iter()
                .map(|possible| possible.end.place.line)
                .collect::<Vec<_>>(),
        )
    };

    let answer = cut_at(498, 4);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            498,
            2,
            &Some(Cut {
                affected: 0,
                possible: 2
            })
        )
    );
    assert_eq!(lines(&answer), (Some(498), vec![1, 2]));

    let answer = cut_at(501, 3);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (
            500,
            0,
            &Some(Cut {
                affected: 1,
                possible: 3
            })
        )
    );
    assert_eq!(lines(&answer), (Some(500), Vec::new()));

    let answer = cut_at(497, 3);

    assert_eq!(
        (answer.affected.len(), answer.possible.len(), &answer.cut),
        (497, 3, &None)
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins -- impact::possible::
```

Expected: no test runs, since no module declares the test file yet: the output ends `test result: ok. 0
passed`. The tasks are applied whole (decision 12).

- [ ] **Step 3: Write the code**

```rust edit path=src/impact.rs
<<<<<<< find
//! and a place only an ambiguous link reaches is marked so (yak-graph spec IMP-1, IMP-3, IMP-4).

mod question;
=======
//! and a place only an ambiguous link reaches is marked so (yak-graph spec IMP-1, IMP-3, IMP-4). The call
//! sites that may reach a changed or affected route or procedure are listed apart, and the answer is cut
//! at its limit (yak-graph spec IMP-4, IMP-6).

mod possible;
mod question;
>>>>>>> replace
<<<<<<< find
use crate::linking::{Graph, LinkKind, Place, Project, State};
=======
use crate::linking::{End, Graph, LinkKind, Place, Project, State};
>>>>>>> replace
<<<<<<< find
    /// Every other place that depends on them, directly or through other places, each once, in the order
    /// of their places.
    pub affected: Vec<Affected>,
}
=======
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
}
>>>>>>> replace
<<<<<<< find
/// What changing the question's place affects in the projects as the graph links them: every place that
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it. The
/// question is refused, with the line that says why, when the graph holds no such project, file or
/// symbol, or when the symbol's name matches more than one (yak-graph spec IMP-2).
=======
/// What changing the question's place affects in the projects as the graph links them: every place that
/// depends on it, each once, in the order of their places, at the shortest chain that reaches it; the
/// call sites that may reach it; and how many places the cut left out. The question is refused, with the
/// line that says why, when the graph holds no such project, file or symbol, or when the symbol's name
/// matches more than one (yak-graph spec IMP-2).
>>>>>>> replace
<<<<<<< find
    affected.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    Ok(Answer { changed, affected })
}
=======
    affected.sort_by(|one, other| order(&one.place).cmp(&order(&other.place)));

    let mut by_hand = possible::places(graph, &symbols, &changed, &affected);
    let cut = possible::cut(&mut affected, &mut by_hand);

    Ok(Answer {
        changed,
        affected,
        possible: by_hand,
        cut,
    })
}
>>>>>>> replace
```

```rust path=src/impact/possible.rs
//! The call sites that may reach a changed or affected place, which a person checks by hand, and the cut
//! that keeps an answer to its limit (yak-graph spec IMP-4, IMP-6).

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use super::{Affected, Cut, Possible, Symbols, at, order};
use crate::linking::{EndKind, Graph, Place};

/// The most places an answer lists, the affected places and those that may be affected together
/// (yak-graph spec IMP-6).
const LIMIT: usize = 500;

/// The call sites that may reach a changed or affected place, in the order of their places: when a
/// route is changed or affected, every HTTP call made at run time and every one with a constant path that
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
    });
    let unknown = graph
        .ends
        .iter()
        .filter(|end| {
            matches!(
                end.kind,
                EndKind::Call { path: None, .. } | EndKind::ProcedureCall { name: None }
            )
        })
        .map(|end| Possible {
            end: end.clone(),
            unknown: Vec::new(),
        });
    let unmatched = graph.unmatched.iter().map(|unmatched| Possible {
        end: unmatched.end.clone(),
        unknown: unmatched.unknown.clone(),
    });
    let mut possible: Vec<Possible> = unknown
        .chain(unmatched)
        .filter(|possible| match possible.end.kind {
            EndKind::Call { .. } => route,
            EndKind::ProcedureCall { .. } => procedure,
            EndKind::Route { .. }
            | EndKind::Procedure { .. }
            | EndKind::Dependency { .. }
            | EndKind::Publication { .. } => false,
        })
        .filter(|possible| !touched.contains(&at(symbols, &possible.end.place)))
        .collect();

    possible.sort_by(|one, other| {
        order(&one.end.place)
            .cmp(&order(&other.end.place))
            .then_with(|| one.end.cmp(&other.end))
    });
    possible
}

/// Whether a changed or affected place holds an end of the kind asked for.
fn holds(
    graph: &Graph,
    symbols: &BTreeMap<&str, Symbols<'_>>,
    touched: &BTreeSet<Place>,
    kind: fn(&EndKind) -> bool,
) -> bool {
    graph
        .ends
        .iter()
        .any(|end| kind(&end.kind) && touched.contains(&at(symbols, &end.place)))
}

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

    possible.truncate(room);

    (cut.affected > 0 || cut.possible > 0).then_some(cut)
}
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins -- impact::
```

Expected: the three tests in `impact::possible::tests`, the five in `impact::tests` and the six in
`impact::question::tests` pass.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src/impact.rs src/impact
git commit -m "feat(graph): list the calls that may be affected and cut the answer"
```

Expected: every gate passes with no warning, clippy's included; the commit is made on
`feat/yak-graph-impact`.

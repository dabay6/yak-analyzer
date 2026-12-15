# yak-graph 8: the proof fixtures and package landing: implementation plan

**Goal:** an import of a package another project of the store publishes lands on the source file and
export its entry point leads to, not on the package as a whole; and the first slice is proven end to end
on made-up projects of the motivating shape, read by the built-in reader and the C# and SQL readers this
repository builds: the procedure's file reaches the front end's two files through the chain, every link
exact, and the cases TEST-2 lists each give the answer written in the test.

**Architecture:** the store's reading of a TypeScript project resolves each entry point of each package
it publishes (`.`, and each subpath `exports` names without a `*`) to the source files it leads to,
through the resolver's existing `through`, which maps build output back to source (MAP-1). The built-in
reader reports them as the published package's `entries`, and each import of a listed package with the
entry point it names, as its target's `subpath`. The package link (`linking::packages::landed`) then lands
such an import on the export of the name it uses in that source, or all of the file, before the name as
written and the package as a whole. The proof is `tests/proof.rs`, three projects each a git repository
of its own, with the store helpers `tests/store.rs` already has moved to `tests/support/store.rs` for both.
This is plan 8 of 9, its own pull request stacked on plan 7's; plan 9 carries the readers' release
(VERS-2) and what is owed (OWED-1, OWED-2).

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** LINK-4, TEST-1, TEST-2, RULE-8

## Global constraints

- An import of a package lands on the file and export it resolves to in the publishing project's source,
  by the existing reading's mapping of build output back to source; an import it cannot map lands on the
  publishing project's package as a whole. A C# reference into a package lands as before: the symbol of
  its full name, under each candidate namespace, else the package (LINK-4).
- The made-up projects follow CONTRIBUTING.md's rules (spec FIX-1): each a git repository of its own in
  the test's folder, written to the motivating shape without copying it (TEST-1).
- The tests that start the C# and SQL readers need them built; a reader not built fails the test with
  `dotnet test --solution readers/Readers.slnx`, and never skips (AMD-2, TEST-4).
- `[HttpGet]` under `[Route("api/stock")]` is the route `GET api/stock` (RULE-8).
- The answer is the same bytes for the same projects, so each expected answer is written in the test
  (CMD-4).

## The decisions this plan makes

1. **An entry point is one of the publisher's package's subpaths:** `.`, and each key of `exports` that
   begins `./` and holds no `*`. A pattern subpath (`./icons/*`) is left out: the file it leads to depends
   on the import, and an import of it lands as any import the publisher's entries do not name. An entry
   point that leads to no file is left out too.
2. **The publisher records its entries; the importer records its subpath.** `Published` gains `entries`,
   each a `subpath` and the source `files` it leads to; `Target` gains `subpath`, the entry point an
   import names: `.` for `@acme/ui`, `./button` for `@acme/ui/button`. Only the built-in reader fills
   them, and only for a store's reading (`Mode::Store`): an audit never links packages. The reader
   protocol is unchanged, so a reader program's facts carry neither.
3. **Where an import lands,** for each publisher whose entries name its subpath: in each file the entry
   leads to, the export of the name it uses (`src/button.ts.Button`), else all of the file
   (`src/button.ts.*`); else, when none of those is declared, the publisher's package as a whole. An
   import whose subpath no entry names lands as before. The link's state is LINK-5's, as before.
4. **The proof's projects:** `acme/web`, a front end whose `Routes` object holds the request paths, used by
   `src/item-page.ts` and `src/item-list.ts`, with an `http.get` that takes a path; `acme/api`, whose
   `ItemsGroup` supplies `/api/items` to the endpoints of its namespace, whose `GetItemEndpoint` sends a
   `GetItemQuery` through a mediator to `GetItemHandler.Handle`, which calls `IItemRepository.Get`, whose
   `ItemRepository` runs `dbo.GetItem` by name; and `acme/db`, which declares `dbo.GetItem`, reading the
   table `dbo.Items`. The same projects hold what TEST-2's cases need beside the chain: an order route
   under a `MapGroup` prefix that sends the same query, a front-end call of `http.get` with a template
   path and one with whatever path it is given, an `ItemLookup` that runs whatever procedure it is given,
   and a `StockController` with `[Route("api/stock")]` and an `[HttpGet]` method. A case that needs more
   (a second API, a package, a broken file, a worktree, 510 more uses) adds it in its own test.
5. **The rules are the generic pack's shapes,** written in the test: an HTTP call rule on the export
   `Routes` and the calls of `get`; an HTTP route rule with `MapGet`, `HttpGet`, the group type
   `IEndpointGroup`'s `Prefix` joined by namespace, the group attribute `Route` and the group call
   `MapGroup`; a dispatch rule on ``IRequestHandler`2``'s first type argument, sent by `Send`, handled by
   `Handle`; and a procedure rule on the first argument of `Run`.
6. **A reader that answers `failed`** is proven by plan 6's played reader
   (`skips_only_the_project_a_failed_answer_names`), not by the proof: the readers this repository builds
   name every file they cannot read or parse as not parsed (FACT-5), and a project file that is not XML
   is one of those, so neither answers `failed` for any project the proof can give it. The proof gives
   the other three: a command not found, a reader that exits before its `hello` (`git` with a command it
   does not know), and an entry the hand-off file says is not installed.
7. **`audit` is refused a store's file, and `impact` a wrong rule,** each with its line: TEST-2's "a wrong
   rule and a format 2 file given to `audit` refused" reads as HO-3's refusal of a wrong rule, by the
   commands that read rules, and HO-4's of a format 2 file by `audit`.
8. **The cut is reached with 510 more exports** in one front-end file, each using `Routes`: 519 affected
   places, of which 500 are kept and 19 left out, and the 2 places that may be affected left out after
   them (IMP-6).
9. **The store helpers move** from `tests/store.rs` to `tests/support/store.rs`, unchanged but public, so
   `tests/store.rs` and `tests/proof.rs` share one copy.
10. **The tasks are applied whole,** as in plans 2 to 7: the plan format's test globs match neither
    `src/**/tests.rs` nor `tests/proof.rs`.

## Review focus

- **An entry point that leads to several files** (a type declaration beside its script, MAP-1's twin)
  gives a candidate in each; an import of a name both declare is then ambiguous. No test has a twin.
- **A conditional `exports` value** (`{ "import": ..., "require": ... }`) resolves as the resolver
  resolves any import of it, through `through`; no test gives one.
- **A publisher whose `exports` is a string or an array** serves `.` alone; the built-in tests give an
  object.
- **The proof's C# compiles against nothing but the runtime:** the framework types (`IEndpointGroup`,
  `IMediator`, `IRequestHandler`) are not declared, as in the motivating projects' view of a package, so
  the rules match their simple names (RULE-1).
- **The proof starts `git` as a reader** for the case of a reader that exits; on a machine where `git`
  prints its usage on standard output, the reader would break the protocol instead, and the test's line
  would name that. `git` with a command it does not know writes only on standard error.

### Task 1: An import lands on the source its entry point leads to

**Implements:** LINK-4

**Test:** `cargo test --release --locked --bins`

**Files:**
- Modify: `src/facts.rs`, `src/resolve.rs`, `src/reading.rs`, `src/graph.rs`, `src/readers/protocol.rs`,
  `src/readers/built_in.rs`, `src/linking/packages.rs`, `src/strings.rs`, `src/imports/tests.rs`,
  `src/linking/sample.rs`, `src/linking/packages/tests.rs`, `src/readers/built_in/tests.rs`,
  `src/readers/external/tests.rs`, `src/readers/protocol/tests.rs`, `src/strings/tests.rs`

**Interfaces:**
- Consumes: `resolve::Resolver::through` and MAP-1's mapping; `packages::{Package, manifest_path}`;
  `reading::Mode::Store`; plan 2's `linking::packages::landed` and `Index::find`; `imports::EVERY`.
- Produces: `facts::Entry { subpath, files }`, `facts::Published::entries`, `facts::Target::subpath`;
  `resolve::Resolver::served` and `resolve::subpath`; `reading::Reading::served`, keyed by package folder.

- [ ] **Step 1: Write the failing tests**

A package link that lands an import on its entry point's export, on all of its file, and on the package;
the built-in reader's entries and an import's subpath; and the new fields in every test's facts.

```rust edit path=src/linking/packages/tests.rs
<<<<<<< find
//! The package links between the projects of one store, and where a reference into a package lands
//! (yak-graph spec RULE-6, LINK-4, LINK-5, LINK-6, TEST-3).

use crate::facts::{Dependency, Ecosystem, Facts, File, Published, Reference, Target};
use crate::hand_off::store::Supply;
use crate::linking::sample::{file, place, project, top_type, unresolved};
use crate::linking::{End, EndKind, Link, LinkKind, Place, Project, State, Unmatched, link};
=======
//! The package links between the projects of one store, and where a reference into a package lands
//! (yak-graph spec RULE-6, LINK-4, LINK-5, LINK-6, TEST-3).

use crate::facts::{Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, SymbolKind, Target};
use crate::hand_off::store::Supply;
use crate::linking::sample::{file, place, project, top_type, unresolved};
use crate::linking::{End, EndKind, Link, LinkKind, Place, Project, State, Unmatched, link};
>>>>>>> replace
<<<<<<< find
        version: Some(version.to_owned()),
        file: file.to_owned(),
        line,
    }
}

=======
        version: Some(version.to_owned()),
        file: file.to_owned(),
        line,
        entries: Vec::new(),
    }
}

>>>>>>> replace
<<<<<<< find
    );
}

#[test]
fn marks_a_dependency_that_matched_nothing_unknown_when_another_projects_packages_went_unread() {
    let web = Facts {
=======
    );
}

#[test]
fn lands_an_import_of_an_entry_point_on_the_export_of_its_source_file_or_on_all_of_the_file() {
    // The publisher serves `.` from its index and `./button` from the button's file; an import of an
    // entry point it does not serve lands as any other reference does (yak-graph spec LINK-4).
    let import = |name: &str, subpath: &str, line: u32| Reference {
        within: None,
        to: Target {
            package: Some("@acme/ui".to_owned()),
            subpath: Some(subpath.to_owned()),
            ..unresolved(name, &[])
        },
        call: None,
        line,
    };
    let export = |path: &str, name: &str, line: u32| Declaration {
        kind: SymbolKind::Export,
        name: name.to_owned(),
        namespace: Some(path.to_owned()),
        within: None,
        arity: 0,
        line,
    };
    let entry = |subpath: &str, file: &str| Entry {
        subpath: subpath.to_owned(),
        files: vec![file.to_owned()],
    };
    let app = Facts {
        files: vec![File {
            references: vec![
                import("Button", "./button", 3),
                import("Card", ".", 4),
                import("Missing", ".", 5),
                import("Dialog", "./dialog", 6),
            ],
            ..file("src/app.ts")
        }],
        ..web()
    };
    let ui = Facts {
        files: vec![
            File {
                declarations: vec![export("src/index.ts", "*", 1), export("src/index.ts", "Card", 2)],
                ..file("src/index.ts")
            },
            File {
                declarations: vec![export("src/button.ts", "*", 1), export("src/button.ts", "Button", 4)],
                ..file("src/button.ts")
            },
        ],
        published: vec![Published {
            entries: vec![entry(".", "src/index.ts"), entry("./button", "src/button.ts")],
            ..published(Ecosystem::Npm, "@acme/ui", "1.2.3", "package.json", 2)
        }],
        ..Facts::default()
    };
    let graph = link(&[project("acme/web", &[], &app), project("acme/ui", &[], &ui)]);
    let exact = |line: u32, to: Place| Link {
        from: place("acme/web", "src/app.ts", None, line),
        to,
        kind: package("^1.2.0", "1.2.3"),
        state: State::Exact,
    };

    assert_eq!(
        graph.links,
        vec![
            Link {
                from: manifest("acme/web", 12),
                to: manifest("acme/ui", 2),
                kind: package("^1.2.0", "1.2.3"),
                state: State::Exact,
            },
            exact(3, place("acme/ui", "src/button.ts", Some("src/button.ts.Button"), 4)),
            exact(4, place("acme/ui", "src/index.ts", Some("src/index.ts.Card"), 2)),
            exact(5, place("acme/ui", "src/index.ts", Some("src/index.ts.*"), 1)),
            exact(6, manifest("acme/ui", 2)),
        ]
    );
}

#[test]
fn marks_a_dependency_that_matched_nothing_unknown_when_another_projects_packages_went_unread() {
    let web = Facts {
>>>>>>> replace
```

```rust edit path=src/readers/built_in/tests.rs
<<<<<<< find

use super::BuiltIn;
use crate::facts::{
    Argument, Dependency, Ecosystem, Facts, Published, Reference, Site, StringUse, Target, Unparsed, Value,
};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
=======

use super::BuiltIn;
use crate::facts::{
    Argument, Dependency, Ecosystem, Entry, Facts, Published, Reference, Site, StringUse, Target, Unparsed, Value,
};
use crate::files::{File, Kind, Listing};
use crate::hand_off::rules::Position;
>>>>>>> replace
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: package.map(str::to_owned),
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: package.map(str::to_owned),
        subpath: None,
    }
}

>>>>>>> replace
<<<<<<< find
                "get",
                0
            ),
            reference("src/api.ts.*", unresolved("Button", Some("@acme/ui")), 6),
            passed(reference("src/api.ts.load", unresolved("thing", None), 5), "get", 3),
        ]
    );
=======
                "get",
                0
            ),
            reference(
                "src/api.ts.*",
                Target {
                    subpath: Some(".".to_owned()),
                    ..unresolved("Button", Some("@acme/ui"))
                },
                6,
            ),
            passed(reference("src/api.ts.load", unresolved("thing", None), 5), "get", 3),
        ]
    );
>>>>>>> replace
<<<<<<< find
            version: Some("2.0.0".to_owned()),
            file: "package.json".to_owned(),
            line: 2,
        }]
    );
    assert_eq!(
=======
            version: Some("2.0.0".to_owned()),
            file: "package.json".to_owned(),
            line: 2,
            entries: Vec::new(),
        }]
    );
    assert_eq!(
>>>>>>> replace
<<<<<<< find
    );
}

#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
    assert_eq!(
=======
    );
}

#[test]
fn reports_the_source_each_entry_point_of_a_published_package_leads_to_and_the_one_an_import_names() {
    // `.` and each subpath `exports` names without a `*` lead to their source, build output mapped back to
    // it; a pattern and an entry point that leads to no file are left out. An import of a listed package
    // keeps the entry point it names after the package's name (yak-graph spec LINK-4).
    let manifest = r#"{
  "name": "@acme/ui",
  "version": "1.2.3",
  "exports": {
    ".": "./src/index.ts",
    "./button": "./src/button.ts",
    "./icons/*": "./src/icons/*.ts",
    "./gone": "./src/gone.ts",
    "./card": "./dist/card.js"
  },
  "dependencies": {
    "@acme/icons": "^1.0.0"
  }
}
"#;
    let outcome = read(
        "built-in-entries",
        &[
            ("package.json", Kind::Manifest, manifest),
            ("src/index.ts", Kind::Script, "export * from './button';\n"),
            (
                "src/button.ts",
                Kind::Script,
                "import { Star } from '@acme/icons/star';\nexport const Button = Star;\n",
            ),
            ("src/card.ts", Kind::Script, "export const Card = 1;\n"),
            ("src/icons/star.ts", Kind::Script, "export const Star = 1;\n"),
        ],
    );
    let Outcome::Read(facts) = outcome else {
        panic!("the project is read: {outcome:?}");
    };
    let entry = |subpath: &str, file: &str| Entry {
        subpath: subpath.to_owned(),
        files: vec![file.to_owned()],
    };

    assert_eq!(
        facts
            .published
            .iter()
            .map(|published| &published.entries)
            .collect::<Vec<_>>(),
        vec![&vec![
            entry(".", "src/index.ts"),
            entry("./button", "src/button.ts"),
            entry("./card", "src/card.ts"),
        ]]
    );
    assert_eq!(
        facts
            .files
            .iter()
            .flat_map(|file| &file.references)
            .filter(|reference| reference.to.package.is_some())
            .map(|reference| reference.to.subpath.as_deref())
            .collect::<Vec<_>>(),
        vec![Some("./star")]
    );
}

#[test]
fn skips_the_files_it_takes_when_a_package_json_cannot_be_read() {
    assert_eq!(
>>>>>>> replace
```

```rust edit path=src/linking/sample.rs
<<<<<<< find
        namespaces: namespaces.iter().map(|namespace| (*namespace).to_owned()).collect(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: namespaces.iter().map(|namespace| (*namespace).to_owned()).collect(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
```

```rust edit path=src/imports/tests.rs
<<<<<<< find
                namespaces: Vec::new(),
                arity: 0,
                package: None,
            },
            position: Position::Index(position),
            receiver: None,
=======
                namespaces: Vec::new(),
                arity: 0,
                package: None,
                subpath: None,
            },
            position: Position::Index(position),
            receiver: None,
>>>>>>> replace
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find
                version: None,
                file: "Api.csproj".to_owned(),
                line: 4,
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
=======
                version: None,
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
            }],
            dependencies: Vec::new(),
            unparsed: vec![Unparsed {
>>>>>>> replace
```

```rust edit path=src/readers/protocol/tests.rs
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
<<<<<<< find
                version: Some("2.1.0".to_owned()),
                file: "Api.csproj".to_owned(),
                line: 4,
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
=======
                version: Some("2.1.0".to_owned()),
                file: "Api.csproj".to_owned(),
                line: 4,
                entries: Vec::new(),
            })),
            Ok(Message::Dependency(Dependency {
                ecosystem: Ecosystem::Npm,
>>>>>>> replace
```

```rust edit path=src/strings/tests.rs
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins
```

Expected: the build fails: `facts::Entry` does not exist, and neither `Published` has `entries` nor
`Target` `subpath`.

- [ ] **Step 3: Write the code**

```rust edit path=src/facts.rs
<<<<<<< find
    /// The package that holds it, when it is nothing in the project and the project's files say which
    /// package it is in.
    pub package: Option<String>,
}

/// The call a string or a reference is an argument of.
=======
    /// The package that holds it, when it is nothing in the project and the project's files say which
    /// package it is in.
    pub package: Option<String>,
    /// With a package, the entry point of it the use's import names, as a `package.json`'s `exports`
    /// writes it: `.` for the package itself, `./utils` for its subpath `utils` (yak-graph spec LINK-4).
    pub subpath: Option<String>,
}

/// The call a string or a reference is an argument of.
>>>>>>> replace
<<<<<<< find
    pub file: String,
    /// The line that names it.
    pub line: u32,
}

/// A package the project depends on.
=======
    pub file: String,
    /// The line that names it.
    pub line: u32,
    /// The source files each of its entry points leads to, where the reader can tell (yak-graph spec
    /// LINK-4).
    pub entries: Vec<Entry>,
}

/// An entry point of a published package, and the source files it leads to (yak-graph spec LINK-4).
#[derive(Debug, PartialEq)]
pub struct Entry {
    /// The entry point, as a `package.json`'s `exports` writes it: `.` for the package itself.
    pub subpath: String,
    /// The source files it leads to, by their paths from the root, sorted.
    pub files: Vec<String>,
}

/// A package the project depends on.
>>>>>>> replace
```

```rust edit path=src/resolve.rs
<<<<<<< find
use crate::files::Listing;
use crate::git;
use crate::imports::{Form, Import};
use crate::packages::{Package, Packages};
use crate::scripts::Scripts;
use crate::stop::Stop;
use crate::tsconfig::Configs;
=======
use crate::files::Listing;
use crate::git;
use crate::imports::{Form, Import};
use crate::packages::{self, Package, Packages};
use crate::scripts::Scripts;
use crate::stop::Stop;
use crate::tsconfig::Configs;
>>>>>>> replace
<<<<<<< find
        }
    }

    /// The files a word of a command names, from the folder, from the root, the command runs in: the
    /// path itself, or the source of build output, mapped back by the package the path lies in (spec
    /// ENTRY-7, ENTRY-7a; comparison spec CI-2).
=======
        }
    }

    /// The source files each entry point of a package leads to, by the subpath an import names after the
    /// package's name, as `exports` writes it: `.` for the package itself, and each subpath its `exports`
    /// names without a `*`. An entry point that leads to no file is left out (yak-graph spec LINK-4).
    pub fn served(&self, package: &'p Package) -> Vec<(String, Vec<String>)> {
        let importing = packages::manifest_path(&package.folder);
        let mut subpaths = vec![".".to_owned()];

        if let Some(map) = package.exports.as_ref().and_then(Value::as_object) {
            subpaths.extend(
                map.keys()
                    .filter(|key| key.starts_with("./") && !key.contains('*'))
                    .cloned(),
            );
        }

        subpaths
            .into_iter()
            .filter_map(|subpath| match self.through(&importing, package, &subpath[1..]) {
                Found::Done(Outcome::Files(files)) => Some((subpath, files)),
                _ => None,
            })
            .collect()
    }

    /// The files a word of a command names, from the folder, from the root, the command runs in: the
    /// path itself, or the source of build output, mapped back by the package the path lies in (spec
    /// ENTRY-7, ENTRY-7a; comparison spec CI-2).
>>>>>>> replace
<<<<<<< find
    })
}

/// The name of the package a bare specifier names: its first segment, or its first two when it begins
/// with `@` (spec RES-2).
fn package_name(specifier: &str) -> String {
=======
    })
}

/// The entry point of a package a bare specifier names, as a `package.json`'s `exports` writes it: `.`
/// for the package itself, `./utils` for `name/utils` (yak-graph spec LINK-4).
pub fn subpath(specifier: &str) -> String {
    let specifier = written_path(specifier);

    format!(".{}", &specifier[package_name(specifier).len().min(specifier.len())..])
}

/// The name of the package a bare specifier names: its first segment, or its first two when it begins
/// with `@` (spec RES-2).
fn package_name(specifier: &str) -> String {
>>>>>>> replace
```

```rust edit path=src/reading.rs
<<<<<<< find
    /// The settings of duplication the declarations give, one of each for the whole run (duplication
    /// spec TUNE-7).
    pub duplication: Settings,
}

/// What every reading of a run starts from: the hand-off file, the root, and the notices so far.
=======
    /// The settings of duplication the declarations give, one of each for the whole run (duplication
    /// spec TUNE-7).
    pub duplication: Settings,
    /// In a store's reading, the source files each entry point of each package the project publishes
    /// leads to, by the package's folder; nothing in a checkout's (yak-graph spec LINK-4).
    pub served: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

/// What every reading of a run starts from: the hand-off file, the root, and the notices so far.
>>>>>>> replace
<<<<<<< find
    // git failing while the base was read stops the run (dead-code spec COMMIT-4).
    tree.failure()?;

    Ok(Reading {
        handed: handed.is_some(),
        files: listing.files,
=======
    // git failing while the base was read stops the run (dead-code spec COMMIT-4).
    tree.failure()?;

    // Where an import of each package the project publishes lands, for another project's package link.
    let served = if mode == Mode::Store {
        packages
            .list
            .iter()
            .filter(|package| package.name.is_some() && !package.private)
            .map(|package| (package.folder.clone(), resolver.served(package)))
            .collect()
    } else {
        BTreeMap::new()
    };

    Ok(Reading {
        handed: handed.is_some(),
        files: listing.files,
>>>>>>> replace
<<<<<<< find
        notices,
        limits: Limits::of(handed),
        duplication,
    })
}
=======
        notices,
        limits: Limits::of(handed),
        duplication,
        served,
    })
}
>>>>>>> replace
```

```rust edit path=src/graph.rs
<<<<<<< find
        notices,
        limits: _,
        duplication: _,
    } = reading;
    let mut document = json!({
        "entries": entry_points(&entries),
=======
        notices,
        limits: _,
        duplication: _,
        served: _,
    } = reading;
    let mut document = json!({
        "entries": entry_points(&entries),
>>>>>>> replace
```

```rust edit path=src/readers/protocol.rs
<<<<<<< find
        version: optional_text(fields, "version")?,
        file: text(fields, "file")?,
        line: line(fields)?,
    })
}

=======
        version: optional_text(fields, "version")?,
        file: text(fields, "file")?,
        line: line(fields)?,
        entries: Vec::new(),
    })
}

>>>>>>> replace
<<<<<<< find
        namespaces: texts(fields, "namespaces")?,
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
    })
}

=======
        namespaces: texts(fields, "namespaces")?,
        arity: count(fields, "arity")?,
        package: optional_text(fields, "package")?,
        subpath: None,
    })
}

>>>>>>> replace
```

```rust edit path=src/readers/built_in.rs
<<<<<<< find

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Facts, File, Published, Reference, StringUse, SymbolKind, Target,
    Unparsed,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Named, Read};
use crate::packages::{self, Packages};
use crate::reading::{self, Reading};
use crate::resolve::{Outcome as Led, Place};
use crate::uses::Landing;

/// The analyzer's own reader of TypeScript and JavaScript.
=======

use super::{Outcome, Reader, Request};
use crate::facts::{
    Argument, Declaration, Dependency, Ecosystem, Entry, Facts, File, Published, Reference, StringUse, SymbolKind,
    Target, Unparsed,
};
use crate::hand_off::HandOff;
use crate::hand_off::rules::Position;
use crate::imports::{EVERY, Named, Read};
use crate::packages;
use crate::reading::{self, Reading};
use crate::resolve::{self, Outcome as Led, Place};
use crate::uses::Landing;

/// The analyzer's own reader of TypeScript and JavaScript.
>>>>>>> replace
<<<<<<< find
        .iter()
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();
    let (published, dependencies) = packaged(&reading.packages);

    Facts {
        files,
=======
        .iter()
        .map(|(path, read)| file(reading, &landing, path, read))
        .collect();
    let (published, dependencies) = packaged(reading);

    Facts {
        files,
>>>>>>> replace
<<<<<<< find
            .collect(),
        Some(Led::Outside(Place::Builtin)) => Vec::new(),
        Some(Led::Outside(Place::Package { name: package, listed })) => {
            vec![unresolved(written, listed.then(|| package.clone()))]
        }
        _ => vec![unresolved(written, None)],
    }
=======
            .collect(),
        Some(Led::Outside(Place::Builtin)) => Vec::new(),
        Some(Led::Outside(Place::Package { name: package, listed })) => {
            let mut target = unresolved(written, listed.then(|| package.clone()));

            // The entry point of the package the import names, where its import lands in the publisher's
            // source (yak-graph spec LINK-4).
            if *listed {
                target.subpath = Some(resolve::subpath(&read.imports[index].specifier));
            }

            vec![target]
        }
        _ => vec![unresolved(written, None)],
    }
>>>>>>> replace
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package,
        subpath: None,
    }
}

>>>>>>> replace
<<<<<<< find
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The packages the project's `package.json` files publish, each that has a name and is not private, and
/// those they depend on, with the range each asks for (yak-graph spec FACT-6).
fn packaged(packages: &Packages) -> (Vec<Published>, Vec<Dependency>) {
    let mut published = Vec::new();
    let mut dependencies = Vec::new();

    for package in &packages.list {
        let file = packages::manifest_path(&package.folder);
        let at = |key: &str| package.lines.get(key).copied().unwrap_or(1);

=======
    u32::try_from(line).unwrap_or(u32::MAX)
}

/// The packages the project's `package.json` files publish, each that has a name and is not private, with
/// the source each entry point leads to, and those they depend on, with the range each asks for
/// (yak-graph spec FACT-6, LINK-4).
fn packaged(reading: &Reading) -> (Vec<Published>, Vec<Dependency>) {
    let mut published = Vec::new();
    let mut dependencies = Vec::new();

    for package in &reading.packages.list {
        let file = packages::manifest_path(&package.folder);
        let at = |key: &str| package.lines.get(key).copied().unwrap_or(1);

>>>>>>> replace
<<<<<<< find
                version: package.version.clone(),
                file: file.clone(),
                line: at("name"),
            });
        }

=======
                version: package.version.clone(),
                file: file.clone(),
                line: at("name"),
                entries: reading
                    .served
                    .get(&package.folder)
                    .into_iter()
                    .flatten()
                    .map(|(subpath, files)| Entry {
                        subpath: subpath.clone(),
                        files: files.clone(),
                    })
                    .collect(),
            });
        }

>>>>>>> replace
```

```rust edit path=src/strings.rs
<<<<<<< find
        namespaces: Vec::new(),
        arity: 0,
        package: None,
    }
}

=======
        namespaces: Vec::new(),
        arity: 0,
        package: None,
        subpath: None,
    }
}

>>>>>>> replace
```

```rust edit path=src/linking/packages.rs
<<<<<<< find
//! The package links: a project that depends on a package another project of the graph publishes links
//! to it, with the range it asks for and the version the publisher's source states, and each of its
//! references into the package lands on the symbol of that name in the publisher's source, or on the
//! package as a whole (yak-graph spec RULE-6, LINK-4).
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
=======
//! The package links: a project that depends on a package another project of the graph publishes links
//! to it, with the range it asks for and the version the publisher's source states, and each of its
//! references into the package lands on the symbol of that name in the publisher's source, or on the
//! package as a whole (yak-graph spec RULE-6, LINK-4). An import of a TypeScript or JavaScript package
//! lands on the source file its entry point leads to in the publisher, by the existing reading's mapping
//! of build output back to source.
//!
//! Two projects that publish one name make the link ambiguous, both listed. A package's name compares
//! as its ecosystem compares it: npm's exactly, `NuGet`'s without regard to letter case. A project's
>>>>>>> replace
<<<<<<< find

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Published};

/// The packages the project depends on and those it publishes, as link ends.
pub fn ends(index: &Index<'_>) -> Vec<End> {
=======

use super::{End, EndKind, Index, Link, LinkKind, Place, linked, projects};
use crate::facts::{Dependency, Ecosystem, Published};
use crate::imports::EVERY;

/// The packages the project depends on and those it publishes, as link ends.
pub fn ends(index: &Index<'_>) -> Vec<End> {
>>>>>>> replace
<<<<<<< find
    (links, unmatched)
}

/// Where each of the depending project's references into the package lands: the symbol of the name it
/// is written as, in full, under each namespace it may be in, or as written, in each publisher's
/// source; or each publisher's package as a whole when none declares one. One landing is exact, several
/// ambiguous (yak-graph spec LINK-4, CS-3). Each link carries the range of the dependency given, the
/// project's first entry for the package.
fn landed(index: &Index<'_>, dependency: &Dependency, publishers: &[(&Index<'_>, &Published)]) -> Vec<Link> {
    let mut links = Vec::new();

=======
    (links, unmatched)
}

/// Where each of the depending project's references into the package lands: for an import of an entry
/// point the publisher's source serves, the export of the name it uses in that source, or all of the
/// file; otherwise the symbol of the name it is written as, in full, under each namespace it may be in,
/// or as written, in each publisher's source; or each publisher's package as a whole when none declares
/// one. One landing is exact, several ambiguous (yak-graph spec LINK-4, CS-3). Each link carries the range
/// of the dependency given, the project's first entry for the package.
fn landed(index: &Index<'_>, dependency: &Dependency, publishers: &[(&Index<'_>, &Published)]) -> Vec<Link> {
    let mut links = Vec::new();

>>>>>>> replace
<<<<<<< find
            let mut targets: Vec<(Place, LinkKind)> = publishers
                .iter()
                .flat_map(|(other, published)| {
                    written
                        .iter()
                        .filter_map(|name| {
                            other.find(name).map(|(path, declaration)| {
                                (
                                    other.place(path, Some(name), declaration.line),
                                    package(dependency, published),
                                )
                            })
=======
            let mut targets: Vec<(Place, LinkKind)> = publishers
                .iter()
                .flat_map(|(other, published)| {
                    // An import of an entry point the publisher's source serves lands on that source:
                    // the export of the name it uses, else all of the file (yak-graph spec LINK-4).
                    let names = match served(published, to.subpath.as_deref()) {
                        Some(files) => files
                            .iter()
                            .filter_map(|file| {
                                [format!("{file}.{}", to.name), format!("{file}.{EVERY}")]
                                    .into_iter()
                                    .find(|name| other.find(name).is_some())
                            })
                            .collect(),
                        None => written.clone(),
                    };

                    names
                        .into_iter()
                        .filter_map(|name| {
                            other.find(&name).map(|(path, declaration)| {
                                (
                                    other.place(path, Some(&name), declaration.line),
                                    package(dependency, published),
                                )
                            })
>>>>>>> replace
<<<<<<< find
    links
}

/// The package link from a dependency to one of its publishers, with the range asked for and the
/// version published.
fn package(dependency: &Dependency, published: &Published) -> LinkKind {
=======
    links
}

/// The source files the entry point of a package an import names leads to in its publisher's source,
/// where the import names one and the publisher's reader could tell (yak-graph spec LINK-4).
fn served<'p>(published: &'p Published, subpath: Option<&str>) -> Option<&'p [String]> {
    let subpath = subpath?;

    published
        .entries
        .iter()
        .find(|entry| entry.subpath == subpath)
        .map(|entry| entry.files.as_slice())
}

/// The package link from a dependency to one of its publishers, with the range asked for and the
/// version published.
fn package(dependency: &Dependency, published: &Published) -> LinkKind {
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins
```

Expected: every test passes,
`lands_an_import_of_an_entry_point_on_the_export_of_its_source_file_or_on_all_of_the_file` and
`reports_the_source_each_entry_point_of_a_published_package_leads_to_and_the_one_an_import_names` among
them, and `reports_each_use_from_the_export_that_holds_it_to_where_it_lands` with the import of
`@acme/ui`'s subpath `.`.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src
git commit -m "feat(graph): land a package import on the source its entry point leads to"
```

Expected: every gate passes with no warning; the commit is made on `feat/yak-graph-proof`.

### Task 2: The proof on made-up projects

**Implements:** TEST-1, TEST-2, RULE-8

**Test:** `cargo test --release --locked --test proof --test store`

**Files:**
- Create: `tests/support/store.rs`, `tests/proof.rs`
- Modify: `tests/store.rs`, `Cargo.toml`

**Interfaces:**
- Consumes: task 1's landing; plan 7's `impact` and `links` commands and their JSON; `tests/support/
  project.rs`'s `Project`, `printed`; the readers built under `target/readers/bin/`.
- Produces: `tests/support/store.rs`'s `reader`, `text`, `csharp`, `sql`, `member`, `store`, `run`,
  `places`, moved from `tests/store.rs`; the `proof` test target.

- [ ] **Step 1: Write the tests**

The store helpers, moved; the proof's projects and its twelve cases.

```rust path=tests/support/store.rs
//! What the tests that run `impact` and `links` on a store of made-up projects share: the readers this
//! repository builds, a store's hand-off file, and the places of an answer (yak-graph spec AMD-2).

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use crate::project::Project;

/// The path of a reader this repository builds, by its project's folder and its assembly's name. A
/// reader not built fails the test with the one command that builds it (yak-graph spec AMD-2).
pub fn reader(project: &str, assembly: &str) -> String {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/readers/bin")
        .join(project)
        .join("debug")
        .join(format!("{assembly}.dll"));

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/Readers.slnx` first"
    );

    text(&built)
}

/// A path as text.
pub fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// The entry of the C# reader this repository builds.
pub fn csharp() -> Value {
    json!({
        "name": "csharp",
        "version": "0.1.0",
        "extensions": [".cs", ".csproj", ".props"],
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// The entry of the SQL reader this repository builds.
pub fn sql() -> Value {
    json!({
        "name": "sql",
        "version": "0.1.0",
        "extensions": [".sql"],
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// A project of a store: its id, its checkout and the rules given.
pub fn member(id: &str, project: &Project, rules: &Value) -> Value {
    json!({
        "id": id,
        "root": text(&project.root),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "rules": rules
    })
}

/// Writes the hand-off file of the store `acme`, with the projects and readers given, in its own folder
/// under the first project's, and returns its path.
pub fn store(home: &Path, projects: &[Value], readers: &[Value]) -> String {
    let folder = home.join("store");
    let file = folder.join("hand-off.json");

    fs::create_dir_all(&folder).expect("the folder can be made");
    fs::write(
        &file,
        json!({
            "formatVersion": 2,
            "store": "acme",
            "projects": projects,
            "readers": readers
        })
        .to_string(),
    )
    .expect("the hand-off file can be written");

    text(&file)
}

/// Runs a command of the binary on the store's hand-off file, with the arguments given after it.
pub fn run(project: &Project, command: &str, hand_off: &str, args: &[&str]) -> Output {
    project.start(command, |binary| {
        binary.args(["--hand-off", hand_off]).args(args);
    })
}

/// The places of an answer's list, each as its project, file and symbol.
pub fn places(list: &Value) -> Vec<(String, String, Value)> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            let place = if item["place"].is_object() {
                &item["place"]
            } else {
                item
            };

            (
                place["project"].as_str().expect("a project").to_owned(),
                place["file"].as_str().expect("a file").to_owned(),
                place["symbol"].clone(),
            )
        })
        .collect()
}
```

```rust edit path=tests/store.rs
<<<<<<< find
)]
#[path = "support/project.rs"]
mod project;

use std::fs;
use std::path::Path;
use std::process::Output;

use serde_json::{Value, json};

use project::{Project, printed, stopped};

/// The path of a reader this repository builds, by its project's folder and its assembly's name. A
/// reader not built fails the test with the one command that builds it (yak-graph spec AMD-2).
fn reader(project: &str, assembly: &str) -> String {
    let built = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/readers/bin")
        .join(project)
        .join("debug")
        .join(format!("{assembly}.dll"));

    assert!(
        built.is_file(),
        "the reader {assembly} is not built; run `dotnet test --solution readers/Readers.slnx` first"
    );

    text(&built)
}

/// A path as text.
fn text(path: &Path) -> String {
    path.to_str().expect("the test's folder is valid UTF-8").to_owned()
}

/// The entry of the C# reader this repository builds.
fn csharp() -> Value {
    json!({
        "name": "csharp",
        "version": "0.1.0",
        "extensions": [".cs", ".csproj", ".props"],
        "runtime": ".NET 10 runtime",
        "supplies": ["route", "call", "package"],
        "command": ["dotnet", reader("CSharp", "yak-reader-csharp")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// The entry of the SQL reader this repository builds.
fn sql() -> Value {
    json!({
        "name": "sql",
        "version": "0.1.0",
        "extensions": [".sql"],
        "runtime": ".NET 10 runtime",
        "supplies": ["procedure"],
        "command": ["dotnet", reader("Sql", "yak-reader-sql")],
        "update": "dotnet test --solution readers/Readers.slnx"
    })
}

/// A project of a store: its id, its checkout and the rules given.
fn member(id: &str, project: &Project, rules: &Value) -> Value {
    json!({
        "id": id,
        "root": text(&project.root),
        "detection": { "folders": ["."], "truncated": false },
        "stacks": [],
        "rules": rules
    })
}

/// Writes the hand-off file of the store `acme`, with the projects and readers given, in its own folder
/// under the first project's, and returns its path.
fn store(home: &Path, projects: &[Value], readers: &[Value]) -> String {
    let folder = home.join("store");
    let file = folder.join("hand-off.json");

    fs::create_dir_all(&folder).expect("the folder can be made");
    fs::write(
        &file,
        json!({
            "formatVersion": 2,
            "store": "acme",
            "projects": projects,
            "readers": readers
        })
        .to_string(),
    )
    .expect("the hand-off file can be written");

    text(&file)
}

/// Runs a command of the binary on the store's hand-off file, with the arguments given after it.
fn run(project: &Project, command: &str, hand_off: &str, args: &[&str]) -> Output {
    project.start(command, |binary| {
        binary.args(["--hand-off", hand_off]).args(args);
    })
}

/// A store of one TypeScript project, `acme/web`, whose `src/app.ts` calls `greet` from `src/greet.ts`,
/// in the test's folder of the name given.
=======
)]
#[path = "support/project.rs"]
mod project;
#[path = "support/store.rs"]
mod stores;

use serde_json::{Value, json};

use project::{Project, printed, stopped};
use stores::{csharp, member, places, run, sql, store, text};

/// A store of one TypeScript project, `acme/web`, whose `src/app.ts` calls `greet` from `src/greet.ts`,
/// in the test's folder of the name given.
>>>>>>> replace
<<<<<<< find
    (web, hand_off)
}

/// A store of a C# project, `acme/api`, which publishes a package and whose method `Acme.Items.Get` runs the procedure `dbo.GetItem`
/// that a SQL project, `acme/db`, declares, with the readers this repository builds, in the test's folders
/// whose names begin with the name given.
fn procedures(name: &str) -> (Project, Project, String) {
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));
=======
    (web, hand_off)
}

/// A store of a C# project, `acme/api`, which publishes a package and whose method `Acme.Items.Get` runs
/// the procedure `dbo.GetItem` that a SQL project, `acme/db`, declares, with the readers this repository
/// builds, in the test's folders whose names begin with the name given.
fn procedures(name: &str) -> (Project, Project, String) {
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));
>>>>>>> replace
<<<<<<< find
    (api, db, hand_off)
}

/// The places of an answer's list, each as its project, file and symbol.
fn places(list: &Value) -> Vec<(String, String, Value)> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|item| {
            let place = if item["place"].is_object() {
                &item["place"]
            } else {
                item
            };

            (
                place["project"].as_str().expect("a project").to_owned(),
                place["file"].as_str().expect("a file").to_owned(),
                place["symbol"].clone(),
            )
        })
        .collect()
}

#[test]
fn impact_finds_the_files_that_use_a_changed_typescript_export() {
    let (web, hand_off) = web("store-typescript");
=======
    (api, db, hand_off)
}

#[test]
fn impact_finds_the_files_that_use_a_changed_typescript_export() {
    let (web, hand_off) = web("store-typescript");
>>>>>>> replace
```

```rust path=tests/proof.rs
//! The first slice's proof: made-up projects of the motivating shape, each a git repository of its own,
//! read by the built-in reader and by the C# and SQL readers this repository builds, and the answers
//! `impact` and `links` give about them (yak-graph spec TEST-1, TEST-2, RULE-8).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
)]
#[path = "support/project.rs"]
mod project;
#[path = "support/store.rs"]
mod stores;

use std::fmt::Write as _;

use serde_json::{Value, json};

use project::{Project, printed};
use stores::{csharp, member, places, run, sql, store, text};

/// A C# project file with nothing in it but its framework.
const CSPROJ: &str = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
                      <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";

/// The front end's rule: the values of the `Routes` object are request paths, and so is the first
/// argument of a call of `get`, a GET (yak-graph spec RULE-3).
fn web_rules() -> Value {
    json!([{
        "pack": "generic",
        "kind": "httpCall",
        "exports": [{ "name": "Routes" }],
        "calls": [{ "name": "get", "method": "GET", "argument": 0 }]
    }])
}

/// The API's rules: its routes, under a group type's prefix, a group call's or a controller's; its
/// mediator; and its procedures, run by name (yak-graph spec RULE-2, RULE-4, RULE-5).
fn api_rules() -> Value {
    json!([
        {
            "pack": "generic",
            "kind": "httpRoute",
            "calls": [{ "name": "MapGet", "method": "GET", "argument": 0 }],
            "attributes": [{ "name": "HttpGet", "method": "GET", "argument": 0 }],
            "groupTypes": [{ "implements": "IEndpointGroup", "member": "Prefix", "joins": "namespace" }],
            "groupAttributes": [{ "name": "Route", "argument": 0 }],
            "groupCalls": [{ "name": "MapGroup", "argument": 0 }]
        },
        {
            "pack": "generic",
            "kind": "dispatch",
            "handler": "IRequestHandler`2",
            "message": 0,
            "sends": ["Send"],
            "handles": ["Handle"]
        },
        { "pack": "generic", "kind": "procedure", "calls": [{ "name": "Run", "argument": 0 }] }
    ])
}

/// The three projects of the motivating shape: a front end, an API and a database.
struct Proof {
    /// `acme/web`: route constants as members of an exported object, used by two files, and calls that
    /// pass a path.
    web: Project,
    /// `acme/api`: endpoints under a group type's prefix, joined by namespace, that send a query through a
    /// mediator to a handler, whose repository runs a stored procedure by name.
    api: Project,
    /// `acme/db`: the procedure, which reads a table.
    db: Project,
}

impl Proof {
    /// The three projects, in the test's folders whose names begin with the name given.
    fn new(name: &str) -> Self {
        let proof = Self {
            web: Project::new(&format!("{name}-web")),
            api: Project::new(&format!("{name}-api")),
            db: Project::new(&format!("{name}-db")),
        };

        proof.write_web();
        proof.write_api();
        proof.write_db();

        proof
    }

    /// The front end's files.
    fn write_web(&self) {
        self.web
            .write(
                "package.json",
                "{\n  \"name\": \"@acme/web\",\n  \"private\": true\n}\n",
            )
            .write(
                "src/routes.ts",
                "export const Routes = {\n  items: {\n    byId: '/api/items/{0}',\n  },\n  stock: {\n    \
                 list: '/api/stock',\n  },\n};\n",
            )
            .write(
                "src/item-page.ts",
                "import { Routes } from './routes';\n\nexport function itemPage(id: number) {\n  return \
                 fetch(Routes.items.byId.replace('{0}', String(id)));\n}\n",
            )
            .write(
                "src/item-list.ts",
                "import { Routes } from './routes';\n\nexport const itemLink = (id: number) => \
                 Routes.items.byId.replace('{0}', String(id));\n",
            )
            .write(
                "src/http.ts",
                "export const http = {\n  get: (url: string) => fetch(url),\n};\n",
            )
            .write(
                "src/orders.ts",
                "import { http } from './http';\n\nexport const order = (id: number) => \
                 http.get(`/api/orders/${id}`);\n\nexport const search = (path: string) => http.get(path);\n",
            )
            .commit();
    }

    /// The API's files.
    fn write_api(&self) {
        self.api
            .write("Api.csproj", CSPROJ)
            .write(
                "Db.cs",
                "namespace Acme.Api;\n\npublic record Item(int Id, string Name);\n\npublic static class Db\n{\n    \
                 public static Item Run(string name, int id) => new(id, name);\n}\n",
            )
            .write(
                "Items/ItemsGroup.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemsGroup : IEndpointGroup\n{\n    public string \
                 Prefix => \"/api/items\";\n}\n",
            )
            .write(
                "Items/GetItemEndpoint.cs",
                "namespace Acme.Api.Items;\n\npublic class GetItemEndpoint\n{\n    public void \
                 Map(IEndpointRouteBuilder app)\n    {\n        app.MapGet(\"{id:int}\", (int id, IMediator \
                 mediator) => mediator.Send(new GetItemQuery(id)));\n    }\n}\n",
            )
            .write(
                "Items/GetItemQuery.cs",
                "namespace Acme.Api.Items;\n\npublic record GetItemQuery(int Id) : IRequest<Item>;\n",
            )
            .write(
                "Items/GetItemHandler.cs",
                "namespace Acme.Api.Items;\n\npublic class GetItemHandler : IRequestHandler<GetItemQuery, \
                 Item>\n{\n    private readonly IItemRepository items;\n\n    public \
                 GetItemHandler(IItemRepository items) => this.items = items;\n\n    public Item \
                 Handle(GetItemQuery query) => items.Get(query.Id);\n}\n",
            )
            .write(
                "Items/IItemRepository.cs",
                "namespace Acme.Api.Items;\n\npublic interface IItemRepository\n{\n    Item Get(int id);\n}\n",
            )
            .write(
                "Items/ItemRepository.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemRepository : IItemRepository\n{\n    public Item \
                 Get(int id) => Db.Run(\"dbo.GetItem\", id);\n}\n",
            )
            .write(
                "Items/ItemLookup.cs",
                "namespace Acme.Api.Items;\n\npublic class ItemLookup\n{\n    public Item Find(string \
                 procedure, int id) => Db.Run(procedure, id);\n}\n",
            )
            .write(
                "Orders/OrderEndpoints.cs",
                "using Acme.Api.Items;\n\nnamespace Acme.Api.Orders;\n\npublic class OrderEndpoints\n{\n    \
                 public void Map(IEndpointRouteBuilder app)\n    {\n        \
                 app.MapGroup(\"/api/orders\").MapGet(\"{id}\", (int id, IMediator mediator) => \
                 mediator.Send(new GetItemQuery(id)));\n    }\n}\n",
            )
            .write(
                "Stock/StockController.cs",
                "namespace Acme.Api.Stock;\n\n[Route(\"api/stock\")]\npublic class StockController\n{\n    \
                 [HttpGet]\n    public string[] List() => [];\n}\n",
            )
            .commit();
    }

    /// The database's files.
    fn write_db(&self) {
        self.db
            .write(
                "Tables/Items.sql",
                "CREATE TABLE dbo.Items\n(\n    Id INT NOT NULL PRIMARY KEY,\n    Name NVARCHAR(100) NOT \
                 NULL\n);\n",
            )
            .write(
                "Procedures/GetItem.sql",
                "CREATE PROCEDURE dbo.GetItem\n    @Id INT\nAS\nBEGIN\n    SELECT Id, Name FROM dbo.Items WHERE \
                 Id = @Id;\nEND\n",
            )
            .commit();
    }

    /// The three projects as a store's hand-off file lists them, each with its rules.
    fn members(&self) -> Vec<Value> {
        vec![
            member("acme/web", &self.web, &web_rules()),
            member("acme/api", &self.api, &api_rules()),
            member("acme/db", &self.db, &json!([])),
        ]
    }

    /// The store's hand-off file, with the three projects and the projects given, read by the C# reader
    /// given and the SQL reader.
    fn hand_off(&self, more: &[Value], csharp: Value) -> String {
        let mut projects = self.members();

        projects.extend_from_slice(more);
        store(&self.web.home, &projects, &[csharp, sql()])
    }

    /// The answer `impact` gives as JSON about the place given.
    fn impact(&self, hand_off: &str, project: &str, path: &str) -> Value {
        printed(&run(
            &self.web,
            "impact",
            hand_off,
            &["--project", project, "--path", path, "--json"],
        ))
    }

    /// The answer `links` gives.
    fn links(&self, hand_off: &str) -> Value {
        printed(&run(&self.web, "links", hand_off, &[]))
    }
}

/// The affected place of an answer at the file given, of the project given.
fn affected_at<'a>(answer: &'a Value, project: &str, file: &str) -> &'a Value {
    answer["affected"]
        .as_array()
        .expect("a list of affected places")
        .iter()
        .find(|affected| affected["place"]["project"] == project && affected["place"]["file"] == file)
        .unwrap_or_else(|| panic!("{project} {file} is affected: {answer}"))
}

/// Each step of an affected place's chain, as the symbol it reached, or its file where it names none,
/// and how.
fn steps(affected: &Value) -> Vec<(String, Value)> {
    affected["chain"]
        .as_array()
        .expect("a chain")
        .iter()
        .map(|step| {
            let place = &step["place"];
            let name = place["symbol"].as_str().or(place["file"].as_str()).expect("a name");

            (name.to_owned(), step["how"].clone())
        })
        .collect()
}

/// How a step crossed a link of the kind given, exactly.
fn exact(kind: &str) -> Value {
    json!({ "kind": "link", "link": { "kind": kind }, "state": { "state": "exact" } })
}

/// The places of an answer that may be affected, each as its project, file and symbol.
fn possible(answer: &Value) -> Vec<(String, String, Value)> {
    places(&Value::Array(
        answer["possible"]
            .as_array()
            .expect("a list of places that may be affected")
            .iter()
            .map(|possible| possible["end"].clone())
            .collect(),
    ))
}

/// The project of an answer of the id given.
fn project_of<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["projects"]
        .as_array()
        .expect("a list of projects")
        .iter()
        .find(|project| project["id"] == id)
        .unwrap_or_else(|| panic!("{id} is named: {answer}"))
}

/// The links of a `links` answer, each as where it is from, where it goes, its kind and its state.
fn links_of(answer: &Value) -> Vec<(String, String, String, String)> {
    let name = |place: &Value| {
        format!(
            "{} {}",
            place["project"].as_str().expect("a project"),
            place["symbol"].as_str().or(place["file"].as_str()).expect("a name")
        )
    };

    answer["links"]
        .as_array()
        .expect("a list of links")
        .iter()
        .map(|link| {
            (
                name(&link["from"]),
                name(&link["to"]),
                link["kind"]["kind"].as_str().expect("a kind").to_owned(),
                link["state"]["state"].as_str().expect("a state").to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_procedures_impact_reaches_the_front_ends_two_files_through_the_chain_every_link_exact() {
    let proof = Proof::new("proof-chain");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");
    let through = json!({ "kind": "through", "member": "Acme.Api.Items.IItemRepository.Get", "ambiguous": false });
    let chain = |last: &str| {
        vec![
            ("dbo.GetItem".to_owned(), json!({ "kind": "changed" })),
            ("Acme.Api.Items.ItemRepository.Get".to_owned(), exact("procedure")),
            ("Acme.Api.Items.GetItemHandler.Handle".to_owned(), through.clone()),
            ("Acme.Api.Items.GetItemEndpoint.Map".to_owned(), exact("dispatch")),
            ("src/routes.ts.Routes".to_owned(), exact("http")),
            (last.to_owned(), json!({ "kind": "reference" })),
        ]
    };

    // The procedure's runner, its handler through the repository's interface, the endpoint that sends
    // the handler's query, the front end's route constant, and the two files that use it (TEST-1).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-page.ts")),
        chain("src/item-page.ts.itemPage")
    );
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/item-list.ts")),
        chain("src/item-list.ts.itemLink")
    );

    // No step of any chain crosses a link that is not exact.
    for affected in answer["affected"].as_array().expect("a list") {
        for (_, how) in steps(affected) {
            assert!(how["kind"] != "link" || how["state"]["state"] == "exact", "{affected}");
        }
    }
}

#[test]
fn a_second_api_declaring_the_same_route_makes_the_front_ends_call_ambiguous() {
    let proof = Proof::new("proof-ambiguous");
    let admin = Project::new("proof-ambiguous-admin");

    admin
        .write("Admin.csproj", CSPROJ)
        .write(
            "ItemEndpoints.cs",
            "namespace Acme.Admin;\n\npublic class ItemEndpoints\n{\n    public void Map(IEndpointRouteBuilder \
             app) => app.MapGet(\"/api/items/{id}\", (int id) => id);\n}\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/admin", &admin, &api_rules())], csharp());
    let routes: Vec<_> = links_of(&proof.links(&hand_off))
        .into_iter()
        .filter(|(from, _, kind, _)| from == "acme/web src/routes.ts.Routes" && kind == "http")
        .collect();
    let ambiguous = |to: &str| {
        (
            "acme/web src/routes.ts.Routes".to_owned(),
            to.to_owned(),
            "http".to_owned(),
            "ambiguous".to_owned(),
        )
    };

    // Both APIs are listed; the stock route the other value names is in one API, so it stays exact (LINK-5).
    assert_eq!(
        routes,
        [
            ambiguous("acme/admin Acme.Admin.ItemEndpoints.Map"),
            ambiguous("acme/api Acme.Api.Items.GetItemEndpoint.Map"),
            (
                "acme/web src/routes.ts.Routes".to_owned(),
                "acme/api Acme.Api.Stock.StockController.List".to_owned(),
                "http".to_owned(),
                "exact".to_owned(),
            ),
        ]
    );
}

#[test]
fn a_procedure_run_by_a_name_from_a_variable_may_be_affected() {
    let proof = Proof::new("proof-variable");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The lookup runs whatever procedure it is given, so a person checks it by hand (IMP-4).
    assert!(
        possible(&answer).contains(&(
            "acme/api".to_owned(),
            "Items/ItemLookup.cs".to_owned(),
            json!("Acme.Api.Items.ItemLookup.Find")
        )),
        "{answer}"
    );
}

#[test]
fn a_group_calls_prefix_matches_a_call_argument_and_a_call_it_cannot_read_may_be_affected() {
    let proof = Proof::new("proof-group");
    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The order's path is a call's argument, matched with the group call's prefix (RULE-2, FACT-2, RULE-3).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/orders.ts"))
            .into_iter()
            .skip(3)
            .collect::<Vec<_>>(),
        [
            ("Acme.Api.Orders.OrderEndpoints.Map".to_owned(), exact("dispatch")),
            ("src/orders.ts.order".to_owned(), exact("http")),
        ]
    );

    // The search's path is whatever it is given: a call that may be affected (IMP-4).
    assert!(
        possible(&answer).contains(&(
            "acme/web".to_owned(),
            "src/orders.ts".to_owned(),
            json!("src/orders.ts.search")
        )),
        "{answer}"
    );
}

#[test]
fn an_empty_route_attribute_under_a_controllers_prefix_maps_the_prefix_alone() {
    let proof = Proof::new("proof-attribute");
    let hand_off = proof.hand_off(&[], csharp());

    // `[HttpGet]` under `[Route("api/stock")]` is `GET api/stock`, which the front end's constant matches
    // (RULE-8).
    assert!(links_of(&proof.links(&hand_off)).contains(&(
        "acme/web src/routes.ts.Routes".to_owned(),
        "acme/api Acme.Api.Stock.StockController.List".to_owned(),
        "http".to_owned(),
        "exact".to_owned(),
    )));
}

#[test]
fn a_front_end_that_uses_a_package_another_project_publishes_is_reached_through_the_package_link() {
    let proof = Proof::new("proof-package");
    let ui = Project::new("proof-package-ui");

    ui.write(
        "package.json",
        "{\n  \"name\": \"@acme/ui\",\n  \"version\": \"1.2.3\",\n  \"exports\": {\n    \".\": \
         \"./src/index.ts\",\n    \"./button\": \"./src/button.ts\"\n  }\n}\n",
    )
    .write("src/index.ts", "export const Card = 'card';\n")
    .write("src/button.ts", "export const Button = 'button';\n")
    .commit();
    proof
        .web
        .write(
            "package.json",
            "{\n  \"name\": \"@acme/web\",\n  \"private\": true,\n  \"dependencies\": {\n    \"@acme/ui\": \
             \"^1.2.0\"\n  }\n}\n",
        )
        .write(
            "src/toolbar.ts",
            "import { Button } from '@acme/ui/button';\nimport { Card } from '@acme/ui';\n\nexport const \
             toolbar = () => Button;\nexport const panel = () => Card;\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/ui", &ui, &json!([]))], csharp());
    let answer = proof.impact(&hand_off, "acme/ui", "src/button.ts");
    let package = json!({
        "kind": "link",
        "link": { "kind": "package", "range": "^1.2.0", "version": "1.2.3" },
        "state": { "state": "exact" }
    });

    // The import of the button's entry point lands on the button's file, not on the package as a whole,
    // so the panel, which imports the index, is not reached (LINK-4).
    assert_eq!(
        steps(affected_at(&answer, "acme/web", "src/toolbar.ts")),
        [
            ("src/button.ts.Button".to_owned(), json!({ "kind": "changed" })),
            ("src/toolbar.ts.toolbar".to_owned(), package),
        ]
    );
    assert_eq!(
        places(&answer["affected"])
            .into_iter()
            .filter(|(project, ..)| project == "acme/web")
            .map(|(_, file, _)| file)
            .collect::<Vec<_>>(),
        ["package.json", "src/toolbar.ts"],
        "{answer}"
    );
}

#[test]
fn a_reader_that_cannot_read_the_api_skips_it_and_the_front_ends_call_into_it_is_unknown() {
    let proof = Proof::new("proof-skipped");
    let entry = |change: Value| {
        let mut entry = csharp();

        entry
            .as_object_mut()
            .expect("an entry")
            .extend(change.as_object().expect("a change").clone());
        entry
    };
    let unavailable = {
        let mut entry = entry(json!({
            "unavailable": { "reason": "the C# reader is not installed", "fix": "run `yak tools install csharp`" }
        }));

        entry.as_object_mut().expect("an entry").remove("command");
        entry
    };
    // A reader whose command is not found, one that exits before its `hello`, and one the hand-off file
    // says is not installed (SKIP-1 to SKIP-3). The readers this repository builds name a file they cannot
    // read as not parsed rather than answer `failed`, so a reader played in the analyzer's own tests
    // answers it.
    let cases = [
        (
            entry(json!({ "command": ["yak-proof-no-such-reader"] })),
            "yak-proof-no-such-reader",
        ),
        (
            entry(json!({ "command": ["git", "yak-proof-no-such-command"] })),
            "exited",
        ),
        (
            unavailable,
            "the C# reader is not installed; run `yak tools install csharp`",
        ),
    ];

    for (index, (reader, said)) in cases.into_iter().enumerate() {
        let hand_off = proof.hand_off(&[], reader);
        let answer = proof.impact(&hand_off, "acme/web", "src/routes.ts");
        let skips = &project_of(&answer, "acme/api")["skips"];

        // Each is named with its reader, its reason and its fix.
        assert_eq!(skips.as_array().map(Vec::len), Some(1), "{index}: {skips}");
        assert_eq!(skips[0]["reader"], "csharp", "{index}: {skips}");
        assert!(
            skips[0]["line"].as_str().is_some_and(|line| line.contains(said)),
            "{index}: {skips}"
        );

        // The front end's route constant matches nothing it can see, and the API could hold its match
        // (LINK-6).
        let links = proof.links(&hand_off);
        let unknown: Vec<_> = links["unmatched"]
            .as_array()
            .expect("a list of unmatched ends")
            .iter()
            .filter(|unmatched| unmatched["end"]["place"]["symbol"] == "src/routes.ts.Routes")
            .map(|unmatched| unmatched["unknown"].clone())
            .collect();

        assert_eq!(unknown, [json!(["acme/api"]), json!(["acme/api"])], "{index}: {links}");
    }
}

#[test]
fn a_csharp_file_and_a_sql_file_that_do_not_parse_are_named_and_the_rest_is_read() {
    let proof = Proof::new("proof-unparsed");

    proof.api.write("Items/Broken.cs", "public class {\n").commit();
    proof.db.write("Procedures/Broken.sql", "CREATE PROCEDURE (\n").commit();

    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");
    // Each is named with its reader's reason (FACT-5), and the chain still reaches the front end.
    assert_eq!(
        project_of(&answer, "acme/api")["unparsed"],
        json!([{ "path": "Items/Broken.cs", "reason": "line 1: Identifier expected" }])
    );
    assert_eq!(
        project_of(&answer, "acme/db")["unparsed"],
        json!([{ "path": "Procedures/Broken.sql", "reason": "line 1: Incorrect syntax near '('." }])
    );
    affected_at(&answer, "acme/web", "src/item-page.ts");
}

#[test]
fn a_project_read_from_a_worktree_answers_with_the_worktrees_code() {
    let proof = Proof::new("proof-worktree");
    let worktree = proof.api.home.join("worktree");

    proof
        .api
        .git(&["worktree", "add", "--quiet", "-b", "audit", &text(&worktree)]);
    std::fs::write(
        worktree.join("Items/ItemAudit.cs"),
        "namespace Acme.Api.Items;\n\npublic class ItemAudit\n{\n    public Item Check(int id) => \
         Db.Run(\"dbo.GetItem\", id);\n}\n",
    )
    .expect("the file can be written");

    let mut projects = proof.members();

    projects[1]["root"] = json!(text(&worktree));

    let hand_off = store(&proof.web.home, &projects, &[csharp(), sql()]);
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // The worktree stands in for the API's checkout: its folder is named, with its change (SCOPE-3).
    assert_eq!(
        project_of(&answer, "acme/api")["folder"],
        json!(text(&worktree)),
        "{answer}"
    );
    affected_at(&answer, "acme/api", "Items/ItemAudit.cs");
}

#[test]
fn an_answer_is_cut_at_its_limit() {
    let proof = Proof::new("proof-cut");
    let mut many = String::from("import { Routes } from './routes';\n\n");

    for index in 0..510 {
        let _ = writeln!(many, "export const page{index} = () => Routes.items.byId;");
    }

    proof.web.write("src/many.ts", &many).commit();

    let hand_off = proof.hand_off(&[], csharp());
    let answer = proof.impact(&hand_off, "acme/db", "Procedures/GetItem.sql");

    // 500 places, the affected ones first, and how many of each were left out: the 519 affected places
    // fill it, so the two that may be affected are left out (IMP-6).
    assert_eq!(answer["cut"], json!({ "affected": 19, "possible": 2 }));
    assert_eq!(answer["affected"].as_array().map(Vec::len), Some(500));
    assert_eq!(answer["possible"], json!([]));
}

#[test]
fn rules_apply_only_to_the_projects_whose_packs_state_them() {
    let proof = Proof::new("proof-packs");
    let jobs = Project::new("proof-packs-jobs");

    jobs.write("Jobs.csproj", CSPROJ)
        .write(
            "Nightly.cs",
            "namespace Acme.Jobs;\n\npublic class Nightly\n{\n    public object Go() => Db.Run(\"dbo.GetItem\", \
             1);\n}\n",
        )
        .commit();

    let hand_off = proof.hand_off(&[member("acme/jobs", &jobs, &json!([]))], csharp());

    // The jobs project's packs state no procedure rule, so its run of the procedure makes no link (RULE-7).
    assert_eq!(
        links_of(&proof.links(&hand_off))
            .into_iter()
            .filter(|(_, _, kind, _)| kind == "procedure")
            .map(|(from, ..)| from)
            .collect::<Vec<_>>(),
        ["acme/api Acme.Api.Items.ItemRepository.Get"]
    );
}

#[test]
fn a_wrong_rule_and_a_stores_hand_off_file_given_to_audit_are_refused() {
    let proof = Proof::new("proof-refused");
    let mut projects = proof.members();

    projects[1]["rules"][1]["handles"] = json!([]);

    let wrong = store(&proof.web.home, &projects, &[csharp(), sql()]);
    let refused = run(
        &proof.web,
        "impact",
        &wrong,
        &["--project", "acme/db", "--path", "Procedures/GetItem.sql"],
    );

    let error = String::from_utf8_lossy(&refused.stderr);

    // The rule's pack and position are named (HO-3).
    assert_eq!(refused.status.code(), Some(1));
    assert!(
        error.starts_with(
            "yak-analyzer: cannot use the rule `rules[1]` that the pack `generic` states for the project `acme/api` in "
        ),
        "{error}"
    );
    assert!(
        error.ends_with(": `handles` must be a list of at least one method name; change it in the pack\n"),
        "{error}"
    );

    // A store's file is not a checkout's (HO-4).
    let hand_off = proof.hand_off(&[], csharp());
    let audit = proof.web.start("audit", |binary| {
        binary.args(["--hand-off", &hand_off]);
    });

    let error = String::from_utf8_lossy(&audit.stderr);

    assert_eq!(audit.status.code(), Some(1));
    assert_eq!(
        error,
        format!(
            "yak-analyzer: the hand-off file {hand_off} is format 2, which describes a store, and this command \
             takes format 1, which describes one checkout; pass the hand-off file yak writes for one checkout\n"
        )
    );
}
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --test proof --test store
```

Expected: cargo finds no test target named `proof`: `Cargo.toml` does not list it yet (`autotests` is
off).

- [ ] **Step 3: List the test target**

```toml edit path=Cargo.toml
<<<<<<< find
name = "store"
path = "tests/store.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
=======
name = "store"
path = "tests/store.rs"

[[test]]
name = "proof"
path = "tests/proof.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --test proof --test store
```

Expected: every test passes: the proof's twelve, among them
`the_procedures_impact_reaches_the_front_ends_two_files_through_the_chain_every_link_exact` and
`an_empty_route_attribute_under_a_controllers_prefix_maps_the_prefix_alone`, and the store's, unchanged.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add tests Cargo.toml
git commit -m "test(graph): prove the first slice on made-up projects of the motivating shape"
```

Expected: every gate passes with no warning; the commit is made on `feat/yak-graph-proof`.

# yak-graph 7: the impact and links commands: implementation plan

**Goal:** two commands read a store through its format 2 hand-off file and print what the graph holds:
`impact`, what changing a project's file or symbol affects across the store, as text or as one JSON
document, with what it could not see; and `links`, every link end, link and unmatched end as JSON. Then
the guide and the README say so, and a live check on the motivating repositories proves the chain and
times it.

**Architecture:** `store_reading` reads the hand-off file with plan 1's `store::read`, every project with
plan 5's `run::read` and the readers of plan 6, and each project's commit and changes with git; it gives
the graph its projects (plan 2's `linking::link`) and the answer what each reading could not see.
`impact_command` asks plan 3's `impact::answer` and prints the answer through `text` or `document`;
`links_command` prints the graph through `linking::json`, which both share. `main` dispatches the two
commands, `interface` lists the formats, protocols and rule kinds, and the dead-code marks the earlier
plans left for these commands go. This is plan 7 of 9, its own pull request stacked on plan 6's; plan 8
carries the proof fixtures (TEST-1, TEST-2), LINK-4's narrowing and RULE-8, and plan 9 the readers'
release (VERS-2) and what is owed (OWED-1, OWED-2).

**Spec:** docs/specs/2026-11-30-yak-graph-first-slice-design.md

**Implements:** CMD-1 to CMD-4, IMP-5, SCOPE-1 to SCOPE-3, VERS-1, AMD-1, AMD-2, TEST-5, SPEED-1

## Global constraints

- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]` prints
  the impact answer (IMP-1 to IMP-6) as text, or with `--json` as one JSON document; the JSON document is
  what yak reads and is part of the interface (CMD-1, VERS-1).
- `yak-analyzer links --hand-off <file>` prints every link end, every link with its state, and every end
  that matched nothing, as one JSON document, outside the interface version (CMD-2).
- A command line either command refuses exits 2; a run that cannot go on exits 1 with one line on
  standard error (CMD-3).
- The answer is the same bytes for the same projects, hand-off file, readers and runtimes (CMD-4).
- Every answer states what it could not see: each skipped project with its reason and fix, each file that
  did not parse, each project's count of names not resolved, its folder, commit and whether it had
  changes not committed, the number of call ends that matched nothing of every kind, and the cut. An
  answer with any of these never says or implies that nothing else is affected (IMP-5).
- The analyzer reads the projects the hand-off file lists, from the roots it gives, and no other folder
  (SCOPE-1 to SCOPE-3).
- The interface version stays 1; `interface` lists the hand-off formats it reads, 1 and 2, the reader
  protocol versions it speaks, and the rule kinds it knows. CONTRIBUTING.md's "The commands" gains
  `impact` and `links`, and a paragraph for what this adds to interface version 1 (VERS-1).
- README.md says the analyzer reads TypeScript and JavaScript itself and other languages through reader
  programs; that it may start `git` and the reader programs yak names; that a reader is trusted not to run
  the project's code or use the network, which the readers here are tested for; and that the hand-off file
  is trusted as yak's tool installs are. "Analyze other languages" leaves "What it will not do", and
  CONTRIBUTING.md's "It only reads" gains the same exception, as a rule on readers (AMD-1).
- A Rust test that needs a reader and finds none built fails with one line naming
  `dotnet test --solution readers/Readers.slnx`, and never skips (AMD-2).
- On the motivating repositories, on the owner's Windows machine, the impact question is timed on the
  first run after a restart and on a second run straight after it, split into each reader's start, each
  reader's reading and the matching, and recorded on the work item's record; no bar is set (SPEED-1). The
  check's hand-off file is kept outside every repository, and the answer reaches the front end's route
  constant (TEST-5).

## The decisions this plan makes

1. **Three pull requests remain, not one** (the owner's call, 2026-12-03): this plan; plan 8 with the
   proof fixtures of TEST-1 and TEST-2, LINK-4's narrowing of a package link by the asked range and
   RULE-8, proved with an attribute route of an empty template; and plan 9 with the readers' release
   component and first publish (VERS-2), then filing OWED-1 and OWED-2.
2. **A question the store cannot answer stops the run, exit 1,** with plan 3's one line (a project, path
   or symbol the store does not hold), as `audit` stops on a base it cannot read. The command line itself
   was right, so it is not a refusal.
3. **`impact`'s options** come in any order, each at most once; `--hand-off`, `--project` and `--path`
   are needed, and a line without one of them is refused with a line that names the three. `links` takes
   only `--hand-off <file>`.
4. **`interface`** prints `handOffFormats` `[1, 2]`, `readerProtocols` `[1]` and `ruleKinds`, the four
   kinds `hand_off::rules::KINDS` already holds, beside the existing keys.
5. **The text answer:** a heading line naming the question and the store; then "Changed", "Affected" and
   "May be affected, to check by hand", each with its count and its places grouped by project, then file,
   each place its line and symbol ("the whole file" for a file with no line, "outside every symbol" for a
   line in none); each affected place's chain a step a line, numbered, with how it was reached, and first
   "only an ambiguous link reaches it" when that is so; each place that may be affected says what kind of
   call it is and the projects not read whole that could hold its match. Then "Read", each project's
   folder, "at <commit>" or "no commit yet" or "git could not tell its commit", ", with changes not
   committed", and a line for each skip, unparsed file, note and the count of names not resolved; then the
   count of call ends that matched nothing of each kind, and the cut. With nothing affected it says
   "Nothing else depends on it." only when nothing was missed (`Report::short`); otherwise "Nothing else
   was found to depend on it in what was read; what was not seen is below."
6. **The JSON answer** holds `store`, `question`, `changed`, `affected` (each `place`, `chain` of `place`
   and `how`, and `ambiguous`), `possible` (each `end` and `unknown`), `cut` (or `null`), `projects` (each
   `id`, `folder`, `commit`, `changed`, `skips` of `reader` and `line`, `unparsed`, `notes`, `unresolved`)
   and `unmatched` (`httpCalls`, `procedureCalls`, `dependencies`). A `how` is a `kind` of `changed`,
   `reference`, `implements`, `through` (with `member` and `ambiguous`), `link` (with `link` and `state`)
   or `published`. `commit` and `changed` are `null` when git could not tell. `serde_json`'s objects sort
   their keys, and every list is in the answer's order, so the same answer prints the same bytes (CMD-4).
7. **`links` and `impact` share `linking::json`:** a place is `project`, `file`, `symbol`, `line`; an end
   adds its `kind` (`route`, `call`, `procedureCall`, `procedure`, `dependency`, `publication`) and what
   that kind has; a path is its segments joined by `/`, each parameter `{}`; a procedure's name is
   `schema.name` as compared; an HTTP method that is any method is `null`.
8. **A name not resolved** is a reference with neither a full name nor a package. **A call end that
   matched nothing** is one made at run time (no path, no name), or one of the graph's `unmatched` list,
   counted by kind.
9. **A project's commit and changes** come from git in its root: `rev-parse --verify --quiet HEAD` and
   `status --porcelain -z --untracked-files=all`. When git cannot tell, the answer says so and goes on; a
   project git cannot list is already skipped whole by plan 5.
10. **SPEED-1's times come from the timing line** the analyzer already writes for `graph` when
    `YAK_ANALYZER_TIMINGS` is `1`: `impact` writes one line on standard error,
    `{"timings":{"store":{"read","readers":[{"reader","starting","reading"}],"link","answer"},"print","total"}}`,
    in whole microseconds. `run::read` returns each reader's time beside the reads: an external reader's
    starting is its start and `hello`, its reading the rest of its `read` calls; the built-in reader's
    starting is 0. `links` writes no timing line.
11. **The dead-code marks go:** the four in `main.rs` and the two in `hand_off.rs`, and the one on
    `git::usable`, are no longer needed. The one session state only a test makes, a reader started and not
    yet greeted, becomes `#[cfg(test)]`.
12. **AMD-2's Rust half** is `tests/store.rs`'s `reader`: it finds the built reader under
    `target/readers/bin/<project>/debug/` from `CARGO_MANIFEST_DIR`, and fails with the gate's command when
    it is not there.
13. **The tasks are applied whole,** as in plans 2 to 6: the plan format's test globs match neither
    `src/**/tests.rs`, `tests/store.rs` nor the scripts' tests.

## Review focus

- **A project whose root is a folder inside its repository:** git's commit is the repository's, and a
  change anywhere in the repository marks the project changed. No test roots a project below its
  repository's top.
- **A folder printed on Windows** uses the platform's separators, as the hand-off file gave the root; the
  JSON's `folder` is that text. The store tests compare it with the root they wrote.
- **A reader that fails to start** spends its starting time once, and each later project it is asked to
  read adds the time of being told it ended, which is near nothing. No test checks a failed reader's time.
- **A very large text answer** prints every place up to IMP-6's cut of 500; nothing pages it.
- **The text answer's words** are a person's view, outside the interface; only the JSON document is part
  of it.

### Task 1: The impact and links commands

**Implements:** CMD-1, CMD-2, CMD-3, IMP-5, SCOPE-1, SCOPE-2, SCOPE-3, VERS-1, SPEED-1

**Test:** `cargo test --release --locked --bins --test cli --test hand-off`

**Files:**
- Create: `src/store_reading.rs`, `src/store_reading/tests.rs`, `src/linking/json.rs`,
  `src/linking/json/tests.rs`, `src/impact_command.rs`, `src/impact_command/sample.rs`,
  `src/impact_command/text.rs`, `src/impact_command/text/tests.rs`, `src/impact_command/document.rs`,
  `src/impact_command/document/tests.rs`, `src/links_command.rs`, `src/links_command/tests.rs`
- Modify: `src/cli.rs`, `src/main.rs`, `src/git.rs`, `src/timings.rs`, `src/hand_off.rs`,
  `src/hand_off/rules.rs`, `src/hand_off/store/tests.rs`, `src/linking.rs`, `src/readers/external.rs`,
  `src/readers/external/tests.rs`, `src/readers/run.rs`, `src/readers/run/tests.rs`, `tests/cli.test.rs`,
  `tests/hand-off.test.rs`

**Interfaces:**
- Consumes: plan 1's `hand_off::store::read` and `Store`; plan 2's `linking::{link, Project, Graph, End,
  EndKind, Link, LinkKind, State, Unmatched, Place}`; plan 3's `impact::{answer, Question, Answer,
  Affected, Step, How, Possible, Cut}`; plan 5's `readers::run::{read, Read, Skip}` and
  `readers::protocol::VERSION`; plan 6's readers, through their entries.
- Produces: `cli::Command::{Impact, Links}`; `git::{state, State}`; `readers::run::{Reading, Spent}`;
  `store_reading::{read, StoreReading, Checkout, Seen, Unmatched, unresolved, unmatched}`;
  `linking::json::{place, end, link, link_kind, state, unmatched, path_text, name_text, method_text,
  ecosystem_text}`; `impact_command::{run, Report}`; `links_command::run`; `timings::store_line`; and
  `hand_off::rules::KINDS`, now public.

- [ ] **Step 1: Write the failing tests**

The unit tests of the new modules, the command lines, `interface`'s line and the formats a refusal lists.

```rust path=src/store_reading/tests.rs
//! What a store's reading could not see: names not resolved, call ends that matched nothing, and whether
//! a project's reading missed anything (yak-graph spec IMP-5).

use std::path::PathBuf;

use super::{Checkout, Seen, Unmatched, unmatched, unresolved};
use crate::facts::{Ecosystem, Facts, Note, Reference, Target, Unparsed};
use crate::hand_off::rules::Method;
use crate::linking::sample::{file, place, resolved, unresolved as unresolved_target};
use crate::linking::{End, EndKind, Graph, Unmatched as Missed};
use crate::readers::run::Skip;

/// A use of the symbol given outside every symbol.
fn reference(to: Target) -> Reference {
    Reference {
        within: None,
        to,
        call: None,
        line: 1,
    }
}

/// An end of the kind given in `acme/web`'s `src/app.ts`.
fn end(kind: EndKind) -> End {
    End {
        place: place("acme/web", "src/app.ts", None, 3),
        kind,
    }
}

/// A checkout whose commit git could not tell.
fn checkout() -> Checkout {
    Checkout {
        folder: PathBuf::from("/work/web"),
        state: None,
    }
}

/// What a project's reading saw, with the lists given and no name left unresolved.
fn seen<'a>(checkout: &'a Checkout, skips: &'a [Skip], unparsed: &'a [Unparsed], notes: &'a [Note]) -> Seen<'a> {
    Seen {
        id: "acme/web",
        checkout,
        skips,
        unparsed,
        notes,
        unresolved: 0,
    }
}

#[test]
fn counts_the_uses_resolved_neither_to_a_name_nor_to_a_package() {
    let mut package = unresolved_target("Router", &[]);

    package.package = Some("express".to_owned());

    let mut app = file("src/app.ts");

    app.references = vec![
        reference(resolved("Item", "Acme.Item")),
        reference(package),
        reference(unresolved_target("Missing", &[])),
        reference(unresolved_target("Other", &["Acme"])),
    ];

    let facts = Facts {
        files: vec![app],
        ..Facts::default()
    };

    assert_eq!(unresolved(&facts), 2);
}

#[test]
fn counts_the_calls_made_at_run_time_and_the_ends_that_matched_nothing_by_kind() {
    let graph = Graph {
        ends: vec![
            end(EndKind::Call {
                method: Method::Any,
                path: None,
            }),
            end(EndKind::ProcedureCall { name: None }),
            end(EndKind::Route {
                method: Method::Any,
                path: None,
            }),
        ],
        links: Vec::new(),
        unmatched: vec![
            Missed {
                end: end(EndKind::ProcedureCall { name: None }),
                unknown: Vec::new(),
            },
            Missed {
                end: end(EndKind::Dependency {
                    ecosystem: Ecosystem::Npm,
                    name: "left-pad".to_owned(),
                    range: None,
                }),
                unknown: Vec::new(),
            },
        ],
    };

    assert_eq!(
        unmatched(&graph),
        Unmatched {
            http_calls: 1,
            procedure_calls: 2,
            dependencies: 1,
        }
    );
}

#[test]
fn says_whether_any_call_end_matched_nothing() {
    assert!(!Unmatched::default().any());
    assert!(
        Unmatched {
            dependencies: 1,
            ..Unmatched::default()
        }
        .any()
    );
}

#[test]
fn a_reading_misses_what_it_skipped_did_not_parse_did_not_follow_or_did_not_resolve() {
    let checkout = checkout();
    let skips = [Skip::Whole("git could not list its files".to_owned())];
    let unparsed = [Unparsed {
        path: "src/app.ts".to_owned(),
        reason: "it does not parse".to_owned(),
    }];
    let notes = [Note {
        path: "Api.csproj".to_owned(),
        text: "a condition".to_owned(),
    }];

    assert!(!seen(&checkout, &[], &[], &[]).missed());
    assert!(seen(&checkout, &skips, &[], &[]).missed());
    assert!(seen(&checkout, &[], &unparsed, &[]).missed());
    assert!(seen(&checkout, &[], &[], &notes).missed());
    assert!(
        Seen {
            unresolved: 1,
            ..seen(&checkout, &[], &[], &[])
        }
        .missed()
    );
}
```

```rust path=src/linking/json/tests.rs
//! The graph's places, ends and links as JSON, and the text of a path and of a procedure's name
//! (yak-graph spec CMD-1, CMD-2, CMD-4).

use serde_json::json;

use super::{end, link, method_text, name_text, path_text, place, unmatched};
use crate::facts::Ecosystem;
use crate::hand_off::rules::Method;
use crate::linking::paths::{Path, Segment};
use crate::linking::procedures::ObjectName;
use crate::linking::sample::place as at;
use crate::linking::{End, EndKind, Link, LinkKind, State, Unmatched};

/// The path `api/items/{}`.
fn items() -> Path {
    Path(vec![
        Segment::Constant("api".to_owned()),
        Segment::Constant("items".to_owned()),
        Segment::Parameter,
    ])
}

/// The procedure `dbo.getitem`.
fn get_item() -> ObjectName {
    ObjectName {
        schema: "dbo".to_owned(),
        name: "getitem".to_owned(),
    }
}

#[test]
fn writes_a_path_with_each_parameter_as_braces() {
    assert_eq!(path_text(&items()), "api/items/{}");
    assert_eq!(name_text(&get_item()), "dbo.getitem");
    assert_eq!(method_text(&Method::Any), None);
    assert_eq!(method_text(&Method::Named("GET".to_owned())), Some("GET"));
}

#[test]
fn writes_a_place_with_its_symbol_or_null() {
    assert_eq!(
        place(&at("acme/api", "Items.cs", None, 0)),
        json!({ "project": "acme/api", "file": "Items.cs", "symbol": null, "line": 0 })
    );
}

#[test]
fn writes_each_kind_of_end() {
    let route = End {
        place: at("acme/api", "Items.cs", Some("Acme.Items.Get"), 12),
        kind: EndKind::Route {
            method: Method::Named("GET".to_owned()),
            path: Some(items()),
        },
    };
    let call = End {
        place: at("acme/web", "src/app.ts", None, 3),
        kind: EndKind::Call {
            method: Method::Any,
            path: None,
        },
    };
    let procedure = End {
        place: at("acme/db", "GetItem.sql", Some("dbo.GetItem"), 1),
        kind: EndKind::ProcedureCall { name: Some(get_item()) },
    };
    let dependency = End {
        place: at("acme/web", "package.json", None, 0),
        kind: EndKind::Dependency {
            ecosystem: Ecosystem::NuGet,
            name: "Acme.Client".to_owned(),
            range: Some("1.2.0".to_owned()),
        },
    };

    assert_eq!(end(&route)["kind"], "route");
    assert_eq!(end(&route)["method"], "GET");
    assert_eq!(end(&route)["path"], "api/items/{}");
    assert_eq!(end(&call)["method"], json!(null));
    assert_eq!(end(&call)["path"], json!(null));
    assert_eq!(end(&procedure)["kind"], "procedureCall");
    assert_eq!(end(&procedure)["name"], "dbo.getitem");
    assert_eq!(end(&dependency)["ecosystem"], "nuget");
    assert_eq!(end(&dependency)["range"], "1.2.0");
}

#[test]
fn writes_a_link_with_its_kind_and_state() {
    let other = at("acme/api", "Other.cs", Some("Acme.Other.Get"), 4);
    let written = link(&Link {
        from: at("acme/web", "src/app.ts", None, 3),
        to: at("acme/api", "Items.cs", Some("Acme.Items.Get"), 12),
        kind: LinkKind::Package {
            range: Some("^1.0.0".to_owned()),
            version: None,
        },
        state: State::Ambiguous {
            others: vec![other.clone()],
        },
    });

    assert_eq!(
        written["kind"],
        json!({ "kind": "package", "range": "^1.0.0", "version": null })
    );
    assert_eq!(
        written["state"],
        json!({ "state": "ambiguous", "others": [place(&other)] })
    );
}

#[test]
fn writes_an_end_that_matched_nothing_with_the_projects_not_read_whole() {
    let written = unmatched(&Unmatched {
        end: End {
            place: at("acme/web", "src/app.ts", None, 3),
            kind: EndKind::ProcedureCall { name: None },
        },
        unknown: vec!["acme/db".to_owned()],
    });

    assert_eq!(written["unknown"], json!(["acme/db"]));
    assert_eq!(written["end"]["name"], json!(null));
}
```

```rust path=src/impact_command/sample.rs
//! An answer and what its reading saw, written in the tests in few words.

use std::path::PathBuf;

use super::Report;
use crate::git;
use crate::hand_off::rules::Method;
use crate::impact::{Affected, Answer, Cut, How, Possible, Question, Step};
use crate::linking::sample::place;
use crate::linking::{End, EndKind, LinkKind, State};
use crate::store_reading::{Checkout, Seen, Unmatched};

/// The question: what changing the procedure `dbo.GetItem` in `acme/db`'s `GetItem.sql` affects.
pub const QUESTION: Question<'static> = Question {
    project: "acme/db",
    path: "GetItem.sql",
    symbol: Some("dbo.GetItem"),
};

/// An answer to `QUESTION`: the procedure changes, the method that calls it in `acme/api` is affected
/// through a procedure link, and an HTTP call made at run time in `acme/web` may be, when `affected` is
/// set; with it not set, nothing is affected. The answer was cut when `cut` is set.
pub fn answer(affected: bool, cut: bool) -> Answer {
    let changed = place("acme/db", "GetItem.sql", Some("dbo.GetItem"), 1);
    let caller = place("acme/api", "Items.cs", Some("Acme.Items.Get"), 12);

    Answer {
        changed: vec![changed.clone()],
        affected: if affected {
            vec![Affected {
                place: caller.clone(),
                chain: vec![
                    Step {
                        place: changed,
                        how: How::Changed,
                    },
                    Step {
                        place: caller,
                        how: How::Link {
                            kind: LinkKind::Procedure,
                            state: State::Exact,
                        },
                    },
                ],
                ambiguous: false,
            }]
        } else {
            Vec::new()
        },
        possible: if affected {
            vec![Possible {
                end: End {
                    place: place("acme/web", "src/app.ts", None, 3),
                    kind: EndKind::Call {
                        method: Method::Any,
                        path: None,
                    },
                },
                unknown: vec!["acme/api".to_owned()],
            }]
        } else {
            Vec::new()
        },
        cut: cut.then_some(Cut {
            affected: 2,
            possible: 0,
        }),
    }
}

/// `acme/api`'s checkout at `/work/api`, at the commit given, with changes not committed or none.
pub fn checkout(commit: Option<&str>, changed: bool) -> Checkout {
    Checkout {
        folder: PathBuf::from("/work/api"),
        state: Some(git::State {
            commit: commit.map(str::to_owned),
            changed,
        }),
    }
}

/// What `acme/api`'s reading saw of its checkout: nothing missed.
pub fn seen(checkout: &Checkout) -> Seen<'_> {
    Seen {
        id: "acme/api",
        checkout,
        skips: &[],
        unparsed: &[],
        notes: &[],
        unresolved: 0,
    }
}

/// The report of the store `acme` that prints an answer to `QUESTION`.
pub fn report<'a>(answer: &'a Answer, seen: Vec<Seen<'a>>, unmatched: Unmatched) -> Report<'a> {
    Report {
        store: "acme",
        question: &QUESTION,
        answer,
        seen,
        unmatched,
    }
}
```

```rust path=src/impact_command/text/tests.rs
//! An answer as text: its places grouped by project and file, each chain a step a line, what was read,
//! and that nothing else depends on a place only when nothing was missed (yak-graph spec CMD-1, IMP-5).

use super::printed;
use crate::facts::Note;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

#[test]
fn prints_the_places_their_chains_what_was_read_and_the_cut() {
    let answer = answer(true, true);
    let checkout = checkout(Some("abc123"), true);
    let skips = [Skip::Part {
        reader: "csharp".to_owned(),
        line: "the .NET 10 runtime is not installed; install it".to_owned(),
    }];
    let notes = [Note {
        path: "Api.csproj".to_owned(),
        text: "a condition".to_owned(),
    }];
    let read = Seen {
        skips: &skips,
        notes: &notes,
        unresolved: 2,
        ..seen(&checkout)
    };
    let unmatched = Unmatched {
        http_calls: 1,
        ..Unmatched::default()
    };

    assert_eq!(
        printed(&report(&answer, vec![read], unmatched)),
        "Impact of acme/db GetItem.sql dbo.GetItem, in the store acme

Changed: 1
  acme/db
    GetItem.sql
      1  dbo.GetItem

Affected: 1
  acme/api
    Items.cs
      12  Acme.Items.Get
        1. acme/db GetItem.sql:1 dbo.GetItem: changed
        2. acme/api Items.cs:12 Acme.Items.Get: a procedure link to the step before, exact

May be affected, to check by hand: 1
  acme/web
    src/app.ts
      3  outside every symbol
        an HTTP call made at run time; its match may be in acme/api, not read whole

Read
  acme/api: /work/api
    at abc123, with changes not committed
    not read, the files of csharp: the .NET 10 runtime is not installed; install it
    not followed: Api.csproj: a condition
    names not resolved: 2

Call ends that matched nothing: 1 HTTP calls, 0 procedure calls, 0 dependencies
The answer is cut: 2 affected places and 0 places that may be affected are left out."
    );
}

#[test]
fn says_nothing_else_depends_on_a_place_when_nothing_was_missed() {
    let answer = answer(false, false);
    let checkout = checkout(None, false);
    let text = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert!(text.contains("Affected: 0\n  Nothing else depends on it.\n"), "{text}");
    assert!(text.contains("  acme/api: /work/api\n    no commit yet\n"), "{text}");
}

#[test]
fn never_says_nothing_else_depends_on_a_place_when_something_was_missed() {
    let answer = answer(false, false);
    let checkout = checkout(Some("abc123"), false);
    let read = Seen {
        unresolved: 1,
        ..seen(&checkout)
    };
    let text = printed(&report(&answer, vec![read], Unmatched::default()));

    assert!(!text.contains("Nothing else depends on it."), "{text}");
    assert!(
        text.contains("  Nothing else was found to depend on it in what was read; what was not seen is below."),
        "{text}"
    );
}

#[test]
fn says_when_git_could_not_tell_a_commit() {
    let answer = answer(false, false);
    let mut checkout = checkout(None, false);

    checkout.state = None;

    let text = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert!(text.contains("    git could not tell its commit\n"), "{text}");
}
```

```rust path=src/impact_command/document/tests.rs
//! An answer as one JSON document, for yak (yak-graph spec CMD-1, IMP-5, VERS-1).

use serde_json::json;

use super::printed;
use crate::impact_command::sample::{answer, checkout, report, seen};
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

#[test]
fn holds_the_question_the_places_and_the_chains() {
    let answer = answer(true, false);
    let checkout = checkout(Some("abc123"), false);
    let document = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert_eq!(document["store"], "acme");
    assert_eq!(
        document["question"],
        json!({ "project": "acme/db", "path": "GetItem.sql", "symbol": "dbo.GetItem" })
    );
    assert_eq!(document["changed"][0]["symbol"], "dbo.GetItem");
    assert_eq!(document["affected"][0]["ambiguous"], false);
    assert_eq!(document["affected"][0]["chain"][0]["how"], json!({ "kind": "changed" }));
    assert_eq!(
        document["affected"][0]["chain"][1]["how"],
        json!({ "kind": "link", "link": { "kind": "procedure" }, "state": { "state": "exact" } })
    );
    assert_eq!(document["possible"][0]["end"]["kind"], "call");
    assert_eq!(document["possible"][0]["unknown"], json!(["acme/api"]));
    assert_eq!(document["cut"], json!(null));
}

#[test]
fn holds_what_each_project_s_reading_could_not_see() {
    let answer = answer(false, true);
    let checkout = checkout(Some("abc123"), true);
    let skips = [Skip::Whole("git could not list its files; install git".to_owned())];
    let read = Seen {
        skips: &skips,
        unresolved: 3,
        ..seen(&checkout)
    };
    let unmatched = Unmatched {
        procedure_calls: 2,
        ..Unmatched::default()
    };
    let document = printed(&report(&answer, vec![read], unmatched));

    assert_eq!(
        document["projects"],
        json!([{
            "id": "acme/api",
            "folder": "/work/api",
            "commit": "abc123",
            "changed": true,
            "skips": [{ "reader": null, "line": "git could not list its files; install git" }],
            "unparsed": [],
            "notes": [],
            "unresolved": 3,
        }])
    );
    assert_eq!(
        document["unmatched"],
        json!({ "httpCalls": 0, "procedureCalls": 2, "dependencies": 0 })
    );
    assert_eq!(document["cut"], json!({ "affected": 2, "possible": 0 }));
}

#[test]
fn holds_null_for_a_commit_git_could_not_tell() {
    let answer = answer(false, false);
    let mut checkout = checkout(None, false);

    checkout.state = None;

    let document = printed(&report(&answer, vec![seen(&checkout)], Unmatched::default()));

    assert_eq!(document["projects"][0]["commit"], json!(null));
    assert_eq!(document["projects"][0]["changed"], json!(null));
}
```

```rust path=src/links_command/tests.rs
//! A store's graph as one document: its name, every end, every link and every end that matched nothing
//! (yak-graph spec CMD-2).

use serde_json::json;

use super::printed;
use crate::linking::sample::place;
use crate::linking::{End, EndKind, Graph, Link, LinkKind, State};

#[test]
fn prints_the_store_its_ends_its_links_and_what_matched_nothing() {
    let from = place("acme/web", "src/app.ts", None, 3);
    let to = place("acme/db", "GetItem.sql", Some("dbo.GetItem"), 1);
    let graph = Graph {
        ends: vec![End {
            place: to.clone(),
            kind: EndKind::ProcedureCall { name: None },
        }],
        links: vec![Link {
            from,
            to,
            kind: LinkKind::Procedure,
            state: State::Exact,
        }],
        unmatched: Vec::new(),
    };
    let document = printed("acme", &graph);

    assert_eq!(document["store"], "acme");
    assert_eq!(document["ends"].as_array().map(Vec::len), Some(1));
    assert_eq!(document["links"][0]["kind"], json!({ "kind": "procedure" }));
    assert_eq!(document["links"][0]["state"], json!({ "state": "exact" }));
    assert_eq!(document["unmatched"], json!([]));
}
```

```rust edit path=src/readers/external/tests.rs
<<<<<<< find
        home: PathBuf::new(),
        limits,
        state: State::Started(session),
    }
}

=======
        home: PathBuf::new(),
        limits,
        state: State::Started(session),
        starting: Duration::ZERO,
    }
}

>>>>>>> replace
```

```rust edit path=src/readers/run/tests.rs
<<<<<<< find
use std::path::PathBuf;
use std::process::Command;

use super::{Read, Skip, read, read_with};
use crate::facts::{Facts, File};
use crate::hand_off::store::{self, Project, Start, Store, Supply};
use crate::readers::{Outcome, Reader, Request};
=======
use std::path::PathBuf;
use std::process::Command;

use super::{BUILT_IN, Read, Reading, Skip, read, read_with};
use crate::facts::{Facts, File};
use crate::hand_off::store::{self, Project, Start, Store, Supply};
use crate::readers::{Outcome, Reader, Request};
>>>>>>> replace
<<<<<<< find
        ..entry("python", &[".py"], &[])
    };
    let store = store(vec![project("acme/web", web.0.clone())], vec![python]);
    let reads = read(&store, &std::env::temp_dir()).expect("git can be started");

    assert_eq!(reads.len(), 1);
    assert_eq!(
        reads[0]
            .facts
=======
        ..entry("python", &[".py"], &[])
    };
    let store = store(vec![project("acme/web", web.0.clone())], vec![python]);
    let Reading { reads, spent } = read(&store, &std::env::temp_dir()).expect("git can be started");

    assert_eq!(reads.len(), 1);
    // The time each reader took, the built-in reader's first (yak-graph spec SPEED-1).
    assert_eq!(
        spent.iter().map(|spent| spent.reader.as_str()).collect::<Vec<_>>(),
        [BUILT_IN, "python"]
    );
    assert_eq!(
        reads[0]
            .facts
>>>>>>> replace
```

```rust edit path=src/hand_off/store/tests.rs
<<<<<<< find
    assert_eq!(
        refused(&newer),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 3, newer than any this analyzer reads (1); update \
             the analyzer's version pinned in the pack"
        )
    );
    assert_eq!(
        refused(&older),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 0, older than any this analyzer reads (1); update yak"
        )
    );
}
=======
    assert_eq!(
        refused(&newer),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 3, newer than any this analyzer reads (1, 2); update \
             the analyzer's version pinned in the pack"
        )
    );
    assert_eq!(
        refused(&older),
        format!(
            "yak-analyzer: the hand-off file {SHOWN} is format 0, older than any this analyzer reads (1, 2); update yak"
        )
    );
}
>>>>>>> replace
```

```rust edit path=tests/cli.test.rs
<<<<<<< find
//! Starts the built binary and checks its commands and how it refuses (spec RUN-1, RUN-2, RUN-3, RUN-7;
//! dead-code spec CMD-1, CMD-3, CMD-5).

use std::fs;
use std::path::Path;
=======
//! Starts the built binary and checks its commands and how it refuses (spec RUN-1, RUN-2, RUN-3, RUN-7;
//! dead-code spec CMD-1, CMD-3, CMD-5; yak-graph spec CMD-1, CMD-2, VERS-1).

use std::fs;
use std::path::Path;
>>>>>>> replace
<<<<<<< find

use serde_json::{Value, json};

/// Runs the built binary with the arguments given, without the timing switch a developer's environment
/// may set (spec TEST-1a).
fn run(args: &[&str]) -> Output {
=======

use serde_json::{Value, json};

/// The end of every refusal: the commands the binary answers, the last of them.
const ACCEPTED: &str = "impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json], and links \
                        --hand-off <file>";

/// Runs the built binary with the arguments given, without the timing switch a developer's environment
/// may set (spec TEST-1a).
fn run(args: &[&str]) -> Output {
>>>>>>> replace
<<<<<<< find
}

#[test]
fn prints_its_interface_version_hand_off_formats_and_keys_as_one_line_of_json() {
    let output = run(&["interface"]);

    assert!(output.status.success());
    // The keys let yak tell a project's key that is newer than the analyzer its pack pins (ignoring
    // spec REFUSE-3).
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"declarationKeys\":[\"entries\",\"data\",\"generated\",\"unreported\",\"internal\",\
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1],\
         \"interfaceVersion\":1}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
}
=======
}

#[test]
fn prints_its_interface_version_hand_off_formats_keys_protocols_and_rule_kinds_as_one_line_of_json() {
    let output = run(&["interface"]);

    assert!(output.status.success());
    // The keys let yak tell a project's key that is newer than the analyzer its pack pins (ignoring
    // spec REFUSE-3); the formats, the reader protocols and the rule kinds let it tell a store's file, a
    // reader or a pack's rule that the analyzer does not take (yak-graph spec VERS-1).
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"declarationKeys\":[\"entries\",\"data\",\"generated\",\"unreported\",\"internal\",\
         \"cyclomaticLimit\",\"cognitiveLimit\",\"duplicationMinimum\",\"duplicationMinimumLines\",\
         \"duplicationCopies\",\"duplicationIgnore\",\"duplicationTestCallees\",\"duplicationAccepted\",\
         \"configEntries\",\"scriptCommands\",\"commandFiles\"],\"handOffFormats\":[1,2],\
         \"interfaceVersion\":1,\"readerProtocols\":[1],\
         \"ruleKinds\":[\"httpRoute\",\"httpCall\",\"dispatch\",\"procedure\"]}\n"
    );
    assert_eq!(output.stderr, [] as [u8; 0]);
}
>>>>>>> replace
<<<<<<< find

#[test]
fn refuses_anything_else_with_one_line_on_standard_error() {
    // `graph` takes no base, and `audit` takes each option once, with its value.
    let cases: [&[&str]; 10] = [
        &["analyze"],
        &["--version", "extra"],
        &["--help"],
=======

#[test]
fn refuses_anything_else_with_one_line_on_standard_error() {
    // `graph` takes no base, `audit` and `impact` take each option once, with its value, and `links`
    // takes only its hand-off file.
    let cases: [&[&str]; 17] = [
        &["analyze"],
        &["--version", "extra"],
        &["--help"],
>>>>>>> replace
<<<<<<< find
        &["audit", "--base"],
        &["audit", "--base", "main", "--base", "main"],
        &["audit", "--hand-off", "a.json", "--hand-off", "b.json"],
    ];

    for args in cases {
=======
        &["audit", "--base"],
        &["audit", "--base", "main", "--base", "main"],
        &["audit", "--hand-off", "a.json", "--hand-off", "b.json"],
        &["impact", "extra"],
        &["impact", "--project"],
        &["impact", "--json", "--json"],
        &["impact", "--symbol", "a", "--symbol", "b"],
        &["links"],
        &["links", "--hand-off"],
        &["links", "--hand-off", "a.json", "--json"],
    ];

    for args in cases {
>>>>>>> replace
<<<<<<< find
        assert_eq!(error.lines().count(), 1, "{args:?}");
        assert!(error.starts_with("yak-analyzer: cannot do `"), "{args:?}");
        assert!(error.contains(&args.join(" ")), "{args:?}");
        assert!(
            error.contains("complexity [--hand-off <file>] [--all], and duplication [--hand-off <file>] [--all]"),
            "{args:?}"
        );
    }
}

=======
        assert_eq!(error.lines().count(), 1, "{args:?}");
        assert!(error.starts_with("yak-analyzer: cannot do `"), "{args:?}");
        assert!(error.contains(&args.join(" ")), "{args:?}");
        assert!(error.contains(ACCEPTED), "{args:?}");
    }
}

>>>>>>> replace
<<<<<<< find
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert_eq!(error.lines().count(), 1);
    assert!(error.contains("complexity [--hand-off <file>] [--all], and duplication [--hand-off <file>] [--all]"));
}

#[test]
=======
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert_eq!(error.lines().count(), 1);
    assert!(error.contains(ACCEPTED));
}

#[test]
fn refuses_an_impact_without_the_hand_off_file_the_project_or_the_path() {
    // Each is needed: a store's file, and the place the question changes (yak-graph spec CMD-1).
    let cases: [&[&str]; 3] = [
        &["impact", "--project", "acme/web", "--path", "src/app.ts"],
        &["impact", "--hand-off", "a.json", "--path", "src/app.ts"],
        &["impact", "--hand-off", "a.json", "--project", "acme/web", "--json"],
    ];

    for args in cases {
        let output = run(args);
        let error = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        assert_eq!(error.lines().count(), 1, "{args:?}");
        assert!(
            error.starts_with(
                "yak-analyzer: `impact` needs `--hand-off <file>`, `--project <id>` and `--path <path>`; it answers"
            ),
            "{error}"
        );
        assert!(error.contains(ACCEPTED), "{error}");
    }
}

#[test]
>>>>>>> replace
```

```rust edit path=tests/hand-off.test.rs
<<<<<<< find
    assert_eq!(
        stopped(&["graph", "--hand-off", &file]),
        format!(
            "yak-analyzer: the hand-off file {file} is format 3, newer than any this analyzer reads (1); update \
             the analyzer's version pinned in the pack"
        )
    );
=======
    assert_eq!(
        stopped(&["graph", "--hand-off", &file]),
        format!(
            "yak-analyzer: the hand-off file {file} is format 3, newer than any this analyzer reads (1, 2); update \
             the analyzer's version pinned in the pack"
        )
    );
>>>>>>> replace
<<<<<<< find
    assert_eq!(
        stopped(&["graph", "--hand-off", &file]),
        format!(
            "yak-analyzer: the hand-off file {file} is format 0, older than any this analyzer reads (1); update \
             yak"
        )
    );
=======
    assert_eq!(
        stopped(&["graph", "--hand-off", &file]),
        format!(
            "yak-analyzer: the hand-off file {file} is format 0, older than any this analyzer reads (1, 2); update \
             yak"
        )
    );
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
cargo test --release --locked --bins --test cli --test hand-off
```

Expected: the build fails: `store_reading`, `linking::json`, `impact_command` and `links_command` do not
exist, and `run::Reading` is not defined.

- [ ] **Step 3: Write the code**

```rust edit path=src/git.rs
<<<<<<< find
        .map(|(_, written)| written)
}

/// Stops the run when git cannot be started, or is older than the oldest the analyzer works with: a
/// store's reading skips a project git cannot read, which only a git that runs can tell (yak-graph spec
/// FACT-5).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub fn usable() -> Result<(), Stop> {
    Command::new("git")
        .arg("--version")
=======
        .map(|(_, written)| written)
}

/// The commit a checkout has checked out, and whether its files have changes not committed (yak-graph
/// spec SCOPE-3).
pub struct State {
    /// The full name of the commit checked out, or nothing in a repository with no commit yet.
    pub commit: Option<String>,
    /// Whether a file git lists differs from that commit, or is not tracked and not ignored.
    pub changed: bool,
}

/// What the root has checked out, and whether it has changes not committed: a file that differs from
/// the commit, or one git does not track and does not ignore, since the file list takes it too.
pub fn state(root: &Path) -> Result<State, Stop> {
    let named = output(root, &["rev-parse", "--verify", "--quiet", "HEAD"], None)?;
    let commit = String::from_utf8_lossy(&named.stdout).trim().to_owned();
    let status = read(root, &["status", "--porcelain", "-z", "--untracked-files=all"])?;

    Ok(State {
        commit: (named.status.success() && !commit.is_empty()).then_some(commit),
        changed: !status.output.is_empty(),
    })
}

/// Stops the run when git cannot be started, or is older than the oldest the analyzer works with: a
/// store's reading skips a project git cannot read, which only a git that runs can tell (yak-graph spec
/// FACT-5).
pub fn usable() -> Result<(), Stop> {
    Command::new("git")
        .arg("--version")
>>>>>>> replace
```

```rust edit path=src/readers/external.rs
<<<<<<< find
    limits: Limits,
    /// Where its session stands.
    state: State,
}

/// Where a reader's session stands.
enum State {
    /// Not started.
    Waiting,
    /// Started, its `hello` not yet read.
    Started(Session),
    /// Started, with a `hello` that matches its entry.
    Open(Session),
=======
    limits: Limits,
    /// Where its session stands.
    state: State,
    /// The time spent starting it and reading its `hello` (yak-graph spec SPEED-1).
    starting: Duration,
}

/// Where a reader's session stands.
enum State {
    /// Not started.
    Waiting,
    /// Started, its `hello` not yet read: only a test starts a session this way, over pipes of its own.
    #[cfg(test)]
    Started(Session),
    /// Started, with a `hello` that matches its entry.
    Open(Session),
>>>>>>> replace
<<<<<<< find
            home: home.to_path_buf(),
            limits,
            state: State::Waiting,
        }
    }

    /// The session, started and greeted, or the line every project is skipped with when it cannot be.
    fn session(&mut self) -> Result<Session, String> {
        match std::mem::replace(&mut self.state, State::Waiting) {
=======
            home: home.to_path_buf(),
            limits,
            state: State::Waiting,
            starting: Duration::ZERO,
        }
    }

    /// The entry's name.
    pub fn name(&self) -> &str {
        &self.entry.name
    }

    /// The time spent starting the reader and reading its `hello`, over every project it was asked to read
    /// (yak-graph spec SPEED-1).
    pub const fn starting(&self) -> Duration {
        self.starting
    }

    /// The session, started and greeted, or the line every project is skipped with when it cannot be.
    fn session(&mut self) -> Result<Session, String> {
        match std::mem::replace(&mut self.state, State::Waiting) {
>>>>>>> replace
<<<<<<< find

                self.greet(session)
            }
            State::Started(session) => self.greet(session),
            State::Open(session) => Ok(session),
            State::Ended(line) => Err(line),
=======

                self.greet(session)
            }
            #[cfg(test)]
            State::Started(session) => self.greet(session),
            State::Open(session) => Ok(session),
            State::Ended(line) => Err(line),
>>>>>>> replace
<<<<<<< find
impl Reader for External<'_> {
    /// Reads the project's files the reader takes, starting it first when it is not started.
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let mut session = match self.session() {
            Ok(session) => session,
            Err(line) => {
                self.state = State::Ended(line.clone());
=======
impl Reader for External<'_> {
    /// Reads the project's files the reader takes, starting it first when it is not started.
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let began = Instant::now();
        let session = self.session();

        self.starting += began.elapsed();

        let mut session = match session {
            Ok(session) => session,
            Err(line) => {
                self.state = State::Ended(line.clone());
>>>>>>> replace
```

```rust edit path=src/readers/run.rs
<<<<<<< find
mod tests;

use std::path::Path;

use super::built_in::BuiltIn;
use super::external::{External, Limits};
=======
mod tests;

use std::path::Path;
use std::time::{Duration, Instant};

use super::built_in::BuiltIn;
use super::external::{External, Limits};
>>>>>>> replace
<<<<<<< find
/// The kinds of link end the built-in reader's files supply (yak-graph spec LINK-6).
const BUILT_IN_SUPPLIES: [Supply; 3] = [Supply::Route, Supply::Call, Supply::Package];

/// What was read of one project.
#[derive(Debug, PartialEq)]
pub struct Read {
=======
/// The kinds of link end the built-in reader's files supply (yak-graph spec LINK-6).
const BUILT_IN_SUPPLIES: [Supply; 3] = [Supply::Route, Supply::Call, Supply::Package];

/// What was read of a store: each project, and the time each reader took (yak-graph spec SPEED-1).
pub struct Reading {
    /// What was read of each project, in the order of their ids.
    pub reads: Vec<Read>,
    /// The time each reader took: the built-in reader's first, then each entry's in the hand-off file's
    /// order.
    pub spent: Vec<Spent>,
}

/// The time one reader took over every project it read (yak-graph spec SPEED-1).
#[derive(Debug, PartialEq)]
pub struct Spent {
    /// The reader's name, or `BUILT_IN`.
    pub reader: String,
    /// Starting it and reading its `hello`; nothing for the built-in reader.
    pub starting: Duration,
    /// Reading the projects, after it started.
    pub reading: Duration,
}

/// A reader, and the time its reading took.
struct Timed<'r> {
    /// The reader.
    reader: &'r mut dyn Reader,
    /// The time its `read` took, over every project.
    spent: Duration,
}

impl<'r> Timed<'r> {
    /// The reader given, with no time spent yet.
    fn new(reader: &'r mut dyn Reader) -> Self {
        Self {
            reader,
            spent: Duration::ZERO,
        }
    }
}

impl Reader for Timed<'_> {
    fn read(&mut self, request: &Request<'_>) -> Outcome {
        let began = Instant::now();
        let outcome = self.reader.read(request);

        self.spent += began.elapsed();

        outcome
    }

    fn finish(&mut self) {
        self.reader.finish();
    }
}

/// What was read of one project.
#[derive(Debug, PartialEq)]
pub struct Read {
>>>>>>> replace
<<<<<<< find
/// Reads every project of the store, starting the reader programs it names in the folder given, the one
/// that holds the hand-off file (yak-graph spec READ-6). A git that cannot be started, or is too old,
/// stops the run.
pub fn read(store: &Store, home: &Path) -> Result<Vec<Read>, Stop> {
    git::usable()?;

    let mut built_in = BuiltIn;
=======
/// Reads every project of the store, starting the reader programs it names in the folder given, the one
/// that holds the hand-off file (yak-graph spec READ-6). A git that cannot be started, or is too old,
/// stops the run.
pub fn read(store: &Store, home: &Path) -> Result<Reading, Stop> {
    git::usable()?;

    let mut built_in = BuiltIn;
>>>>>>> replace
<<<<<<< find
        .iter()
        .map(|entry| External::new(entry, home, Limits::STANDARD))
        .collect();
    let mut readers: Vec<&mut dyn Reader> = externals
        .iter_mut()
        .map(|external| external as &mut dyn Reader)
        .collect();

    Ok(read_with(store, &mut built_in, &mut readers))
}

/// Reads every project of the store with the readers given: the built-in one, and one for each of the
=======
        .iter()
        .map(|entry| External::new(entry, home, Limits::STANDARD))
        .collect();
    let mut built_in = Timed::new(&mut built_in);
    let mut timed: Vec<Timed<'_>> = externals.iter_mut().map(|external| Timed::new(external)).collect();
    let mut readers: Vec<&mut dyn Reader> = timed.iter_mut().map(|timed| timed as &mut dyn Reader).collect();
    let reads = read_with(store, &mut built_in, &mut readers);
    let taken: Vec<Duration> = timed.iter().map(|timed| timed.spent).collect();
    let mut spent = vec![Spent {
        reader: BUILT_IN.to_owned(),
        starting: Duration::ZERO,
        reading: built_in.spent,
    }];

    drop(timed);
    spent.extend(externals.iter().zip(taken).map(|(external, taken)| Spent {
        reader: external.name().to_owned(),
        starting: external.starting(),
        reading: taken.saturating_sub(external.starting()),
    }));

    Ok(Reading { reads, spent })
}

/// Reads every project of the store with the readers given: the built-in one, and one for each of the
>>>>>>> replace
```

```rust path=src/store_reading.rs
//! A store's reading, as `impact` and `links` take it: the hand-off file of format 2, every project it
//! lists read afresh by its readers, from the root the file gives, and what each project's checkout was
//! (yak-graph spec SCOPE-1 to SCOPE-3, FRESH-1, IMP-5).
//!
//! The analyzer reads the projects the file lists and no other folder; a worktree stands in for its
//! project's checkout when yak writes the worktree's folder as the project's root.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::facts::{Facts, Note, Unparsed};
use crate::git;
use crate::hand_off::store::{self, Store};
use crate::linking::{EndKind, Graph, Project};
use crate::readers::run::{self, Read, Skip, Spent};
use crate::stop::Stop;

/// What was read of a store.
pub struct StoreReading {
    /// The hand-off file's store.
    pub store: Store,
    /// What was read of each project, in the order of their ids.
    pub reads: Vec<Read>,
    /// Each project's checkout as it was read, in the same order.
    pub checkouts: Vec<Checkout>,
    /// The time each reader took (yak-graph spec SPEED-1).
    pub spent: Vec<Spent>,
}

/// A project's checkout as it was read (yak-graph spec SCOPE-3).
pub struct Checkout {
    /// The folder read: the project's root in the hand-off file.
    pub folder: PathBuf,
    /// The commit checked out and whether there were changes not committed, or nothing when git could not
    /// tell.
    pub state: Option<git::State>,
}

/// What one project's reading could not see, for an answer to say (yak-graph spec IMP-5).
pub struct Seen<'a> {
    /// The project's id.
    pub id: &'a str,
    /// Its checkout as it was read.
    pub checkout: &'a Checkout,
    /// Its files that were not read, with why and the fix.
    pub skips: &'a [Skip],
    /// The files given that did not parse or could not be read.
    pub unparsed: &'a [Unparsed],
    /// What a reader did not follow in a file.
    pub notes: &'a [Note],
    /// How many uses of a symbol its readers could not resolve.
    pub unresolved: usize,
}

/// How many call ends in the graph matched nothing, of each kind: those made at run time, and those with
/// a constant path or name that matched no other end (yak-graph spec IMP-5).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Unmatched {
    /// HTTP calls.
    pub http_calls: usize,
    /// Procedure calls.
    pub procedure_calls: usize,
    /// Packages a project depends on that no project of the store publishes.
    pub dependencies: usize,
}

impl Unmatched {
    /// Whether any call end matched nothing.
    pub const fn any(&self) -> bool {
        self.http_calls + self.procedure_calls + self.dependencies > 0
    }
}

/// Reads the store the hand-off file of format 2 at the path given describes: every project, with its
/// readers started in the folder that holds the file (yak-graph spec READ-6), and each project's commit
/// and changes. A file that cannot be used, or a git that cannot be started, stops the run.
pub fn read(hand_off: &Path) -> Result<StoreReading, Stop> {
    let store = store::read(hand_off)?;
    let home = hand_off
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let run::Reading { reads, spent } = run::read(&store, home)?;
    let checkouts = reads
        .iter()
        .map(|read| {
            let folder = store
                .projects
                .iter()
                .find(|project| project.id == read.id)
                .map(|project| project.root.clone())
                .unwrap_or_default();
            // A project git cannot list is skipped whole, and its answer says git could not tell its
            // commit.
            let state = git::state(&folder).ok();

            Checkout { folder, state }
        })
        .collect();

    Ok(StoreReading {
        store,
        reads,
        checkouts,
        spent,
    })
}

impl StoreReading {
    /// Each project as the graph links it, in the order of their ids.
    pub fn projects(&self) -> Vec<Project<'_>> {
        self.reads
            .iter()
            .filter_map(|read| {
                let project = self.store.projects.iter().find(|project| project.id == read.id)?;

                Some(Project {
                    id: &read.id,
                    rules: &project.rules,
                    facts: &read.facts,
                    unread: &read.unread,
                })
            })
            .collect()
    }

    /// What each project's reading could not see, in the order of their ids.
    pub fn seen(&self) -> Vec<Seen<'_>> {
        self.reads
            .iter()
            .zip(&self.checkouts)
            .map(|(read, checkout)| Seen {
                id: &read.id,
                checkout,
                skips: &read.skips,
                unparsed: &read.facts.unparsed,
                notes: &read.facts.notes,
                unresolved: unresolved(&read.facts),
            })
            .collect()
    }
}

impl Seen<'_> {
    /// Whether the project's reading missed anything: a file not read, one that did not parse, a name not
    /// resolved or something a reader did not follow.
    pub const fn missed(&self) -> bool {
        !self.skips.is_empty() || !self.unparsed.is_empty() || !self.notes.is_empty() || self.unresolved > 0
    }
}

/// How many uses of a symbol the readers could not resolve: neither to a symbol's full name nor to a
/// package (yak-graph spec IMP-5, CS-2).
pub fn unresolved(facts: &Facts) -> usize {
    facts
        .files
        .iter()
        .flat_map(|file| &file.references)
        .filter(|reference| reference.to.full.is_none() && reference.to.package.is_none())
        .count()
}

/// How many call ends of the graph matched nothing, of each kind.
pub fn unmatched(graph: &Graph) -> Unmatched {
    let mut counted = Unmatched::default();
    let at_run_time = graph.ends.iter().filter(|end| {
        matches!(
            end.kind,
            EndKind::Call { path: None, .. } | EndKind::ProcedureCall { name: None }
        )
    });

    for kind in at_run_time
        .map(|end| &end.kind)
        .chain(graph.unmatched.iter().map(|unmatched| &unmatched.end.kind))
    {
        match kind {
            EndKind::Call { .. } => counted.http_calls += 1,
            EndKind::ProcedureCall { .. } => counted.procedure_calls += 1,
            EndKind::Dependency { .. } => counted.dependencies += 1,
            EndKind::Route { .. } | EndKind::Procedure { .. } | EndKind::Publication { .. } => {}
        }
    }

    counted
}
```

```rust edit path=src/linking.rs
<<<<<<< find

mod calls;
mod dispatch;
mod names;
mod packages;
mod paths;
=======

mod calls;
mod dispatch;
pub mod json;
mod names;
mod packages;
mod paths;
>>>>>>> replace
```

```rust path=src/linking/json.rs
//! The graph's places, link ends and links as JSON, as `impact` and `links` print them, and the text of
//! a path and of a procedure's name (yak-graph spec CMD-1, CMD-2).
//!
//! An object's keys are sorted, so the same graph always prints the same bytes (yak-graph spec CMD-4).
//! A path is its segments joined by `/`, each parameter written `{}`; a procedure's name is its schema
//! and name joined by `.`, in lower case, as they are compared; and an HTTP method that is any method is
//! `null`.

#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use super::paths::{Path, Segment};
use super::procedures::ObjectName;
use super::{End, EndKind, Link, LinkKind, Place, State, Unmatched};
use crate::facts::Ecosystem;
use crate::hand_off::rules::Method;

/// A place: its project, file, symbol (or `null`) and line.
pub fn place(place: &Place) -> Value {
    json!({
        "project": place.project,
        "file": place.file,
        "symbol": place.symbol,
        "line": place.line,
    })
}

/// A link end: its place and what it means.
pub fn end(end: &End) -> Value {
    let at = place(&end.place);

    match &end.kind {
        EndKind::Route { method, path } => json!({
            "place": at,
            "kind": "route",
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::Call { method, path } => json!({
            "place": at,
            "kind": "call",
            "method": method_text(method),
            "path": path.as_ref().map(path_text),
        }),
        EndKind::ProcedureCall { name } => json!({
            "place": at,
            "kind": "procedureCall",
            "name": name.as_ref().map(name_text),
        }),
        EndKind::Procedure { name } => json!({
            "place": at,
            "kind": "procedure",
            "name": name_text(name),
        }),
        EndKind::Dependency { ecosystem, name, range } => json!({
            "place": at,
            "kind": "dependency",
            "ecosystem": ecosystem_text(*ecosystem),
            "name": name,
            "range": range,
        }),
        EndKind::Publication {
            ecosystem,
            name,
            version,
        } => json!({
            "place": at,
            "kind": "publication",
            "ecosystem": ecosystem_text(*ecosystem),
            "name": name,
            "version": version,
        }),
    }
}

/// A link: the place that depends, the place it depends on, what made it and its state.
pub fn link(link: &Link) -> Value {
    json!({
        "from": place(&link.from),
        "to": place(&link.to),
        "kind": link_kind(&link.kind),
        "state": state(&link.state),
    })
}

/// What made a link: `http`, `dispatch`, `procedure`, or `package` with the range asked for and the
/// version published.
pub fn link_kind(kind: &LinkKind) -> Value {
    match kind {
        LinkKind::Http => json!({ "kind": "http" }),
        LinkKind::Dispatch => json!({ "kind": "dispatch" }),
        LinkKind::Procedure => json!({ "kind": "procedure" }),
        LinkKind::Package { range, version } => json!({
            "kind": "package",
            "range": range,
            "version": version,
        }),
    }
}

/// A link's state: `exact`, or `ambiguous` with the other candidates.
pub fn state(state: &State) -> Value {
    match state {
        State::Exact => json!({ "state": "exact" }),
        State::Ambiguous { others } => json!({
            "state": "ambiguous",
            "others": others.iter().map(place).collect::<Vec<_>>(),
        }),
    }
}

/// An end that matched nothing, with the projects that could hold its match but were not read whole.
pub fn unmatched(unmatched: &Unmatched) -> Value {
    json!({
        "end": end(&unmatched.end),
        "unknown": unmatched.unknown,
    })
}

/// A path's text: its segments joined by `/`, a parameter written `{}`.
pub fn path_text(path: &Path) -> String {
    path.0
        .iter()
        .map(|segment| match segment {
            Segment::Constant(text) => text.as_str(),
            Segment::Parameter => "{}",
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// A procedure's name as it is compared: its schema and name, joined by `.`.
pub fn name_text(name: &ObjectName) -> String {
    format!("{}.{}", name.schema, name.name)
}

/// An HTTP method's text, or nothing for any method.
pub fn method_text(method: &Method) -> Option<&str> {
    match method {
        Method::Any => None,
        Method::Named(method) => Some(method),
    }
}

/// An ecosystem's name.
pub const fn ecosystem_text(ecosystem: Ecosystem) -> &'static str {
    match ecosystem {
        Ecosystem::Npm => "npm",
        Ecosystem::NuGet => "nuget",
    }
}
```

```rust path=src/impact_command.rs
//! The `impact` command: reads a store afresh, links it, and prints what changing a place affects, as
//! text for a person or as one JSON document for yak (yak-graph spec CMD-1, CMD-4, IMP-1 to IMP-6).
//!
//! Every answer also says what it could not see: each project's folder, commit and changes not committed,
//! its files not read with why and the fix, the files that did not parse, what a reader did not follow,
//! how many names were not resolved, how many call ends matched nothing, and whether the answer was cut
//! (yak-graph spec IMP-5).

mod document;
#[cfg(test)]
mod sample;
mod text;

use std::path::Path;

use crate::impact::{self, Answer, Question};
use crate::linking;
use crate::readers::run::Spent;
use crate::stop::Stop;
use crate::store_reading::{self, Seen, Unmatched};
use crate::timings::Stages;

/// What an answer prints: the question, the answer, and what the reading could not see.
pub struct Report<'a> {
    /// The store's name.
    pub store: &'a str,
    /// What was asked.
    pub question: &'a Question<'a>,
    /// What changing the place affects.
    pub answer: &'a Answer,
    /// What each project's reading could not see, in the order of their ids.
    pub seen: Vec<Seen<'a>>,
    /// How many call ends of the graph matched nothing.
    pub unmatched: Unmatched,
}

impl Report<'_> {
    /// Whether the answer is short of the whole truth: a project's reading missed something, a call end
    /// matched nothing, a call site may reach a changed place, or the answer was cut. Such an answer never
    /// says that nothing else is affected (yak-graph spec IMP-5).
    pub fn short(&self) -> bool {
        self.seen.iter().any(Seen::missed)
            || self.unmatched.any()
            || !self.answer.possible.is_empty()
            || self.answer.cut.is_some()
    }
}

/// Reads the store the hand-off file describes, links it and answers the question: the document, as
/// text, or as JSON when `json` is set, with the time each reader took. A question the graph cannot
/// answer stops the run with the one line that says why, as a file that cannot be used does. The stages
/// given keep the time of the reading, the linking and the answer (yak-graph spec SPEED-1).
pub fn run(
    hand_off: &Path,
    question: &Question<'_>,
    json: bool,
    stages: &mut Stages,
) -> Result<(String, Vec<Spent>), Stop> {
    let reading = stages.time("read", || store_reading::read(hand_off))?;
    let projects = reading.projects();
    let graph = stages.time("link", || linking::link(&projects));
    let answer = stages.time("answer", || impact::answer(&projects, &graph, question))?;
    let report = Report {
        store: &reading.store.name,
        question,
        answer: &answer,
        seen: reading.seen(),
        unmatched: store_reading::unmatched(&graph),
    };

    let document = if json {
        document::printed(&report).to_string()
    } else {
        text::printed(&report)
    };

    Ok((document, reading.spent))
}
```

```rust path=src/impact_command/text.rs
//! An answer as text, for a person at a terminal (yak-graph spec CMD-1, IMP-3 to IMP-6).
//!
//! The places are grouped by project, then by file, in the answer's order; each affected place shows the
//! chain that reaches it, a step a line, and each call site that may reach a changed place says what
//! kind of call it is. Then each project as it was read, how many call ends matched nothing, and the cut.
//! An answer with nothing affected says that nothing else depends on the place only when nothing was
//! missed (yak-graph spec IMP-5).

#[cfg(test)]
mod tests;

use super::Report;
use crate::impact::{Affected, How, Possible};
use crate::linking::json::{method_text, name_text, path_text};
use crate::linking::{EndKind, LinkKind, Place, State};
use crate::readers::run::Skip;
use crate::store_reading::Seen;

/// The answer's text, its lines joined by line breaks.
pub fn printed(report: &Report<'_>) -> String {
    let answer = report.answer;
    let question = report.question;
    let mut lines = vec![format!(
        "Impact of {} {}{}, in the store {}",
        question.project,
        question.path,
        question.symbol.map(|symbol| format!(" {symbol}")).unwrap_or_default(),
        report.store
    )];

    lines.push(String::new());
    lines.push(format!("Changed: {}", answer.changed.len()));
    grouped(&mut lines, answer.changed.iter().map(|place| (place, Vec::new())));

    lines.push(String::new());
    lines.push(format!("Affected: {}", answer.affected.len()));

    if answer.affected.is_empty() {
        lines.push(if report.short() {
            "  Nothing else was found to depend on it in what was read; what was not seen is below.".to_owned()
        } else {
            "  Nothing else depends on it.".to_owned()
        });
    }

    grouped(
        &mut lines,
        answer
            .affected
            .iter()
            .map(|affected| (&affected.place, chain(affected))),
    );

    lines.push(String::new());
    lines.push(format!("May be affected, to check by hand: {}", answer.possible.len()));
    grouped(
        &mut lines,
        answer
            .possible
            .iter()
            .map(|possible| (&possible.end.place, vec![call(possible)])),
    );

    lines.push(String::new());
    lines.push("Read".to_owned());

    for seen in &report.seen {
        read(&mut lines, seen);
    }

    let unmatched = &report.unmatched;

    lines.push(String::new());
    lines.push(format!(
        "Call ends that matched nothing: {} HTTP calls, {} procedure calls, {} dependencies",
        unmatched.http_calls, unmatched.procedure_calls, unmatched.dependencies
    ));

    if let Some(cut) = &answer.cut {
        lines.push(format!(
            "The answer is cut: {} affected places and {} places that may be affected are left out.",
            cut.affected, cut.possible
        ));
    }

    lines.join("\n")
}

/// Lists places grouped by project, then by file, as they come: a heading when the project or the file
/// changes, then the place's line and symbol (or the whole file, or a line outside every symbol), and the
/// lines given under it.
fn grouped<'p>(lines: &mut Vec<String>, places: impl Iterator<Item = (&'p Place, Vec<String>)>) {
    let mut current: Option<(&str, &str)> = None;

    for (place, under) in places {
        if current.map(|(project, _)| project) != Some(place.project.as_str()) {
            lines.push(format!("  {}", place.project));
        }

        if current != Some((place.project.as_str(), place.file.as_str())) {
            lines.push(format!("    {}", place.file));
        }

        current = Some((&place.project, &place.file));
        lines.push(match (&place.symbol, place.line) {
            (Some(symbol), line) => format!("      {line}  {symbol}"),
            (None, 0) => "      the whole file".to_owned(),
            (None, line) => format!("      {line}  outside every symbol"),
        });
        lines.extend(under.into_iter().map(|line| format!("        {line}")));
    }
}

/// An affected place's chain, a step a line, from the changed place; first whether only an ambiguous
/// link reaches it.
fn chain(affected: &Affected) -> Vec<String> {
    let mut lines = Vec::new();

    if affected.ambiguous {
        lines.push("only an ambiguous link reaches it".to_owned());
    }

    for (number, step) in affected.chain.iter().enumerate() {
        lines.push(format!("{}. {}: {}", number + 1, shown(&step.place), how(&step.how)));
    }

    lines
}

/// A place in one line: its project, its file, and its line and symbol where it has them.
fn shown(place: &Place) -> String {
    match &place.symbol {
        Some(symbol) => format!("{} {}:{} {symbol}", place.project, place.file, place.line),
        None if place.line > 0 => format!("{} {}:{}", place.project, place.file, place.line),
        None => format!("{} {}", place.project, place.file),
    }
}

/// How a step's place was reached from the step before.
fn how(how: &How) -> String {
    match how {
        How::Changed => "changed".to_owned(),
        How::Reference => "references the step before".to_owned(),
        How::Implements => "implements, extends or overrides the step before".to_owned(),
        How::Through { member, ambiguous } => format!(
            "uses {member}, which the step before implements or overrides{}",
            if *ambiguous { ", one of several matches" } else { "" }
        ),
        How::Link { kind, state } => format!("{} to the step before, {}", link(kind), linked(state)),
        How::Published => "the package the step before's project publishes".to_owned(),
    }
}

/// What made a link, in words.
fn link(kind: &LinkKind) -> String {
    match kind {
        LinkKind::Http => "an HTTP link".to_owned(),
        LinkKind::Dispatch => "a dispatch link".to_owned(),
        LinkKind::Procedure => "a procedure link".to_owned(),
        LinkKind::Package { range, version } => format!(
            "a package link (asks for {}, publishes {})",
            range.as_deref().unwrap_or("any version"),
            version.as_deref().unwrap_or("no version")
        ),
    }
}

/// A link's state, in words.
fn linked(state: &State) -> String {
    match state {
        State::Exact => "exact".to_owned(),
        State::Ambiguous { others } => format!(
            "ambiguous with {}",
            others.iter().map(shown).collect::<Vec<_>>().join(", ")
        ),
    }
}

/// What a call site that may reach a changed place is, and where its match may be.
fn call(possible: &Possible) -> String {
    let what = match &possible.end.kind {
        EndKind::Call { path: None, .. } => "an HTTP call made at run time".to_owned(),
        EndKind::Call {
            method,
            path: Some(path),
        } => format!(
            "an HTTP call to {}{} that matched no route",
            method_text(method)
                .map(|method| format!("{method} "))
                .unwrap_or_default(),
            path_text(path)
        ),
        EndKind::ProcedureCall { name: None } => "a procedure call made at run time".to_owned(),
        EndKind::ProcedureCall { name: Some(name) } => {
            format!("a call of the procedure {} that matched none", name_text(name))
        }
        EndKind::Route { .. }
        | EndKind::Procedure { .. }
        | EndKind::Dependency { .. }
        | EndKind::Publication { .. } => "a link end".to_owned(),
    };

    if possible.unknown.is_empty() {
        what
    } else {
        format!(
            "{what}; its match may be in {}, not read whole",
            possible.unknown.join(", ")
        )
    }
}

/// A project as it was read: its folder, its commit and changes, and what its reading missed.
fn read(lines: &mut Vec<String>, seen: &Seen<'_>) {
    lines.push(format!("  {}: {}", seen.id, seen.checkout.folder.display()));
    lines.push(match &seen.checkout.state {
        Some(state) => format!(
            "    {}{}",
            state
                .commit
                .as_deref()
                .map_or_else(|| "no commit yet".to_owned(), |commit| format!("at {commit}")),
            if state.changed {
                ", with changes not committed"
            } else {
                ""
            }
        ),
        None => "    git could not tell its commit".to_owned(),
    });

    for skip in seen.skips {
        lines.push(match skip {
            Skip::Whole(line) => format!("    not read: {line}"),
            Skip::Part { reader, line } => format!("    not read, the files of {reader}: {line}"),
        });
    }

    for file in seen.unparsed {
        lines.push(format!("    did not parse: {}: {}", file.path, file.reason));
    }

    for note in seen.notes {
        lines.push(format!("    not followed: {}: {}", note.path, note.text));
    }

    if seen.unresolved > 0 {
        lines.push(format!("    names not resolved: {}", seen.unresolved));
    }
}
```

```rust path=src/impact_command/document.rs
//! An answer as one JSON document, which yak reads (yak-graph spec CMD-1, VERS-1).
//!
//! The document holds the store's name, the question, the places it changes, each affected place with
//! its chain and whether only an ambiguous link reaches it, the call sites that may reach a changed
//! place, the cut, each project as it was read, and how many call ends matched nothing. An object's keys
//! are sorted, so the same answer always prints the same bytes (yak-graph spec CMD-4).

#[cfg(test)]
mod tests;

use serde_json::{Value, json};

use super::Report;
use crate::impact::{Affected, How, Possible, Step};
use crate::linking::json;
use crate::readers::run::Skip;
use crate::store_reading::{Seen, Unmatched};

/// The answer's document.
pub fn printed(report: &Report<'_>) -> Value {
    let answer = report.answer;

    json!({
        "store": report.store,
        "question": {
            "project": report.question.project,
            "path": report.question.path,
            "symbol": report.question.symbol,
        },
        "changed": answer.changed.iter().map(json::place).collect::<Vec<_>>(),
        "affected": answer.affected.iter().map(affected).collect::<Vec<_>>(),
        "possible": answer.possible.iter().map(possible).collect::<Vec<_>>(),
        "cut": answer.cut.as_ref().map(|cut| json!({ "affected": cut.affected, "possible": cut.possible })),
        "projects": report.seen.iter().map(seen).collect::<Vec<_>>(),
        "unmatched": unmatched(&report.unmatched),
    })
}

/// An affected place, with its chain and whether only an ambiguous link reaches it.
fn affected(affected: &Affected) -> Value {
    json!({
        "place": json::place(&affected.place),
        "chain": affected.chain.iter().map(step).collect::<Vec<_>>(),
        "ambiguous": affected.ambiguous,
    })
}

/// One step of a chain: its place, and how it was reached from the step before.
fn step(step: &Step) -> Value {
    json!({
        "place": json::place(&step.place),
        "how": how(&step.how),
    })
}

/// How a step's place was reached: `changed`, `reference`, `implements`, `through` an interface or base
/// member, a `link` of a kind and state, or `published` as the package a project publishes.
fn how(how: &How) -> Value {
    match how {
        How::Changed => json!({ "kind": "changed" }),
        How::Reference => json!({ "kind": "reference" }),
        How::Implements => json!({ "kind": "implements" }),
        How::Through { member, ambiguous } => json!({
            "kind": "through",
            "member": member,
            "ambiguous": ambiguous,
        }),
        How::Link { kind, state } => json!({
            "kind": "link",
            "link": json::link_kind(kind),
            "state": json::state(state),
        }),
        How::Published => json!({ "kind": "published" }),
    }
}

/// A call site that may reach a changed place, with the projects that could hold its match but were not
/// read whole.
fn possible(possible: &Possible) -> Value {
    json!({
        "end": json::end(&possible.end),
        "unknown": possible.unknown,
    })
}

/// A project as it was read: its folder, commit and changes not committed (`null` when git could not
/// tell), its files not read, the files that did not parse, what a reader did not follow, and how many
/// names were not resolved.
fn seen(seen: &Seen<'_>) -> Value {
    let state = seen.checkout.state.as_ref();

    json!({
        "id": seen.id,
        "folder": seen.checkout.folder.display().to_string(),
        "commit": state.and_then(|state| state.commit.as_deref()),
        "changed": state.map(|state| state.changed),
        "skips": seen.skips.iter().map(skip).collect::<Vec<_>>(),
        "unparsed": seen
            .unparsed
            .iter()
            .map(|file| json!({ "path": file.path, "reason": file.reason }))
            .collect::<Vec<_>>(),
        "notes": seen
            .notes
            .iter()
            .map(|note| json!({ "path": note.path, "text": note.text }))
            .collect::<Vec<_>>(),
        "unresolved": seen.unresolved,
    })
}

/// Files of a project not read: the reader whose files they are, or `null` for all of them, and why with
/// the fix.
fn skip(skip: &Skip) -> Value {
    match skip {
        Skip::Whole(line) => json!({ "reader": null, "line": line }),
        Skip::Part { reader, line } => json!({ "reader": reader, "line": line }),
    }
}

/// How many call ends matched nothing, of each kind.
fn unmatched(unmatched: &Unmatched) -> Value {
    json!({
        "httpCalls": unmatched.http_calls,
        "procedureCalls": unmatched.procedure_calls,
        "dependencies": unmatched.dependencies,
    })
}
```

```rust path=src/links_command.rs
//! The `links` command: reads a store afresh, links it, and prints every link end, every link with its
//! state and every end that matched nothing, as one JSON document (yak-graph spec CMD-2, CMD-4).
//!
//! It is the builder's, the tests' and a person's view of what the rules made, as `graph` is of a
//! reading, and is outside the interface version.

#[cfg(test)]
mod tests;

use std::path::Path;

use serde_json::{Value, json};

use crate::linking::{self, Graph, json};
use crate::stop::Stop;
use crate::store_reading;

/// Reads the store the hand-off file describes, links it, and prints what was linked.
pub fn run(hand_off: &Path) -> Result<String, Stop> {
    let reading = store_reading::read(hand_off)?;
    let graph = linking::link(&reading.projects());

    Ok(printed(&reading.store.name, &graph).to_string())
}

/// The document of a store's graph: its name, every end, every link and every end that matched nothing,
/// each list in the order of their places.
fn printed(store: &str, graph: &Graph) -> Value {
    json!({
        "store": store,
        "ends": graph.ends.iter().map(json::end).collect::<Vec<_>>(),
        "links": graph.links.iter().map(json::link).collect::<Vec<_>>(),
        "unmatched": graph.unmatched.iter().map(json::unmatched).collect::<Vec<_>>(),
    })
}
```

```rust edit path=src/timings.rs
<<<<<<< find

use serde_json::{Map, Value, json};

/// The variable that turns the timings on.
const VARIABLE: &str = "YAK_ANALYZER_TIMINGS";

=======

use serde_json::{Map, Value, json};

use crate::readers::run::Spent;

/// The variable that turns the timings on.
const VARIABLE: &str = "YAK_ANALYZER_TIMINGS";

>>>>>>> replace
<<<<<<< find
    .to_string()
}

/// Writes the line on standard error. A standard error that cannot be written to is passed over, so a
/// run that succeeded never ends as a fault (spec TIME-4a).
pub fn write(line: &str) {
=======
    .to_string()
}

/// The line of `impact`: under `store`, reading the store, each reader's starting and reading, linking
/// and answering; then printing, and the whole run, in whole microseconds (yak-graph spec SPEED-1).
pub fn store_line(stages: &Stages, spent: &[Spent], total: Duration) -> String {
    let readers: Vec<Value> = spent
        .iter()
        .map(|spent| {
            json!({
                "reader": spent.reader,
                "starting": micros(spent.starting),
                "reading": micros(spent.reading),
            })
        })
        .collect();

    json!({
        "timings": {
            "store": {
                "read": micros(stages.of("read")),
                "readers": readers,
                "link": micros(stages.of("link")),
                "answer": micros(stages.of("answer")),
            },
            "print": micros(stages.of("print")),
            "total": micros(total),
        }
    })
    .to_string()
}

/// Writes the line on standard error. A standard error that cannot be written to is passed over, so a
/// run that succeeded never ends as a fault (spec TIME-4a).
pub fn write(line: &str) {
>>>>>>> replace
```

```rust edit path=src/hand_off/rules.rs
<<<<<<< find
use crate::declarations::glob_problem;

/// The kinds of rule the analyzer knows, as a hand-off file names them (yak-graph spec RULE-1).
const KINDS: [&str; 4] = ["httpRoute", "httpCall", "dispatch", "procedure"];

/// The lists a route rule may name (yak-graph spec RULE-2).
const ROUTE_FIELDS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];
=======
use crate::declarations::glob_problem;

/// The kinds of rule the analyzer knows, as a hand-off file names them (yak-graph spec RULE-1).
pub const KINDS: [&str; 4] = ["httpRoute", "httpCall", "dispatch", "procedure"];

/// The lists a route rule may name (yak-graph spec RULE-2).
const ROUTE_FIELDS: [&str; 5] = ["calls", "attributes", "groupTypes", "groupAttributes", "groupCalls"];
>>>>>>> replace
```

```rust edit path=src/hand_off.rs
<<<<<<< find
//! A store's hand-off file, format 2, is read by `store`, with the link rules it carries read by
//! `rules`; each command takes one of the two formats and refuses the other (yak-graph spec HO-1, HO-4).

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub mod rules;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
pub mod store;

use std::fs;
=======
//! A store's hand-off file, format 2, is read by `store`, with the link rules it carries read by
//! `rules`; each command takes one of the two formats and refuses the other (yak-graph spec HO-1, HO-4).

pub mod rules;
pub mod store;

use std::fs;
>>>>>>> replace
```

```rust edit path=src/cli.rs
<<<<<<< find
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2).

use std::ffi::OsString;
use std::path::PathBuf;
=======
//! The command line: what the binary was asked to do (spec RUN-1, RUN-2; dead-code spec CMD-1, CMD-2;
//! yak-graph spec CMD-1, CMD-2).

use std::ffi::OsString;
use std::path::PathBuf;
>>>>>>> replace
<<<<<<< find
/// The command that reads a project and prints a report of what it found (spec CMD-1).
const AUDIT_COMMAND: &str = "audit";

/// The option of `graph` and of `audit` that names the hand-off file.
const HAND_OFF_OPTION: &str = "--hand-off";

/// The option of `audit` that names the commit to compare with (dead-code spec CMD-1).
=======
/// The command that reads a project and prints a report of what it found (spec CMD-1).
const AUDIT_COMMAND: &str = "audit";

/// The option of every command that reads that names the hand-off file.
const HAND_OFF_OPTION: &str = "--hand-off";

/// The option of `audit` that names the commit to compare with (dead-code spec CMD-1).
>>>>>>> replace
<<<<<<< find
/// spec SHOW-3).
const ALL_OPTION: &str = "--all";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>], complexity [--hand-off <file>] [--all], and duplication \
                        [--hand-off <file>] [--all]";

/// One thing the binary can be asked to do.
#[derive(Debug, PartialEq, Eq)]
=======
/// spec SHOW-3).
const ALL_OPTION: &str = "--all";

/// The command that reads a store and prints what changing a place affects (yak-graph spec CMD-1).
const IMPACT_COMMAND: &str = "impact";

/// The option of `impact` that names the project, by its id.
const PROJECT_OPTION: &str = "--project";

/// The option of `impact` that names the file, by its path from the project's root.
const PATH_OPTION: &str = "--path";

/// The option of `impact` that names a symbol the file declares.
const SYMBOL_OPTION: &str = "--symbol";

/// The option of `impact` that prints the answer as one JSON document.
const JSON_OPTION: &str = "--json";

/// The command that reads a store and prints its link ends and links (yak-graph spec CMD-2).
const LINKS_COMMAND: &str = "links";

/// What the binary accepts, for the line that refuses anything else.
const ACCEPTED: &str = "--version, interface, graph [--hand-off <file>], audit [--hand-off <file>] \
                        [--base <commit>], complexity [--hand-off <file>] [--all], duplication \
                        [--hand-off <file>] [--all], impact --hand-off <file> --project <id> \
                        --path <path> [--symbol <name>] [--json], and links --hand-off <file>";

/// One thing the binary can be asked to do.
#[derive(Debug, PartialEq, Eq)]
>>>>>>> replace
<<<<<<< find
    /// Read the project and print its groups of copies, with a hand-off file or without one: those a
    /// person has not accepted, or with `all` every group (duplication spec SHOW-1).
    Duplication { hand_off: Option<PathBuf>, all: bool },
}

/// Reads the arguments after the program's name. The error is the text of the refusal.
=======
    /// Read the project and print its groups of copies, with a hand-off file or without one: those a
    /// person has not accepted, or with `all` every group (duplication spec SHOW-1).
    Duplication { hand_off: Option<PathBuf>, all: bool },
    /// Read the store a hand-off file describes and print what changing a project's file, or a symbol
    /// in it, affects: as text, or with `json` as one JSON document (yak-graph spec CMD-1).
    Impact {
        hand_off: PathBuf,
        project: String,
        path: String,
        symbol: Option<String>,
        json: bool,
    },
    /// Read the store a hand-off file describes and print its link ends and links (yak-graph spec
    /// CMD-2).
    Links { hand_off: PathBuf },
}

/// Reads the arguments after the program's name. The error is the text of the refusal.
>>>>>>> replace
<<<<<<< find
        [AUDIT_COMMAND, ..] => audit(args),
        [COMPLEXITY_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Complexity { hand_off, all }),
        [DUPLICATION_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Duplication { hand_off, all }),
        [] => Err(format!("nothing to do; it answers {ACCEPTED}")),
        _ => Err(refused(args)),
    }
=======
        [AUDIT_COMMAND, ..] => audit(args),
        [COMPLEXITY_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Complexity { hand_off, all }),
        [DUPLICATION_COMMAND, ..] => listing(args).map(|(hand_off, all)| Command::Duplication { hand_off, all }),
        [IMPACT_COMMAND, ..] => impact(args),
        [LINKS_COMMAND, HAND_OFF_OPTION, _] => Ok(Command::Links {
            hand_off: PathBuf::from(&args[2]),
        }),
        [] => Err(format!("nothing to do; it answers {ACCEPTED}")),
        _ => Err(refused(args)),
    }
>>>>>>> replace
<<<<<<< find
    Ok((hand_off, all))
}

/// The refusal of a command line the binary does not answer.
fn refused(args: &[OsString]) -> String {
    let given = args
=======
    Ok((hand_off, all))
}

/// `impact` and its options, each at most once, in any order: the hand-off file, the project and the
/// path, which it needs, and the symbol and `--json`, which it may have (yak-graph spec CMD-1, IMP-2).
fn impact(args: &[OsString]) -> Result<Command, String> {
    let mut hand_off = None;
    let mut project = None;
    let mut path = None;
    let mut symbol = None;
    let mut json = false;
    let mut words = args[1..].iter();

    while let Some(option) = words.next() {
        let option = option.to_str();

        if option == Some(JSON_OPTION) && !json {
            json = true;
            continue;
        }

        let value = words.next().ok_or_else(|| refused(args))?;

        match option {
            Some(HAND_OFF_OPTION) if hand_off.is_none() => hand_off = Some(PathBuf::from(value)),
            Some(PROJECT_OPTION) if project.is_none() => project = Some(text(value, args)?),
            Some(PATH_OPTION) if path.is_none() => path = Some(text(value, args)?),
            Some(SYMBOL_OPTION) if symbol.is_none() => symbol = Some(text(value, args)?),
            _ => return Err(refused(args)),
        }
    }

    let (Some(hand_off), Some(project), Some(path)) = (hand_off, project, path) else {
        return Err(format!(
            "`impact` needs `{HAND_OFF_OPTION} <file>`, `{PROJECT_OPTION} <id>` and `{PATH_OPTION} <path>`; \
             it answers {ACCEPTED}"
        ));
    };

    Ok(Command::Impact {
        hand_off,
        project,
        path,
        symbol,
        json,
    })
}

/// An option's value as text, or the refusal of the command line when it is not text.
fn text(value: &OsString, args: &[OsString]) -> Result<String, String> {
    value.to_str().map(str::to_owned).ok_or_else(|| refused(args))
}

/// The refusal of a command line the binary does not answer.
fn refused(args: &[OsString]) -> String {
    let given = args
>>>>>>> replace
```

```rust edit path=src/main.rs
<<<<<<< find
//! its packages, its scripts' imports and where they lead, its entry points, and which export of which
//! file is used. `graph` prints what was read, `audit` prints a report of the findings it shows,
//! compared with a base commit where it is given one, `complexity` prints the scores of each function,
//! and `duplication` prints the groups of copies.

mod audit;
mod cli;
=======
//! its packages, its scripts' imports and where they lead, its entry points, and which export of which
//! file is used. `graph` prints what was read, `audit` prints a report of the findings it shows,
//! compared with a base commit where it is given one, `complexity` prints the scores of each function,
//! `duplication` prints the groups of copies. `impact` and `links` read a store of projects: `impact`
//! prints what changing a file or a symbol affects across it, and `links` what links its projects.

mod audit;
mod cli;
>>>>>>> replace
<<<<<<< find
mod declarations;
mod duplication;
mod entries;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod facts;
mod files;
mod findings;
=======
mod declarations;
mod duplication;
mod entries;
mod facts;
mod files;
mod findings;
>>>>>>> replace
<<<<<<< find
mod glob;
mod graph;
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
mod inherit;
mod launcher;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod linking;
mod marks;
mod notice;
mod packages;
mod pages;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the commands that read a store's file, `impact` and `links`, come with yak-graph's last plan"
    )
)]
mod readers;
mod reading;
mod resolve;
mod scripts;
mod stop;
mod strings;
mod timings;
mod tools;
=======
mod glob;
mod graph;
mod hand_off;
mod impact;
mod impact_command;
mod imports;
mod inherit;
mod launcher;
mod linking;
mod links_command;
mod marks;
mod notice;
mod packages;
mod pages;
mod readers;
mod reading;
mod resolve;
mod scripts;
mod stop;
mod store_reading;
mod strings;
mod timings;
mod tools;
>>>>>>> replace
<<<<<<< find
/// The interface version: what yak and the analyzer must agree on (spec RUN-7).
const INTERFACE_VERSION: u64 = 1;

/// The hand-off formats the analyzer reads, oldest first (spec RUN-1).
const HAND_OFF_FORMATS: [u32; 1] = [1];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
=======
/// The interface version: what yak and the analyzer must agree on (spec RUN-7).
const INTERFACE_VERSION: u64 = 1;

/// The hand-off formats the analyzer reads, oldest first: a checkout's and a store's (spec RUN-1;
/// yak-graph spec HO-1, VERS-1).
const HAND_OFF_FORMATS: [u32; 2] = [1, 2];

/// The stack of each thread that reads a project: far more than the deepest nesting of a file or the
/// longest chain of files needs, so none runs out of it, on Windows' small main thread least of all
>>>>>>> replace
<<<<<<< find
                    "declarationKeys": declarations::names(),
                    "handOffFormats": HAND_OFF_FORMATS,
                    "interfaceVersion": INTERFACE_VERSION,
                })
            );

=======
                    "declarationKeys": declarations::names(),
                    "handOffFormats": HAND_OFF_FORMATS,
                    "interfaceVersion": INTERFACE_VERSION,
                    "readerProtocols": [readers::protocol::VERSION],
                    "ruleKinds": hand_off::rules::KINDS,
                })
            );

>>>>>>> replace
<<<<<<< find
        Ok(Command::Audit { hand_off, base }) => ended(audit::run(hand_off.as_deref(), base.as_deref())),
        Ok(Command::Complexity { hand_off, all }) => ended(complexity::run(hand_off.as_deref(), all)),
        Ok(Command::Duplication { hand_off, all }) => ended(duplication::run(hand_off.as_deref(), all)),
        Err(refusal) => {
            eprintln!("{}", stop::line(&refusal));

=======
        Ok(Command::Audit { hand_off, base }) => ended(audit::run(hand_off.as_deref(), base.as_deref())),
        Ok(Command::Complexity { hand_off, all }) => ended(complexity::run(hand_off.as_deref(), all)),
        Ok(Command::Duplication { hand_off, all }) => ended(duplication::run(hand_off.as_deref(), all)),
        Ok(Command::Impact {
            hand_off,
            project,
            path,
            symbol,
            json,
        }) => {
            let question = impact::Question {
                project: &project,
                path: &path,
                symbol: symbol.as_deref(),
            };
            let mut stages = Stages::new(started.is_some());
            let answered = impact_command::run(&hand_off, &question, json, &mut stages);
            let (document, spent) = match answered {
                Ok((document, spent)) => (Ok(document), spent),
                Err(stopped) => (Err(stopped), Vec::new()),
            };
            let succeeded = document.is_ok();
            let code = stages.time("print", || ended(document));

            // Only a run that succeeded writes the line, as `graph`'s (spec TIME-3).
            if succeeded && let Some(started) = started {
                timings::write(&timings::store_line(&stages, &spent, started.elapsed()));
            }

            code
        }
        Ok(Command::Links { hand_off }) => ended(links_command::run(&hand_off)),
        Err(refusal) => {
            eprintln!("{}", stop::line(&refusal));

>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
cargo test --release --locked --bins --test cli --test hand-off
```

Expected: every test passes, `prints_the_places_their_chains_what_was_read_and_the_cut`,
`refuses_an_impact_without_the_hand_off_file_the_project_or_the_path` and
`prints_its_interface_version_hand_off_formats_keys_protocols_and_rule_kinds_as_one_line_of_json` among
them.

- [ ] **Step 5: Run the gates, format and commit**

```bash
yak stack format
yak stack check
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add src tests/cli.test.rs tests/hand-off.test.rs
git commit -m "feat(graph): answer what a change affects across a store"
```

Expected: every gate passes with no warning; the commit is made on `feat/yak-graph-commands`.

### Task 2: The commands on a store, end to end

**Implements:** AMD-2, CMD-4

**Test:** `cargo test --release --locked --test store`

**Files:**
- Create: `tests/store.rs`
- Modify: `Cargo.toml`

**Interfaces:**
- Consumes: task 1's `impact` and `links`; plan 6's built readers under `target/readers/`; the tests'
  `support/project.rs`.
- Produces: the test `store`, and its `reader`, which finds a built reader or fails naming the gate.

- [ ] **Step 1: Write the tests**

A store of a TypeScript project, and one of a C# project and a SQL project read by the readers this
repository builds: the impact of an export and of a procedure, the links, what an answer could not see,
a question refused, a checkout's file refused, the same bytes twice, and the timing line.

```rust path=tests/store.rs
//! Runs `impact` and `links` on stores of made-up projects, each a git repository of its own, read by the
//! built-in reader and by the C# and SQL readers this repository builds (yak-graph spec CMD-1 to CMD-4,
//! IMP-1 to IMP-5, SCOPE-1 to SCOPE-3, HO-4, AMD-2).

#[expect(
    dead_code,
    reason = "the shared project helpers include `graph`'s own runs and a checkout's hand-off file, which a store's tests do not need"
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
fn web(name: &str) -> (Project, String) {
    let web = Project::new(name);

    web.write(
        "src/greet.ts",
        "export function greet(name: string) {\n  return `hello ${name}`;\n}\n",
    )
    .write(
        "src/app.ts",
        "import { greet } from \"./greet\";\n\nexport function main() {\n  return greet(\"world\");\n}\n",
    )
    .commit();

    let hand_off = store(&web.home, &[member("acme/web", &web, &json!([]))], &[]);

    (web, hand_off)
}

/// A store of a C# project, `acme/api`, which publishes a package and whose method `Acme.Items.Get` runs the procedure `dbo.GetItem`
/// that a SQL project, `acme/db`, declares, with the readers this repository builds, in the test's folders
/// whose names begin with the name given.
fn procedures(name: &str) -> (Project, Project, String) {
    let api = Project::new(&format!("{name}-api"));
    let db = Project::new(&format!("{name}-db"));

    api.write(
        "Api.csproj",
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
         <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n",
    )
    .write(
        "Items.cs",
        "namespace Acme;\n\npublic static class Db\n{\n    public static object Run(string name) => name;\n}\n\n\
         public class Items\n{\n    public object Get() => Db.Run(\"dbo.GetItem\");\n}\n",
    )
    .commit();
    db.write(
        "GetItem.sql",
        "CREATE PROCEDURE dbo.GetItem\nAS\nBEGIN\n    SELECT 1;\nEND\n",
    )
    .commit();

    let rules = json!([{ "pack": "generic", "kind": "procedure", "calls": [{ "name": "Run", "argument": 0 }] }]);
    let hand_off = store(
        &api.home,
        &[member("acme/api", &api, &rules), member("acme/db", &db, &json!([]))],
        &[csharp(), sql()],
    );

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
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &[
            "--project",
            "acme/web",
            "--path",
            "src/greet.ts",
            "--symbol",
            "greet",
            "--json",
        ],
    ));

    assert_eq!(document["store"], "acme");
    assert_eq!(
        places(&document["changed"]),
        [(
            "acme/web".to_owned(),
            "src/greet.ts".to_owned(),
            // The built-in reader names an export by its file's path and its name.
            json!("src/greet.ts.greet")
        )]
    );
    assert!(
        places(&document["affected"])
            .iter()
            .any(|(project, file, _)| project == "acme/web" && file == "src/app.ts"),
        "{document}"
    );
}

#[test]
fn impact_follows_a_procedure_from_the_sql_that_declares_it_to_the_csharp_that_runs_it() {
    let (api, _db, hand_off) = procedures("store-procedure");
    let document = printed(&run(
        &api,
        "impact",
        &hand_off,
        &["--project", "acme/db", "--path", "GetItem.sql", "--json"],
    ));
    let affected = &document["affected"];

    // The method that runs the procedure, and the package its project publishes, which holds the method.
    assert_eq!(
        places(affected),
        [
            ("acme/api".to_owned(), "Api.csproj".to_owned(), json!(null)),
            ("acme/api".to_owned(), "Items.cs".to_owned(), json!("Acme.Items.Get"))
        ],
        "{document}"
    );
    assert_eq!(affected[0]["chain"][2]["how"], json!({ "kind": "published" }));
    assert_eq!(
        affected[1]["chain"][1]["how"],
        json!({ "kind": "link", "link": { "kind": "procedure" }, "state": { "state": "exact" } })
    );
}

#[test]
fn links_prints_the_procedure_link_between_the_two_projects() {
    let (api, _db, hand_off) = procedures("store-links");
    let document = printed(&run(&api, "links", &hand_off, &[]));
    let links = document["links"].as_array().expect("a list of links");

    assert_eq!(document["store"], "acme");
    assert_eq!(links.len(), 1, "{document}");
    assert_eq!(links[0]["from"]["project"], "acme/api");
    assert_eq!(links[0]["to"]["project"], "acme/db");
    assert_eq!(links[0]["kind"], json!({ "kind": "procedure" }));
    assert_eq!(document["unmatched"], json!([]));
}

#[test]
fn an_answer_says_what_it_could_not_see_and_where_each_project_stood() {
    let (web, _) = web("store-not-seen");

    web.write("scripts/build.py", "print('built')\n");

    let python = json!({
        "name": "python",
        "version": "0.0.0",
        "extensions": [".py"],
        "runtime": "Python 3",
        "supplies": ["route"],
        "unavailable": { "reason": "no reader exists yet for Python", "fix": "read it by hand" }
    });
    let hand_off = store(&web.home, &[member("acme/web", &web, &json!([]))], &[python]);
    let head = web.git(&["rev-parse", "HEAD"]);
    let document = printed(&run(
        &web,
        "impact",
        &hand_off,
        &["--project", "acme/web", "--path", "src/greet.ts", "--json"],
    ));
    let project = &document["projects"][0];

    assert_eq!(project["id"], "acme/web");
    assert_eq!(project["folder"], text(&web.root));
    assert_eq!(project["commit"], head.trim());
    assert_eq!(project["changed"], true);
    assert_eq!(
        project["skips"],
        json!([{ "reader": "python", "line": "no reader exists yet for Python; read it by hand" }])
    );

    let words = String::from_utf8(
        run(
            &web,
            "impact",
            &hand_off,
            &["--project", "acme/web", "--path", "src/greet.ts"],
        )
        .stdout,
    )
    .expect("the text is UTF-8");

    assert!(words.contains(", with changes not committed\n"), "{words}");
    assert!(!words.contains("Nothing else depends on it."), "{words}");
}

#[test]
fn impact_stops_with_one_line_on_a_question_the_store_cannot_answer() {
    let (web, hand_off) = web("store-refused");
    let line = stopped(&run(
        &web,
        "impact",
        &hand_off,
        &["--project", "acme/web", "--path", "src/missing.ts"],
    ));

    assert!(line.starts_with("yak-analyzer: "), "{line}");
    assert!(line.contains("src/missing.ts"), "{line}");
}

#[test]
fn impact_and_links_refuse_a_checkouts_hand_off_file() {
    let web = Project::new("store-checkout-file");
    let hand_off = web.hand_off(&web.root, &["."], json!([]));

    for (command, args) in [
        ("impact", &["--project", "acme/web", "--path", "src/app.ts"][..]),
        ("links", &[][..]),
    ] {
        let line = stopped(&run(&web, command, &hand_off, args));

        assert!(line.contains("is format 1, which describes one checkout"), "{line}");
    }
}

#[test]
fn the_same_store_always_prints_the_same_bytes() {
    let (api, _db, hand_off) = procedures("store-same-bytes");
    let args = ["--project", "acme/db", "--path", "GetItem.sql", "--json"];
    let first = run(&api, "impact", &hand_off, &args);
    let second = run(&api, "impact", &hand_off, &args);

    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        run(&api, "links", &hand_off, &[]).stdout,
        run(&api, "links", &hand_off, &[]).stdout
    );
}

#[test]
fn impact_writes_the_time_each_reader_took_when_the_timings_are_asked_for() {
    let (api, _db, hand_off) = procedures("store-timings");
    let output = api.start("impact", |binary| {
        binary
            .args(["--hand-off", &hand_off, "--project", "acme/db", "--path", "GetItem.sql"])
            .env("YAK_ANALYZER_TIMINGS", "1");
    });
    let error = String::from_utf8_lossy(&output.stderr);
    let line: Value = serde_json::from_str(error.trim_end()).expect("the timings are one line of JSON");
    let store = &line["timings"]["store"];
    let readers: Vec<&str> = store["readers"]
        .as_array()
        .expect("a list of readers")
        .iter()
        .map(|reader| reader["reader"].as_str().expect("a reader's name"))
        .collect();

    assert!(output.status.success(), "{error}");
    assert_eq!(error.lines().count(), 1, "{error}");
    assert_eq!(readers, ["TypeScript and JavaScript", "csharp", "sql"]);
    // Starting a reader program takes time; the built-in reader starts with the analyzer.
    assert_eq!(store["readers"][0]["starting"], json!(0));
    assert!(store["readers"][1]["starting"].as_u64() > Some(0), "{line}");

    for stage in ["read", "link", "answer"] {
        assert!(store[stage].is_u64(), "{stage}: {line}");
    }

    assert!(line["timings"]["print"].is_u64(), "{line}");
    assert!(line["timings"]["total"].is_u64(), "{line}");
}
```

```toml edit path=Cargo.toml
<<<<<<< find
name = "duplication"
path = "tests/duplication.test.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
=======
name = "duplication"
path = "tests/duplication.test.rs"

[[test]]
name = "store"
path = "tests/store.rs"

[dependencies]
# Parse scripts into syntax trees, walk them, and tie each reference to the binding it names
# (`oxc_semantic`, spec USE-1); released together, so pinned together (spec AN-2, DEP-3).
>>>>>>> replace
```

- [ ] **Step 2: Build the readers and run the tests**

```bash
dotnet test --solution readers/Readers.slnx
cargo test --release --locked --test store
```

Expected: the readers' 20 tests pass; then 8 tests pass, none fail, among them
`impact_follows_a_procedure_from_the_sql_that_declares_it_to_the_csharp_that_runs_it` and
`impact_writes_the_time_each_reader_took_when_the_timings_are_asked_for`.

- [ ] **Step 3: See a missing reader fail**

```bash
mv target/readers/bin/Sql target/readers/bin/Sql.aside
cargo test --release --locked --test store links_prints
mv target/readers/bin/Sql.aside target/readers/bin/Sql
```

Expected: `links_prints_the_procedure_link_between_the_two_projects` fails with the one line "the reader
yak-reader-sql is not built; run `dotnet test --solution readers/Readers.slnx` first"; after the move
back, nothing is left changed.

- [ ] **Step 4: Run the gates and commit**

```bash
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --release --locked
git add tests/store.rs Cargo.toml
git commit -m "test(graph): prove the store commands on the built readers"
```

Expected: every gate passes; the commit is made on `feat/yak-graph-commands`.

### Task 3: The guide and the README

**Implements:** AMD-1, AMD-2, VERS-1

**Test:** `node --test scripts/contributing.test.mjs scripts/readme.test.mjs`

**Files:**
- Modify: `CONTRIBUTING.md`, `README.md`, `scripts/contributing.test.mjs`, `scripts/readme.test.mjs`

**Interfaces:**
- Consumes: task 1's commands, options and `interface` keys; task 2's reader check.
- Produces: the guide's "It only reads" rule on readers, "The gates"' note on built readers, "The
  commands"' `impact` and `links` and the paragraph on what a store adds to interface version 1; the
  README's languages, readers and trust.

- [ ] **Step 1: Write the failing tests**

```js edit path=scripts/contributing.test.mjs
<<<<<<< find
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});
=======
  assert.ok(readers > 0);
  assert.ok(readers < text.indexOf('cargo test --release --locked\n'));
});

test('the guide names the store commands and what a store adds to interface version 1 (yak-graph spec CMD-1, CMD-2, VERS-1)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  for (const said of [
    '`yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]`',
    '`yak-analyzer links --hand-off <file>` reads the store as `impact` does',
    'the reader protocol versions it speaks, and the\n  kinds of link rule it knows',
    'A store adds to interface version 1 and breaks nothing in it',
    '`httpRoute`, `httpCall`, `dispatch` and `procedure`',
    "`impact`'s JSON document is part of the interface from the release that yak first reads it in",
  ]) {
    assert.ok(text.includes(said), said);
  }
});

test('the rule that the analyzer only reads names the readers it starts, and holds them to it (yak-graph spec AMD-1, AMD-2)', () => {
  const text = guide.replaceAll('\r\n', '\n');

  assert.ok(text.includes('The programs it may start are `git` and the reader\n  programs a store\'s hand-off file names.'));
  assert.ok(text.includes('A reader is held to the same rule'));
  assert.ok(text.includes('fails with one line naming that command; it never skips.'));
});
>>>>>>> replace
```

```js edit path=scripts/readme.test.mjs
<<<<<<< find
test('it says what to remove on a machine that maps the scope to another registry (spec NAME-2a)', () => {
  assert.ok(readme.includes('npm config delete @dabay6:registry --location=user\n'));
});
=======
test('it says what to remove on a machine that maps the scope to another registry (spec NAME-2a)', () => {
  assert.ok(readme.includes('npm config delete @dabay6:registry --location=user\n'));
});

test('it says the analyzer reads other languages through readers, and what it trusts them with (yak-graph spec AMD-1)', () => {
  assert.ok(readme.includes('through reader programs for other\nlanguages'));
  assert.ok(readme.includes('The programs it may start are `git` and the reader programs a store\'s hand-off file\n  names.'));
  assert.ok(readme.includes('A reader it starts is trusted not to run the project\'s code or use the network'));
  assert.ok(readme.includes('the file is trusted as yakshaver\'s tool installs are'));
  assert.ok(!readme.includes('- Analyze other languages.'));
  assert.ok(!readme.includes('The one program it may start is `git`.'));
});
>>>>>>> replace
```

- [ ] **Step 2: Run the tests and see them fail**

```bash
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: the three new tests fail, and every other passes.

- [ ] **Step 3: Write the change**

````markdown edit path=CONTRIBUTING.md
<<<<<<< find
  than yakshaver, which this program is built for; and nothing copies a private repository's
  code. That includes the repositories the analyzer is checked against.
- **It only reads.** A change that makes the analyzer run a project's code, write inside a
  checkout, or use the network is not accepted.
- **Dependencies are pinned to exact versions.** oxc changes in ordinary weekly releases.

## Toolchain
=======
  than yakshaver, which this program is built for; and nothing copies a private repository's
  code. That includes the repositories the analyzer is checked against.
- **It only reads.** A change that makes the analyzer run a project's code, write inside a
  checkout, or use the network is not accepted. The programs it may start are `git` and the reader
  programs a store's hand-off file names. A reader is held to the same rule: it reads the files it
  is given, and never runs the project's code, writes inside a checkout or uses the network. The
  readers in `readers/` have a test each that reading a project changes no file in it; a reader
  that breaks the rule is not accepted.
- **Dependencies are pinned to exact versions.** oxc changes in ordinary weekly releases.

## Toolchain
>>>>>>> replace
<<<<<<< find
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

CI runs them on all five targets, each on a runner of its own operating system and processor. It
then packs the npm packages, installs the packed files into a new folder with no registry to
reach, and runs the launcher there. The same steps run locally:
=======
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
```

`dotnet test` builds the readers and leaves them under `target/readers/`, where the Rust tests
that start a reader look for them, so it runs before `cargo test`. A Rust test that needs a reader
and finds none built fails with one line naming that command; it never skips.

CI runs them on all five targets, each on a runner of its own operating system and processor. It
then packs the npm packages, installs the packed files into a new folder with no registry to
reach, and runs the launcher there. The same steps run locally:
>>>>>>> replace
<<<<<<< find

- `yak-analyzer --version` prints the version.
- `yak-analyzer interface` prints one line of JSON: the interface version, the hand-off formats
  the analyzer reads, and the declaration keys it knows.
- `yak-analyzer graph` reads the project in the folder it is started in and prints what it read,
  as one JSON document: the packages, the files, each file's imports and where each leads, the
  entry points with what made each one, the files they reach, the uses of each export, and the
=======

- `yak-analyzer --version` prints the version.
- `yak-analyzer interface` prints one line of JSON: the interface version, the hand-off formats
  the analyzer reads, the declaration keys it knows, the reader protocol versions it speaks, and the
  kinds of link rule it knows.
- `yak-analyzer graph` reads the project in the folder it is started in and prints what it read,
  as one JSON document: the packages, the files, each file's imports and where each leads, the
  entry points with what made each one, the files they reach, the uses of each export, and the
>>>>>>> replace
<<<<<<< find
  lists the groups a person accepted too. A command line it refuses exits 2. yak never runs it: it is
  for a person or an agent, and its name, options and document are a draft until the analyzer's
  stage 5.

Interface version 1 covers what yak relies on, fixed when the analyzer's stage 2 ended on
2026-11-17: the hand-off format the analyzer reads; the declaration keys and their shapes,
=======
  lists the groups a person accepted too. A command line it refuses exits 2. yak never runs it: it is
  for a person or an agent, and its name, options and document are a draft until the analyzer's
  stage 5.
- `yak-analyzer impact --hand-off <file> --project <id> --path <path> [--symbol <name>] [--json]`
  reads every project of the store a format 2 hand-off file describes, with the built-in reader and
  the reader programs the file names, links them with the rules it carries, and prints what changing
  the file, or the symbol in it, affects: each place once, with the chain that reaches it, and the
  call sites that may reach it, to check by hand. It also prints what it could not see: each
  project's folder, commit and changes not committed, its files not read with why and the fix, the
  files that did not parse, the names not resolved, and the call ends that matched nothing. It
  prints text for a person, or with `--json` one JSON document for yak. A question the store cannot
  answer, such as a path no project holds, stops the run with one line and exit 1; a command line it
  refuses exits 2.
- `yak-analyzer links --hand-off <file>` reads the store as `impact` does and prints one JSON
  document: every link end, every link with its state, and every end that matched nothing. It is the
  builder's, the tests' and a person's view of what the rules made, as `graph` is of a reading, and
  is outside the interface version.

Interface version 1 covers what yak relies on, fixed when the analyzer's stage 2 ended on
2026-11-17: the hand-off format the analyzer reads; the declaration keys and their shapes,
>>>>>>> replace
<<<<<<< find
kind is not part of the interface. The analyzer release that knows a new key comes before any
project writes it, and the pack pins that release first.

What `graph` prints is the builder's and the tests' view of a reading, not part of the interface
version; its form may change. When it does, the fixtures' written-down output changes in the same
change, and none of the facts they hold: each file, and each import's outcome.
=======
kind is not part of the interface. The analyzer release that knows a new key comes before any
project writes it, and the pack pins that release first.

A store adds to interface version 1 and breaks nothing in it: hand-off format 2, which describes
a store's projects, its reader programs and the link rules each project's packs state; the reader
protocol, version 1; the rule kinds `httpRoute`, `httpCall`, `dispatch` and `procedure`; and the
`impact` command and its options. `interface` lists the hand-off formats, 1 and 2, the reader
protocol versions and the rule kinds, from which yak can tell what the analyzer its pack pins takes.
`impact`'s JSON document is part of the interface from the release that yak first reads it in;
until then it is a draft, and changing it raises nothing. The commands that read a checkout refuse
a store's file, and `impact` and `links` refuse a checkout's.

What `graph` prints is the builder's and the tests' view of a reading, not part of the interface
version; its form may change. When it does, the fixtures' written-down output changes in the same
change, and none of the facts they hold: each file, and each import's outcome.
>>>>>>> replace
````

```markdown edit path=README.md
<<<<<<< find
# yak-analyzer

A static analyzer for TypeScript and JavaScript, built for
[yakshaver](https://github.com/dabay6/yakshaver). It is being written to take the place of the
third-party analyzer yakshaver wraps today, so that yakshaver depends on an interface it designs.

## Status
=======
# yak-analyzer

A static analyzer for TypeScript and JavaScript, and through reader programs for other
languages, built for [yakshaver](https://github.com/dabay6/yakshaver). It is being written to take the place of the
third-party analyzer yakshaver wraps today, so that yakshaver depends on an interface it designs.

## Status
>>>>>>> replace
<<<<<<< find
`yak-analyzer graph` prints what it read, as JSON, and `yak-analyzer interface` prints the
interface version and the hand-off formats it reads.

## Install

yakshaver will install the analyzer by itself, at one pinned version, once its content pack
=======
`yak-analyzer graph` prints what it read, as JSON, and `yak-analyzer interface` prints the
interface version and the hand-off formats it reads.

It also reads a store: the projects yakshaver registers, each in its own repository, in C# and SQL
as well as TypeScript and JavaScript. `yak-analyzer impact` says what changing a file or a symbol
affects across them, through uses, HTTP routes and calls, dispatched messages, stored procedures and
packages, and says what it could not see; `yak-analyzer links` prints how the projects link.

## Install

yakshaver will install the analyzer by itself, at one pinned version, once its content pack
>>>>>>> replace
<<<<<<< find
- **The same findings everywhere.** Results do not depend on whether dependencies are installed,
  the project is built, or a cache is warm.
- **It only reads.** It never runs a project's code, writes nothing inside a checkout, and uses
  no network. The one program it may start is `git`.
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript only.** It reads syntax, scopes and imports; it is not type-aware.

## What it will not do

- Fix code.
- Analyze other languages.
- Report unused class members, unused or unlisted dependencies, duplicate exports, or
  architecture boundaries.

=======
- **The same findings everywhere.** Results do not depend on whether dependencies are installed,
  the project is built, or a cache is warm.
- **It only reads.** It never runs a project's code, writes nothing inside a checkout, and uses
  no network. The programs it may start are `git` and the reader programs a store's hand-off file
  names. A reader it starts is trusted not to run the project's code or use the network: the C# and
  SQL readers in `readers/` are tested for it. Since it starts the programs the hand-off file names,
  the file is trusted as yakshaver's tool installs are.
- **SARIF 2.1.0** is its report format.
- **Shipped through npm:** one main package and one package per platform holding the binary.
- **TypeScript and JavaScript itself, other languages through readers.** It reads syntax, scopes
  and imports; it is not type-aware. A reader program, such as the C# and SQL readers in
  `readers/`, reads its own language's files and hands the facts over a protocol of their own.

## What it will not do

- Fix code.
- Report unused class members, unused or unlisted dependencies, duplicate exports, or
  architecture boundaries.

>>>>>>> replace
```

- [ ] **Step 4: Run the tests and see them pass**

```bash
node --test scripts/contributing.test.mjs scripts/readme.test.mjs
```

Expected: every test passes.

- [ ] **Step 5: Run the gates and commit**

```bash
yak stack check
node --test "npm/**/*.test.mjs" "scripts/**/*.test.mjs"
git add CONTRIBUTING.md README.md scripts/contributing.test.mjs scripts/readme.test.mjs
git commit -m "docs: say what the store commands do and what readers are trusted with"
```

Expected: both pass; the commit is made on `feat/yak-graph-commands`.

### Task 4: The check on the motivating repositories

**Implements:** TEST-5, SPEED-1

**Check:** the owner writes a format 2 hand-off file by hand for the three motivating repositories, kept
outside every repository, with the C# and SQL readers built by task 2's gate; asks
`yak-analyzer impact --hand-off <file> --project <the SQL project> --path <the traced procedure's file>`
with `YAK_ANALYZER_TIMINGS=1`, on the first run after a restart and again straight after; and sees the
answer reach the front end's route constant, every step named. The answer, the file's shape and both
timing lines go on the work item's record, never in a commit.

**Interfaces:**
- Consumes: tasks 1 to 3, built from this branch with `cargo build --release`.
- Produces: the record's TEST-5 answer and SPEED-1 times, which decide whether a cache or resident
  readers come next.

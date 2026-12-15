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
        candidates: Vec::new(),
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
fn counts_no_python_use_of_a_module_outside_the_project_nor_one_with_several_candidates() {
    let mut outside = unresolved_target("yaml.safe_load", &[]);

    outside.module = Some("yaml".to_owned());

    let mut guessed = reference(unresolved_target("save", &[]));

    guessed.candidates = vec!["app.models.Item.save".to_owned()];

    let mut views = file("app/views.py");

    views.references = vec![
        reference(outside),
        guessed,
        reference(unresolved_target("missing", &[])),
    ];

    let facts = Facts {
        files: vec![views],
        ..Facts::default()
    };

    // A name used in a module that nothing gives should have been the project's (yak-graph Python spec
    // PYF-7).
    assert_eq!(unresolved(&facts), 1);
}

#[test]
fn counts_the_calls_made_at_run_time_and_the_ends_that_matched_nothing_by_kind() {
    let graph = Graph {
        ends: vec![
            end(EndKind::Call {
                method: Method::Any,
                path: None,
                same_origin: false,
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

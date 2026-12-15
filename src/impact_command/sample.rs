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
    direct: false,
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
                        same_origin: false,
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
            direct: 2,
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
